//! The input hook (couchlink-hook) plugged into the session runner. A game copy gets the hook as a stand-in
//! system DLL it loads itself (`xinput1_3.dll`, `version.dll`, ... placed next to its exe, configured by a file
//! named in an environment variable), the way ReShade works. Only when no stand-in name fits, or the game did not
//! load it, is the copy started held at its entry point and given the DLL from outside (injection).

use super::launch::{job::Job, Child, CommandLauncher, LaunchSpec, Launched, Launcher};
use couchlink_core::{Journal, Undoers};
use couchlink_hook::proxy;
use std::path::{Path, PathBuf};
use std::time::Duration;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex};

/// Makes pad feed names unique per launch, so a copy left from an earlier session never shares one.
static LAUNCHES: AtomicU64 = AtomicU64::new(0);

/// XInput slot of each pad SDL drives through XInput, by SDL joystick id. Filled by the SDL thread.
static XINPUT_SLOTS: LazyLock<Mutex<HashMap<u32, u32>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

pub fn set_xinput_slot(id: u32, slot: Option<u32>) {
    let mut map = XINPUT_SLOTS.lock().unwrap_or_else(|e| e.into_inner());
    match slot {
        Some(s) => map.insert(id, s),
        None => map.remove(&id),
    };
}

/// Device path of each SDL pad (its HID path, `XInput#n` for an XInput pad, empty for a virtual one). Filled by the SDL thread.
static PAD_PATHS: LazyLock<Mutex<HashMap<u32, String>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

pub fn set_pad_path(id: u32, path: Option<String>) {
    let mut map = PAD_PATHS.lock().unwrap_or_else(|e| e.into_inner());
    match path.filter(|p| !p.is_empty()) {
        Some(p) => map.insert(id, p),
        None => map.remove(&id),
    };
}

/// The device interface path of one pad (`pad:<sdl id>`), when it is known.
pub fn pad_path_of(device: &str) -> Option<String> {
    let id = device.strip_prefix("pad:")?.parse::<u32>().ok()?;
    PAD_PATHS.lock().unwrap_or_else(|e| e.into_inner()).get(&id).cloned()
}

/// The device paths of the pads seated here, for `own_pads`: the copy sees these controllers and no others. A player
/// with several controllers plays them as one merged pad, which only XInput carries: a game that reads the controllers
/// itself (DirectInput, HID, Raw Input) would see them as separate pads, the first one as player 1 and the rest
/// unused, so none of them is shown to it and it falls back to XInput.
fn own_pad_paths(devices: &[String]) -> Vec<String> {
    let map = PAD_PATHS.lock().unwrap_or_else(|e| e.into_inner());
    let paths: Vec<String> = devices.iter().filter_map(|d| d.strip_prefix("pad:")?.parse::<u32>().ok()).filter_map(|id| map.get(&id).cloned()).collect();
    if devices.iter().filter(|d| d.starts_with("pad:")).count() > 1 { Vec::new() } else { paths }
}

/// The XInput slot for the first seated device that has one (`pad:<sdl id>`).
fn pad_slot(devices: &[String]) -> Option<u32> {
    let map = XINPUT_SLOTS.lock().unwrap_or_else(|e| e.into_inner());
    devices.iter().filter_map(|d| d.strip_prefix("pad:")?.parse::<u32>().ok()).find_map(|id| map.get(&id).copied())
}

/// The launcher sessions use: hooked seats when the hook DLLs are present, plain processes otherwise.
pub fn launcher() -> Arc<dyn Launcher> {
    Arc::new(HookLauncher)
}

/// Journal entry kind for a stand-in DLL put into a game folder.
const KIND: &str = "hook_standin";

/// Journal entry kind for write access given to a seat's helper user on its copy.
const ACL_KIND: &str = "hook_acl";

fn icacls(args: &[String]) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    let out = std::process::Command::new("icacls").args(args).creation_flags(0x0800_0000).output().map_err(|e| format!("icacls: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!("icacls {}: {}", args.join(" "), String::from_utf8_lossy(&out.stdout).trim()))
    }
}

/// Gives `user` modify rights on `dir` and everything below it.
fn grant_folder(dir: &Path, user: &str) -> Result<(), String> {
    icacls(&[dir.display().to_string(), "/grant".into(), format!("{user}:(OI)(CI)M"), "/T".into(), "/Q".into()])
}

/// Registers the undo for stand-in DLLs: the file is removed if it is still ours.
pub fn register_undoers(undoers: &Undoers) {
    undoers.register(ACL_KIND, |data: &serde_json::Value| {
        let path = data.get("path").and_then(|p| p.as_str()).ok_or("hook_acl entry without a path")?;
        let user = data.get("user").and_then(|p| p.as_str()).ok_or("hook_acl entry without a user")?;
        if !Path::new(path).exists() {
            return Ok(());
        }
        icacls(&[path.to_string(), "/remove".into(), user.to_string(), "/T".into(), "/Q".into()])
    });
    undoers.register(KIND, |data: &serde_json::Value| {
        let path = data.get("path").and_then(|p| p.as_str()).ok_or("hook_standin entry without a path")?;
        proxy::uninstall(Path::new(path)).map_err(|e| e.to_string())
    });
}

/// How long a game gets to load its stand-in. Names are picked from static imports, which load at process start.
const STANDIN_WAIT: Duration = Duration::from_secs(20);

/// The stand-in a copy would use.
struct StandIn {
    name: &'static str,
    dir: PathBuf,
    x86: bool,
}

impl StandIn {
    fn path(&self) -> PathBuf {
        self.dir.join(format!("{}.dll", self.name))
    }
}

/// True for a launch that gets the hook at all (helpers and recipes without input handling run as they are).
fn wants_hook(spec: &LaunchSpec) -> bool {
    spec.seat.is_some() && spec.input.xinput
}

/// The stand-in for this launch, or none when no name fits or its DLL is not built.
fn stand_in_for(spec: &LaunchSpec) -> Option<StandIn> {
    let pick = proxy::pick(&spec.game_dir, &spec.exe).ok()?;
    for (name, why) in &pick.skipped {
        eprintln!("couchlinkd: not using the {name} stand-in for {}: {why}", spec.exe.display());
    }
    let name = pick.name?;
    proxy::proxy_dll(name, pick.x86).ok()?;
    Some(StandIn { name, dir: pick.dir, x86: pick.x86 })
}

/// True when any hook DLL (injected or stand-in) is built, for either bitness.
fn hook_built() -> bool {
    let injected = couchlink_hook::dll::dll_path(false).is_ok() || couchlink_hook::dll::dll_path(true).is_ok();
    injected || proxy::proxy_names().iter().any(|n| proxy::proxy_dll(n, false).is_ok() || proxy::proxy_dll(n, true).is_ok())
}

pub struct HookLauncher;

impl Launcher for HookLauncher {
    fn prepare(&self, spec: &LaunchSpec, journal: &mut Journal) -> Result<(), String> {
        if let Some(account) = &spec.run_as {
            // The seat's helper user writes to its own copy (game settings, logs, broken hardlinks).
            let user = account.user_name();
            let data = serde_json::json!({ "path": spec.game_dir, "user": user });
            journal.record_external(ACL_KIND, data).map_err(|e| format!("could not write the journal: {e}"))?;
            grant_folder(&spec.game_dir, &user)?;
        }
        if !wants_hook(spec) {
            return Ok(());
        }
        // Journal the stand-in before it is written: the folder may be the real install, and a crash must not
        // leave a DLL there. A copy's folder is kept between sessions, so the same rule keeps it clean too.
        if let Some(s) = stand_in_for(spec) {
            let data = serde_json::json!({ "path": s.path() });
            journal.record_external(KIND, data).map_err(|e| format!("could not write the journal: {e}"))?;
        }
        Ok(())
    }

    fn launch(&self, spec: &LaunchSpec) -> Result<Launched, String> {
        if let Some(account) = &spec.run_as {
            return launch_as_seat_user(spec, account);
        }
        if !wants_hook(spec) || !hook_built() {
            return CommandLauncher.launch(spec);
        }
        // Any controller SDL sees reaches the copy through a feed the daemon writes; the XInput slot is
        // the fallback when the seat has no pad to feed from.
        // The seat's own keyboards and mice reach the copy through a second feed. A seat without any gets a feed too
        // when its pad sends keys through its profile, or when another seat plays with a keyboard or mouse (an empty
        // one, so that player's keys never reach this copy); otherwise it keeps the shared desktop keyboard and mouse.
        let own_kbm = spec.seat.and_then(|seat| {
            let tag = format!("{}-{}", std::process::id(), LAUNCHES.fetch_add(1, Ordering::Relaxed));
            super::rawkbm::attach(&super::rawkbm::feed_name(tag, seat as u32), &spec.devices).ok()
        });
        let fake_cursor = own_kbm.is_some() && super::rawkbm::show_cursors();
        let mut kbm = own_kbm.or_else(|| {
            let seat = spec.seat.filter(|s| super::padfeed::seat_sends_kbm(*s) || spec.block_desktop_kbm)?;
            let tag = format!("{}-{}", std::process::id(), LAUNCHES.fetch_add(1, Ordering::Relaxed));
            super::rawkbm::attach_pad(&super::rawkbm::feed_name(tag, seat as u32), None).ok()
        });
        let mut feed = spec.seat.and_then(|seat| {
            let tag = format!("{}-{}", std::process::id(), LAUNCHES.fetch_add(1, Ordering::Relaxed));
            let kbm_name = kbm.as_ref().map(|g| g.name().to_string());
            super::padfeed::attach_for_seat(&super::padfeed::feed_name(tag, seat as u32), &spec.devices, Some(seat), kbm_name.as_deref(), None).ok()
        });
        let config = couchlink_hook::HookConfig {
            pad: pad_slot(&spec.devices),
            feed: feed.as_ref().map(|g| g.name().to_string()),
            focus: true,
            locks: spec.locks.clone(),
            cow_root: Some(spec.game_dir.clone()),
            saves: spec.saves.clone(),
            kbm_feed: kbm.as_ref().map(|g| g.name().to_string()),
            fake_cursor,
            hook_children: spec.hook_children,
            // Games that read controllers through DirectInput, Raw Input or HID see only this seat's.
            own_pads: Some(own_pad_paths(&spec.devices)),
            preload: spec.preload.clone(),
            no_overlay: spec.no_overlay,
            ..Default::default()
        };
        if let Some(s) = stand_in_for(spec) {
            if let Some(launched) = launch_with_stand_in(spec, &s, &config, &mut feed, &mut kbm)? {
                return Ok(launched);
            }
        }
        launch_injected(spec, &config, feed, kbm)
    }
}

/// Starts the copy as a normal process with the stand-in next to its exe. `Ok(None)` when the stand-in could not be
/// used (the caller injects instead); `Err` when the game itself could not be started.
fn launch_with_stand_in(
    spec: &LaunchSpec,
    s: &StandIn,
    config: &couchlink_hook::HookConfig,
    feed: &mut Option<super::padfeed::FeedGuard>,
    kbm: &mut Option<super::rawkbm::KbmGuard>,
) -> Result<Option<Launched>, String> {
    if let Err(e) = proxy::install(s.name, s.x86, &s.dir) {
        eprintln!("couchlinkd: cannot place the {} stand-in: {e}", s.name);
        return Ok(None);
    }
    let n = LAUNCHES.fetch_add(1, Ordering::Relaxed);
    let cfg_path = std::env::temp_dir().join("couchlink-hook").join(format!("{}-{n}.json", std::process::id()));
    if let Err(e) = proxy::write_config(&cfg_path, config) {
        eprintln!("couchlinkd: cannot write the hook config: {e}");
        let _ = proxy::uninstall(&s.path());
        return Ok(None);
    }
    let mut with_env = spec.clone();
    with_env.env.insert(proxy::CONFIG_ENV.to_string(), cfg_path.display().to_string());
    let mut launched = match CommandLauncher.launch(&with_env) {
        Ok(l) => l,
        Err(e) => {
            let _ = std::fs::remove_file(&cfg_path);
            return Err(e);
        }
    };
    let connected = couchlink_hook::HookHandle::connect(launched.child.pid(), STANDIN_WAIT);
    // The stand-in has read its config by now (or never will); the file is not needed any more.
    let _ = std::fs::remove_file(&cfg_path);
    match connected {
        Ok(handle) => {
            if let Some(k) = kbm.as_ref() {
                super::rawkbm::add_pid(k.name(), launched.child.pid());
            }
            launched.child = Box::new(Proxied { inner: launched.child, _handle: handle, _feed: feed.take(), _kbm: kbm.take() });
            launched.hooked = true;
            Ok(Some(launched))
        }
        Err(e) => {
            eprintln!("couchlinkd: the {} stand-in did not start in {}: {e}; injecting instead", s.name, spec.exe.display());
            launched.child.kill();
            Ok(None)
        }
    }
}

/// The fallback: start the copy held at its entry point and load the hook DLL into it from outside.
fn launch_injected(
    spec: &LaunchSpec,
    config: &couchlink_hook::HookConfig,
    feed: Option<super::padfeed::FeedGuard>,
    kbm: Option<super::rawkbm::KbmGuard>,
) -> Result<Launched, String> {
    if couchlink_hook::dll::dll_path(false).is_err() && couchlink_hook::dll::dll_path(true).is_err() {
        return CommandLauncher.launch(spec);
    }
    let args = couchlink_hook::join_args(&spec.args);
    let held = couchlink_hook::launch_suspended(&spec.exe, &args, &spec.env, Some(&spec.cwd))
        .map_err(|e| format!("cannot start {}: {e}", spec.exe.display()))?;
    let job = Job::adopt_pid(held.pid());
    let handle = match couchlink_hook::inject(&held, config) {
        Ok(h) => h,
        Err(e) => {
            held.terminate();
            return Err(format!("could not set up controls for {}: {e}", spec.exe.display()));
        }
    };
    couchlink_hook::resume(&held).map_err(|e| {
        held.terminate();
        format!("could not start {}: {e}", spec.exe.display())
    })?;
    if let Some(k) = kbm.as_ref() {
        super::rawkbm::add_pid(k.name(), held.pid());
    }
    Ok(Launched { child: Box::new(Hooked { held, _handle: handle, _feed: feed, _kbm: kbm, job }), hooked: true })
}

/// A seat on its own Steam account: the copy is started as that seat's helper Windows user, with the stand-in hook
/// (injection across users is not done), feeds that this one other user may read, and saves in that user's own
/// profile (no redirection needed).
fn launch_as_seat_user(spec: &LaunchSpec, account: &couchlink_steam::AccountsConfig) -> Result<Launched, String> {
    let user = account.user_name();
    let mut env: Vec<(String, String)> = spec.env.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
    let args = couchlink_hook::join_args(&spec.args);
    let start = |env: &[(String, String)]| {
        couchlink_steam::accounts_launch(account, &spec.exe, &args, &spec.cwd, env).map_err(|e| format!("cannot start {} as {user}: {}", spec.exe.display(), e.user_message()))
    };
    if !wants_hook(spec) {
        let l = start(&env)?;
        return Ok(Launched { child: Box::new(AsUser::new(l, None, None, None)), hooked: false });
    }
    let kbm = spec.seat.and_then(|seat| {
        let tag = format!("{}-{}", std::process::id(), LAUNCHES.fetch_add(1, Ordering::Relaxed));
        super::rawkbm::attach_shared(&super::rawkbm::feed_name(tag, seat as u32), &spec.devices, Some(&user)).ok()
    });
    let feed = spec.seat.and_then(|seat| {
        let tag = format!("{}-{}", std::process::id(), LAUNCHES.fetch_add(1, Ordering::Relaxed));
        let kbm_name = kbm.as_ref().map(|g| g.name().to_string());
        super::padfeed::attach_for_seat(&super::padfeed::feed_name(tag, seat as u32), &spec.devices, Some(seat), kbm_name.as_deref(), Some(&user)).ok()
    });
    let config = couchlink_hook::HookConfig {
        pad: pad_slot(&spec.devices),
        feed: feed.as_ref().map(|g| g.name().to_string()),
        focus: true,
        locks: spec.locks.clone(),
        cow_root: Some(spec.game_dir.clone()),
        saves: Vec::new(),
        kbm_feed: kbm.as_ref().map(|g| g.name().to_string()),
        fake_cursor: kbm.is_some() && super::rawkbm::show_cursors(),
        hook_children: spec.hook_children,
        own_pads: Some(own_pad_paths(&spec.devices)),
        preload: spec.preload.clone(),
        no_overlay: spec.no_overlay,
        // The overlay channels of this seat's own Steam (see couchlink_steam::OVERLAY_CHANNELS).
        steam_names: couchlink_steam::OVERLAY_CHANNELS.iter().map(|n| n.to_string()).collect(),
        steam_suffix: spec.run_as.as_ref().map(|a| a.overlay_suffix()),
        ..Default::default()
    };
    let s = stand_in_for(spec).ok_or_else(|| {
        format!("{} cannot run on its own Steam account yet: none of Couchlink's stand-in DLLs fits it", spec.exe.display())
    })?;
    proxy::install(s.name, s.x86, &s.dir).map_err(|e| format!("cannot place the {} stand-in: {e}", s.name))?;
    // The helper user cannot read this user's temp folder; the copy's own folder is shared with it.
    let n = LAUNCHES.fetch_add(1, Ordering::Relaxed);
    let cfg_path = spec.game_dir.join(format!(".couchlink-hook-{}-{n}.json", std::process::id()));
    proxy::write_config(&cfg_path, &config).map_err(|e| format!("cannot write the hook config: {e}"))?;
    env.push((proxy::CONFIG_ENV.to_string(), cfg_path.display().to_string()));
    let launched = start(&env);
    let launched = match launched {
        Ok(l) => l,
        Err(e) => {
            let _ = std::fs::remove_file(&cfg_path);
            return Err(e);
        }
    };
    let pid = launched.pid;
    if let Some(k) = kbm.as_ref() {
        super::rawkbm::add_pid(k.name(), pid);
    }
    let connected = couchlink_hook::HookHandle::connect(pid, STANDIN_WAIT);
    let _ = std::fs::remove_file(&cfg_path);
    let child = AsUser::new(launched, None, feed, kbm);
    match connected {
        Ok(handle) => Ok(Launched { child: Box::new(child.with_hook(handle)), hooked: true }),
        Err(e) => {
            let mut child = child;
            child.kill();
            Err(format!("the input hook did not start in {} as {user}: {e}", spec.exe.display()))
        }
    }
}

/// A copy running as a seat's helper user. Only the process handle from its start lets this user wait for it and end
/// it; it is also put in a job so the processes it starts end with it.
struct AsUser {
    pid: u32,
    process: windows_sys::Win32::Foundation::HANDLE,
    job: Option<Job>,
    _handle: Option<couchlink_hook::HookHandle>,
    _feed: Option<super::padfeed::FeedGuard>,
    _kbm: Option<super::rawkbm::KbmGuard>,
}

// SAFETY: a process handle may be used and closed from any thread.
unsafe impl Send for AsUser {}

impl AsUser {
    fn new(
        l: couchlink_steam::LaunchedAs,
        handle: Option<couchlink_hook::HookHandle>,
        feed: Option<super::padfeed::FeedGuard>,
        kbm: Option<super::rawkbm::KbmGuard>,
    ) -> AsUser {
        let process = l.process as windows_sys::Win32::Foundation::HANDLE;
        AsUser { pid: l.pid, process, job: Job::adopt_handle(process), _handle: handle, _feed: feed, _kbm: kbm }
    }

    fn with_hook(mut self, handle: couchlink_hook::HookHandle) -> AsUser {
        self._handle = Some(handle);
        self
    }
}

impl Child for AsUser {
    fn pid(&self) -> u32 {
        self.pid
    }

    fn try_wait(&mut self) -> Result<Option<i32>, String> {
        let mut code = 0u32;
        // SAFETY: the handle is owned by this value.
        if unsafe { windows_sys::Win32::System::Threading::GetExitCodeProcess(self.process, &mut code) } == 0 {
            return Err(format!("cannot check on process {}", self.pid));
        }
        Ok(if code == 259 { None } else { Some(code as i32) })
    }

    fn diagnostics(&self) -> Option<String> {
        self._handle.as_ref()?.status().ok().map(|s| format!("{s:#?}"))
    }

    fn kill(&mut self) {
        match &self.job {
            Some(job) => job.terminate(),
            // SAFETY: the handle is owned by this value.
            None => unsafe {
                windows_sys::Win32::System::Threading::TerminateProcess(self.process, 1);
            },
        }
    }
}

impl Drop for AsUser {
    fn drop(&mut self) {
        // SAFETY: closing the handle we own.
        unsafe { windows_sys::Win32::Foundation::CloseHandle(self.process) };
    }
}

/// A copy that loaded the stand-in itself. The pipe stays open for status queries while the game runs.
struct Proxied {
    inner: Box<dyn Child>,
    _handle: couchlink_hook::HookHandle,
    _feed: Option<super::padfeed::FeedGuard>,
    _kbm: Option<super::rawkbm::KbmGuard>,
}

impl Child for Proxied {
    fn pid(&self) -> u32 {
        self.inner.pid()
    }

    fn try_wait(&mut self) -> Result<Option<i32>, String> {
        self.inner.try_wait()
    }

    fn kill(&mut self) {
        self.inner.kill()
    }

    fn diagnostics(&self) -> Option<String> {
        self._handle.status().ok().map(|s| format!("{s:#?}"))
    }
}

struct Hooked {
    held: couchlink_hook::Launched,
    /// Kept so the hook's pipe stays open for status queries while the game runs.
    _handle: couchlink_hook::HookHandle,
    /// The pad feed stays registered until the game is gone.
    _feed: Option<super::padfeed::FeedGuard>,
    /// The keyboard and mouse feed stays registered until the game is gone.
    _kbm: Option<super::rawkbm::KbmGuard>,
    job: Option<Job>,
}

impl Child for Hooked {
    fn pid(&self) -> u32 {
        self.held.pid()
    }

    fn try_wait(&mut self) -> Result<Option<i32>, String> {
        Ok(self.held.exit_code().map(|c| c as i32))
    }

    fn diagnostics(&self) -> Option<String> {
        self._handle.status().ok().map(|s| format!("{s:#?}"))
    }

    fn kill(&mut self) {
        match &self.job {
            Some(job) => job.terminate(),
            None => self.held.terminate(),
        }
    }
}

/// By hand: Shift+Tab for Steam's overlay as in a session. `CL_OVERLAY_TEST` names a folder with a game that uses the
/// Steam API (`steam_api64.dll`, `steam_appid.txt`, the version.dll stand-in next to its exe `ovtest.exe`). Every
/// keyboard of this PC becomes the copy's own; the copy starts in the background with Steam's overlay preloaded, and
/// Shift+Tab on a keyboard (with another window in front) must open the overlay and bring the copy in front.
#[cfg(test)]
mod overlay_by_hand {
    use super::*;

    #[test]
    #[ignore = "opens a test window for a person to press Shift+Tab in, for 2 minutes"]
    fn shift_tab_on_a_players_keyboard_opens_steams_overlay() {
        let dir = PathBuf::from(std::env::var("CL_OVERLAY_TEST").expect("CL_OVERLAY_TEST names the test game's folder"));
        super::super::rawkbm::start().unwrap();
        std::thread::sleep(Duration::from_secs(1));
        let keyboards: Vec<String> =
            super::super::rawkbm::devices().into_iter().filter(|d| d.kind == super::super::rawkbm::Kind::Keyboard).map(|d| d.id).collect();
        let name = super::super::rawkbm::feed_name("overlay-test", 1);
        let _feed = super::super::rawkbm::attach(&name, &keyboards).unwrap();
        super::super::rawkbm::set_steam_overlay(true, super::super::window::bring_to_front, super::super::window::release_focus_now);
        let steam = couchlink_steam::steam_root().unwrap();
        let config = couchlink_hook::HookConfig {
            focus: true,
            kbm_feed: Some(name.clone()),
            preload: vec![steam.join("GameOverlayRenderer64.dll"), steam.join("GameOverlayRenderer.dll")],
            ..Default::default()
        };
        let cfg = dir.join("hook-session.json");
        proxy::write_config(&cfg, &config).unwrap();
        let mut child = std::process::Command::new(dir.join("ovtest.exe"))
            .current_dir(&dir)
            .env(proxy::CONFIG_ENV, &cfg)
            .envs([("SteamAppId", "480"), ("SteamGameId", "480"), ("SteamOverlayGameId", "480")])
            .spawn()
            .unwrap();
        super::super::rawkbm::add_pid(&name, child.id());
        std::thread::sleep(Duration::from_secs(4));
        super::super::window::release_focus_now();
        eprintln!("the test window runs: click another window, then press Shift+Tab on a keyboard");
        std::thread::sleep(Duration::from_secs(120));
        let _ = child.kill();
        super::super::rawkbm::set_steam_overlay(false, super::super::window::bring_to_front, super::super::window::release_focus_now);
    }
}

/// By hand: a copy whose player has no controller, with Steam's overlay preloaded, must see no controller at all, even
/// with Steam Input on. `CL_PAD_TEST` names the folder of `ovtest3.exe` (a Steam API program that logs every XInput
/// change to ovtest.log, with the version.dll stand-in next to it); press buttons on a controller while it runs.
#[cfg(test)]
mod pads_by_hand {
    use super::*;

    #[test]
    #[ignore = "opens a test window for a person to press controller buttons in, for 90 seconds"]
    fn a_copy_without_a_controller_sees_none_with_steams_overlay() {
        let dir = PathBuf::from(std::env::var("CL_PAD_TEST").expect("CL_PAD_TEST names the test game's folder"));
        let name = super::super::padfeed::feed_name(format!("pad-test-{}", std::process::id()), 1);
        let _feed = super::super::padfeed::attach_for_seat(&name, &[], Some(1), None, None).unwrap();
        let steam = couchlink_steam::steam_root().unwrap();
        let config = couchlink_hook::HookConfig {
            focus: true,
            feed: Some(name.clone()),
            own_pads: Some(Vec::new()),
            preload: vec![steam.join("GameOverlayRenderer64.dll"), steam.join("GameOverlayRenderer.dll")],
            ..Default::default()
        };
        let cfg = dir.join("hook-pads.json");
        proxy::write_config(&cfg, &config).unwrap();
        let mut child = std::process::Command::new(dir.join("ovtest3.exe"))
            .current_dir(&dir)
            .env(proxy::CONFIG_ENV, &cfg)
            .envs([("SteamAppId", "480"), ("SteamGameId", "480"), ("SteamOverlayGameId", "480")])
            .spawn()
            .unwrap();
        eprintln!("the test window runs: press buttons on a controller");
        let _ = child.wait();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use std::time::Instant;

    /// The hook crate's test program, if hook/build.ps1 has built it.
    fn test_target() -> Option<PathBuf> {
        let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../hook/build/x64/test_target.exe");
        p.is_file().then_some(p)
    }

    #[test]
    fn a_seat_gets_a_stand_in_dll_that_the_journal_takes_away_again() {
        let Some(target) = test_target() else {
            println!("SKIP (hook/build/x64/test_target.exe is not built)");
            return;
        };
        let root = std::env::temp_dir().join(format!("couchlinkd-standin-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let game = root.join("game");
        std::fs::create_dir_all(&game).unwrap();
        let exe = game.join("test_target.exe");
        std::fs::copy(&target, &exe).unwrap();
        let (out, stop) = (root.join("out.json"), root.join("stop"));
        let spec = LaunchSpec {
            seat: Some(0),
            exe: exe.clone(),
            args: vec!["--out".into(), out.display().to_string(), "--wait-file".into(), stop.display().to_string(), "--timeout-ms".into(), "60000".into(), "--xinput".into(), "none".into()],
            env: BTreeMap::new(),
            cwd: game.clone(),
            game_dir: game.clone(),
            devices: vec![],
            locks: vec![],
            input: Default::default(),
            saves: vec![],
            hook_children: false,
            run_as: None,
            linux: None,
            log: None,
            block_desktop_kbm: false,
            preload: Vec::new(),
            no_overlay: false,
        };
        let undoers = Undoers::new();
        register_undoers(&undoers);
        let (mut journal, _) = Journal::open(&root.join("journal.json"));

        HookLauncher.prepare(&spec, &mut journal).unwrap();
        assert_eq!(journal.changes().len(), 1, "the stand-in is journalled before it is written");
        let stand_in = game.join(format!("{}.dll", proxy::pick(&game, &exe).unwrap().name.expect("the target imports a stand-in name")));
        assert!(!stand_in.exists());

        let mut launched = HookLauncher.launch(&spec).unwrap();
        assert!(launched.hooked);
        assert!(proxy::is_ours(&stand_in), "the stand-in for the target's import is placed next to it");
        // The config file is gone once the stand-in has it.
        let leftovers = std::fs::read_dir(std::env::temp_dir().join("couchlink-hook")).map(|d| d.count()).unwrap_or(0);
        assert!(leftovers < 1000);

        launched.child.kill();
        let t = Instant::now();
        while launched.child.try_wait().unwrap().is_none() {
            assert!(t.elapsed() < Duration::from_secs(10), "test target did not die");
            std::thread::sleep(Duration::from_millis(20));
        }
        drop(launched);
        // The game's handle on the DLL goes away with the process; give the system a moment.
        std::thread::sleep(Duration::from_millis(300));
        let report = journal.replay(&undoers);
        assert!(report.failed.is_empty(), "{:?}", report.failed);
        assert!(!stand_in.exists(), "undo removes the stand-in");
        let _ = std::fs::remove_dir_all(&root);
    }
}

//! Letting go of game copies nobody plays. A copy is hardlinks, which take no space while the game is installed, but
//! hold on to its files after it is uninstalled (and file managers count them at full size either way). At start-up the
//! links of games that are gone, or were not played for a while, are taken out; the next start puts them back. What a
//! game wrote in its copy (saves, settings) and the real copies a recipe asks for always stay.

use super::copies::{self, Manifest};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Copies not played for this long lose their links.
const KEEP: Duration = Duration::from_secs(7 * 24 * 60 * 60);

/// Held while copies are made or cleaned, so neither works on the other's files.
static BUSY: Mutex<()> = Mutex::new(());
/// Copies waiting to be made: a clean-up stops for them.
static WAITING: AtomicUsize = AtomicUsize::new(0);

/// Taken by `copies::sync`; a clean-up under way stops at the next file.
pub(super) fn begin_sync() -> MutexGuard<'static, ()> {
    WAITING.fetch_add(1, Ordering::SeqCst);
    let g = BUSY.lock().unwrap_or_else(|e| e.into_inner());
    WAITING.fetch_sub(1, Ordering::SeqCst);
    g
}

/// What tells hardlinks of one file apart from other files, and how many there are.
struct Link {
    id: (u64, u64),
    count: u64,
}

#[cfg(windows)]
fn link_of(p: &Path) -> Option<Link> {
    use std::os::windows::fs::OpenOptionsExt;
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Storage::FileSystem::{BY_HANDLE_FILE_INFORMATION, GetFileInformationByHandle};
    // No access rights asked for: reading attributes works on files that are open elsewhere.
    let f = std::fs::OpenOptions::new().access_mode(0).open(p).ok()?;
    // SAFETY: a plain C struct for which all zeroes is valid, filled in by the call below.
    let mut i: BY_HANDLE_FILE_INFORMATION = unsafe { std::mem::zeroed() };
    // SAFETY: `f` is an open file handle and `i` outlives the call.
    if unsafe { GetFileInformationByHandle(f.as_raw_handle() as _, &mut i) } == 0 {
        return None;
    }
    let id = (u64::from(i.nFileIndexHigh) << 32) | u64::from(i.nFileIndexLow);
    Some(Link { id: (u64::from(i.dwVolumeSerialNumber), id), count: u64::from(i.nNumberOfLinks) })
}

#[cfg(unix)]
fn link_of(p: &Path) -> Option<Link> {
    use std::os::unix::fs::MetadataExt;
    let m = p.symlink_metadata().ok()?;
    Some(Link { id: (m.dev(), m.ino()), count: m.nlink() })
}

struct Found {
    path: PathBuf,
    link: Link,
    /// Couchlink put it here and nothing changed it since.
    untouched: bool,
}

/// Cleans every game's copies under `roots`. `gone` says that a game (by recipe id) is no longer in Couchlink.
/// Returns how many links were taken out.
pub fn clean(roots: &[PathBuf], gone: &dyn Fn(&str) -> bool) -> usize {
    let mut removed = 0;
    for root in roots {
        for game in std::fs::read_dir(root).into_iter().flatten().flatten() {
            if !game.file_type().is_ok_and(|t| t.is_dir()) {
                continue;
            }
            let _busy = BUSY.lock().unwrap_or_else(|e| e.into_inner());
            removed += clean_game(&game.path(), gone(&game.file_name().to_string_lossy()), KEEP);
        }
    }
    removed
}

/// The seats that have copies here (a folder of links and its list; Linux layers have no list and are left alone).
fn seats(game: &Path) -> Vec<(usize, Manifest, SystemTime)> {
    (0..couchlink_core::MAX_SEATS)
        .filter_map(|seat| {
            let list = copies::manifest_path(game, seat);
            let played = list.metadata().and_then(|m| m.modified()).ok()?;
            let manifest = serde_json::from_str(&std::fs::read_to_string(&list).ok()?).ok()?;
            copies::seat_dir(game, seat).is_dir().then_some((seat, manifest, played))
        })
        .collect()
}

fn clean_game(game: &Path, gone: bool, keep: Duration) -> usize {
    let mut seats = seats(game);
    let Some(last) = seats.iter().map(|s| s.2).max() else { return 0 };
    let uninstalled = seats.iter().any(|(_, m, _)| m.source.as_ref().is_some_and(|s| !s.exists()));
    let old = SystemTime::now().duration_since(last).is_ok_and(|age| age >= keep);
    // Once cleaned, a game is not looked through again until its week is over.
    let nothing_left = seats.iter().all(|(_, m, _)| m.cleaned);
    if !old && (nothing_left || !(gone || uninstalled)) {
        return 0;
    }
    let mut found = Vec::new();
    for (seat, manifest, _) in &seats {
        let dir = copies::seat_dir(game, *seat);
        let made = dir.metadata().and_then(|m| m.created()).ok();
        if !scan(&dir, "", manifest, made, &mut found) {
            return 0;
        }
    }
    let mut here: HashMap<(u64, u64), u64> = HashMap::new();
    for f in &found {
        *here.entry(f.link.id).or_default() += 1;
    }
    let mut removed = 0;
    for f in &found {
        if WAITING.load(Ordering::SeqCst) > 0 {
            return removed;
        }
        // Its content is also outside the copies (the installed game), or it is only the game's own old file.
        let elsewhere = f.link.count > here[&f.link.id];
        if (elsewhere || f.untouched) && copies::unlink(&f.path).is_ok() {
            removed += 1;
        }
    }
    for (seat, manifest, _) in &mut seats {
        drop_empty_dirs(&copies::seat_dir(game, *seat));
        manifest.links.clear();
        manifest.cleaned = true;
        let _ = std::fs::write(copies::manifest_path(game, *seat), serde_json::to_string(manifest).expect("serialise manifest"));
    }
    removed
}

/// Lists the files of one seat's copy that may be links. False when copies are waiting to be made.
fn scan(dir: &Path, rel: &str, manifest: &Manifest, made: Option<SystemTime>, out: &mut Vec<Found>) -> bool {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        if WAITING.load(Ordering::SeqCst) > 0 {
            return false;
        }
        let name = e.file_name().to_string_lossy().to_string();
        let child = if rel.is_empty() { name } else { format!("{rel}/{name}") };
        let Ok(ft) = e.file_type() else { continue };
        if ft.is_dir() {
            if !scan(&e.path(), &child, manifest, made, out) {
                return false;
            }
        } else if ft.is_file() && !manifest.copies.contains_key(&child) {
            let (Some(link), Ok(meta)) = (link_of(&e.path()), e.path().metadata()) else { continue };
            let untouched = match manifest.links.get(&child) {
                Some(stamp) => *stamp == copies::stamp(&meta),
                // Lists from before 0.1.31 do not name the links. Only Couchlink makes hardlinks here, and a file not
                // written since the copy was made holds nothing of the player's.
                None => link.count > 1 && made.is_some_and(|t| meta.modified().is_ok_and(|m| m < t)),
            };
            out.push(Found { path: e.path(), link, untouched });
        }
    }
    true
}

fn drop_empty_dirs(dir: &Path) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        if e.file_type().is_ok_and(|t| t.is_dir()) {
            drop_empty_dirs(&e.path());
            // Only goes when nothing is in it.
            let _ = std::fs::remove_dir(e.path());
        }
    }
}

/// Every folder copies can be in: the state folder's, and one on each drive.
pub fn roots(state_dir: &Path) -> Vec<PathBuf> {
    #[allow(unused_mut)]
    let mut out = vec![state_dir.join("instances")];
    #[cfg(windows)]
    {
        use windows_sys::Win32::Storage::FileSystem::{GetDriveTypeW, GetLogicalDrives};
        // SAFETY: no arguments, returns a bit per drive letter.
        let drives = unsafe { GetLogicalDrives() };
        for i in (0..26u8).filter(|i| drives & (1 << i) != 0) {
            let root = format!("{}:\\", (b'A' + i) as char);
            let wide: Vec<u16> = root.encode_utf16().chain([0]).collect();
            // SAFETY: `wide` is a zero-terminated string that outlives the call. 2 and 3: removable and fixed drives.
            if matches!(unsafe { GetDriveTypeW(wide.as_ptr()) }, 2 | 3) {
                out.push(Path::new(&root).join(copies::DRIVE_COPIES));
            }
        }
    }
    out
}

const NOTE: &str = "About this folder.txt";

/// Says in the copies folder itself why it looks so big.
pub(super) fn write_note(root: &Path) {
    let path = root.join(NOTE);
    if !path.exists() {
        let _ = std::fs::write(
            path,
            "These are Couchlink's copies of your games, one per player.\r\n\r\n\
             They are links to the installed game's files, so they take almost no extra space, even though the file\r\n\
             manager counts them at full size. Links of games you have not played for a week, or have uninstalled,\r\n\
             are removed when Couchlink starts and come back when you play again.\r\n\r\n\
             Deleting a copy does not delete your game, but it does delete saves the game keeps in that copy.\r\n",
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::copies::{Excludes, seat_dir, sync};
    use std::sync::atomic::AtomicBool;

    static GO: AtomicBool = AtomicBool::new(false);

    fn rig(tag: &str) -> (PathBuf, PathBuf, PathBuf) {
        let d = std::env::temp_dir().join(format!("couchlinkd-clean-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let game = d.join("game");
        std::fs::create_dir_all(game.join("data")).unwrap();
        std::fs::write(game.join("data/big.pak"), "pak").unwrap();
        std::fs::write(game.join("own.ini"), "a=1").unwrap();
        std::thread::sleep(Duration::from_millis(50));
        let inst = d.join("instances").join("g");
        for seat in 0..2 {
            sync(&game, &inst, seat, &["own.ini".to_string()], &Excludes::default(), &GO).unwrap();
            std::fs::write(seat_dir(&inst, seat).join("slot.sav"), "save").unwrap();
        }
        (d, game, inst)
    }

    /// A clean-up gives way to copies being made, which other tests do at the same time: it is run until it is through.
    fn through(mut run: impl FnMut() -> usize) -> usize {
        let mut total = 0;
        for _ in 0..100 {
            total += run();
            if total >= 2 {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        total
    }

    fn check_clean(inst: &Path) {
        for seat in 0..2 {
            let s = seat_dir(inst, seat);
            assert!(!s.join("data").exists(), "links and empty folders go");
            assert!(s.join("slot.sav").is_file() && s.join("own.ini").is_file(), "saves and real copies stay");
        }
    }

    #[test]
    fn a_recent_copy_stays_and_an_old_one_loses_its_links_until_played_again() {
        let (d, game, inst) = rig("old");
        assert_eq!(clean_game(&inst, false, KEEP), 0);
        assert!(seat_dir(&inst, 0).join("data/big.pak").is_file());
        assert_eq!(through(|| clean_game(&inst, false, Duration::ZERO)), 2);
        check_clean(&inst);
        assert!(game.join("data/big.pak").is_file(), "the game itself is untouched");
        sync(&game, &inst, 0, &["own.ini".to_string()], &Excludes::default(), &GO).unwrap();
        assert!(seat_dir(&inst, 0).join("data/big.pak").is_file(), "playing again brings it back");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn an_uninstalled_or_removed_game_is_let_go_at_once() {
        let (d, game, inst) = rig("gone");
        std::fs::remove_dir_all(&game).unwrap();
        assert_eq!(through(|| clean(&[d.join("instances")], &|_| false)), 2, "nothing else holds these files");
        check_clean(&inst);
        let _ = std::fs::remove_dir_all(&d);
        let (d, _, inst) = rig("removed");
        assert_eq!(through(|| clean(&[d.join("instances")], &|id| id == "g")), 2);
        check_clean(&inst);
        assert_eq!(clean(&[d.join("instances")], &|id| id == "g"), 0, "and not looked through again");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn copies_from_older_versions_are_cleaned_too_and_changed_files_stay() {
        let (d, game, inst) = rig("legacy");
        std::fs::write(game.join("prefs.dat"), "p").unwrap();
        for seat in 0..2 {
            std::fs::hard_link(game.join("prefs.dat"), seat_dir(&inst, seat).join("prefs.dat")).unwrap();
            std::fs::write(copies::manifest_path(&inst, seat), r#"{"copies":{"own.ini":[3,1]}}"#).unwrap();
        }
        std::fs::remove_dir_all(&game).unwrap();
        assert_eq!(through(|| clean_game(&inst, true, KEEP)), 2);
        check_clean(&inst);
        assert!(seat_dir(&inst, 0).join("prefs.dat").is_file(), "written after the copy was made, and nowhere else");
        let _ = std::fs::remove_dir_all(&d);
    }
}

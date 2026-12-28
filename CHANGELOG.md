# Changelog

What changed in each Couchlink release. Downloads and older notes are on the
[releases page](https://github.com/cranebeaker/couchlink/releases).

## 0.1.35

### Added

- **Steam: One per player**, in the sheet of a Steam game without a recipe. Every copy gets a Steam identity of its own
  on this PC, for games that let only one of two copies on the same account join (Valheim and Enshrouded, by the
  reports). Online servers that check Steam accounts will refuse these copies.
- **Works** instead of "Try it" on games that players report working without a recipe. Crusader Kings III is the first,
  reported by Pax.

### Fixed

- **One mouse controlling two games.** A mouse without a player moved whichever game was under the pointer, also when the
  players had mice of their own. It now does that only while no player has a mouse.
- **A second cursor over the games of players on controllers.** The PC's own pointer is hidden there too.
- **The PC's mouse clicking beside its pointer.** Moving a controller player's game with the PC's mouse now goes to the
  exact place instead of adding up movements.
- **Steam's overlay opening although it is switched off.** Steam's own library brought it into the game; it is now kept
  out.
- **A laptop's touchpad** is called Built-in touchpad instead of Microsoft HIDI2C Device, and controllers of one name are
  numbered.
- **Grand Theft Auto V with Paragon**: picking ParaPlay.exe by hand now also gives each player their own login and
  settings, and with both editions' programs in the folder Couchlink takes the one for the installed edition.

## 0.1.34

### Fixed

- **Two mice pulling at each other's cursors.** A gaming mouse has a keyboard part for its macro keys, and Couchlink
  listed such a mouse as a keyboard. Left without a player, it moved the cursor of whichever game was under the
  pointer. It is now listed as the mouse it is; put it on its player once more. Reported by Pax.
- **Keyboards that do not exist.** A laptop's keyboard and the chip behind its Fn keys and lights are now one keyboard
  in Players.
- **Steam's overlay opening by itself.** After a player closed it with the mouse, their copy kept listening to everyone's
  real keyboard. A Shift key could also stay held when its keyboard was moved to another player or unplugged, which made
  the next Tab open the overlay. Alt+Shift+Tab no longer opens it either.
- **Clicks landing beside the cursor in Unity games** (Valheim and others under "Try it"). They started full screen and
  went on measuring the mouse against the whole screen when Couchlink gave them a part of it. They now start in a
  window of the player's size, and the window size you play with on your own comes back afterwards. Reported by Pax.
- **Paradox games with a program picked by hand** (Crusader Kings and others) shared one settings folder between the
  players, so the copies overwrote each other's settings. Each player has their own again.
- **ERR_NO_LAUNCHER in Grand Theft Auto V** is now recognised as an error and explained: the game only starts through
  Rockstar's own launcher. With Paragon's program in the game's folder, "Try it" starts that for each player instead,
  with a login and game settings of their own.

## 0.1.33

### Fixed

- **A third mouse cursor over the games.** Every player's mouse also moves the PC's own pointer, which showed over the
  games next to the players' cursors. It is now hidden over a copy that has a cursor of its own. Reported by Pax.
- **Games that look for another copy of themselves by window** now miss the other players' copies, which have their own
  folders. The check that recognises those copies looked for a misspelt name.

## 0.1.32

### Added

- **Slay the Spire 2** has a recipe, for 2 to 4 players. By etcet.

### Fixed

- **Crusader Kings III closed right after it started.** The game keeps the window procedure it finds on its window and
  calls it for what it does not handle itself. It found Couchlink's, which called the game again, round and round until
  the game crashed. The game now sees its own procedure, and Couchlink's no longer answers itself. Other games that set
  up their window the same way are helped too. Reported by Pax.
- **A controller that drops out mid-game gets its player back** (issue 21, by etcet). The game no longer sees its
  controller unplugged: it rests until the controller returns, and keys or buttons that were held are let go. A
  controller Couchlink can recognise goes straight back to its player; an Xbox controller does after a button press.
  A press never makes a new player in the middle of a game, and the PC's own keyboard never takes the place of a player
  whose controller dropped out.

## 0.1.31

### Fixed

- **A launcher's whole library is no longer copied for every player.** When LaunchBox (or another launcher), a whole
  drive or a folder full of games was added as one game, each player's copy held everything in it. Couchlink now says
  why it cannot add such a folder, and ignores one an older version added; a game that lies loose in one needs a
  folder of its own. Reported by ShadySaiyan and Pax.
- **Copies let go of games you do not play.** Copies are links to the installed game and take almost no extra space,
  but they kept a game's files on the disk after it was uninstalled. Links of games that are gone, or were not played
  for a week, are now removed when Couchlink starts and come back at the next start of the game. Saves stay. Files
  an update removes from a game leave the copies too, and a note in the folder explains the size Windows shows.
- **Paradox games start the game, not the Paradox launcher** (Crusader Kings and others under "Try it"), and every
  player gets their own settings and saves folder.

## 0.1.30

### Added

- **Linux and Steam Deck: more in "Save full report"** (issue 18). This release only adds logging; games run as in
  0.1.29. The report now says:
  - whether the session ran in Game Mode or desktop mode, why, which device it is, and the gamescope, KWin and
    Xwayland found and running,
  - for each player's copy, which Steam library it has loaded (the Goldberg emulator's or real Steam's), the Steam
    files and Goldberg settings in its folder as the copy sees them, and the network ports it has open,
  - each copy's windows next to the region they belong on, every time a window has to be put back on its region,
    and how often the active window changes,
  - the full command each copy starts with.

## 0.1.29

### Fixed

- **Rumble reaches every controller of a merged pad.** With Give to Windows, a game's vibration on the merged
  controller only reached one of the real controllers; it now goes to all of them.
- **Hiding the original controllers.** The controller's device path was read wrongly, so HidHide was never told to
  hide it. It is now, and if HidHide refuses because Couchlink is not an administrator, Windows asks once and the
  same commands run with permission.
- **Steam Deck: starting a copy with the Goldberg Steam emulator** failed with "Value too large for defined data
  type" when setting `steam_api64.dll` aside. Where the file system refuses to rename a file, Couchlink now copies
  it and removes the original instead (issue 18).

## 0.1.28

### Added

- **Install the drivers from Couchlink.** Give to Windows needs two free drivers by Nefarius (ViGEmBus for the merged
  controller, HidHide to hide the originals). When one is missing, the Players page now has an Install it button: it
  downloads the newest installer from the maker's own GitHub page, checks that it is signed by the maker and runs it,
  and Windows asks for permission before anything is installed. Couchlink carries none of the driver code itself.

## 0.1.27

### Added

- **Give to Windows.** On the Players page, a seat's controllers can be sent to Windows as one merged virtual
  controller, so any game, emulator or program sees a single pad that plays what all of them do, with no help from
  Couchlink while it runs. Another PC's paired keyboard and mouse can be given to Windows the same way, played as
  this PC's own. A switch hides the original controllers from games (so only the merged one shows). The controller
  needs the ViGEmBus driver and hiding needs HidHide (both free downloads by Nefarius); the page says when one is
  missing. Asked for by ShadySaiyan, who would rather use Couchlink for this than to run emulators.

### Fixed

- **Two controllers in one seat in games that read the controllers themselves.** A game that opens the controllers
  directly (DirectInput, HID, Raw Input) saw them as two pads, the first as player 1, and the second did nothing. A
  seat with several controllers now shows the game only the merged XInput controller, so every controller plays.

## 0.1.26

### Fixed

- **Two controllers in one seat play as one.** Only the first controller of a player reached the game; the second was
  ignored. A player with several controllers now plays them as a single merged controller: buttons of all of them,
  the larger trigger, and for each stick whichever is pushed further. Controller remaps (the touchpad as L2, for
  one) work from either. Reported by ShadySaiyan.
- **The laptop's mouse ran the other PC's cursor off to a corner.** Mouse movement was worked out from the pointer's
  position, which keeps counting while the laptop's own pointer is held still, so the distance only grew. It is now
  read from the mouse itself (Raw Input), which counts each movement, and the pointer is held in a one pixel area so
  the moves do nothing on the laptop. Reported by ShadySaiyan.
- **Dolphin's "play_rec.dat could not be opened" warning.** The launcher's own copy of the game stayed open next to
  Couchlink's copies with its files. It now lets go of its files, names and ports as it is put away, so Couchlink's
  copies find nothing of it in their way.
- **PCSX2 asked for a BIOS that was there.** A copy made on the game's own drive started from a `\?\E:\` path, which
  PCSX2 cannot read its own folder from. Copies now start from a plain `E:\` path.
- **Menus and buttons of Qt programs.** Windows tells a program when the real pointer leaves its window, which it
  never is over a copy; Qt asks for it after every move and took each move for the pointer leaving. Those notices are
  no longer passed on.

### Changed

- The report now says where the first button presses of a copy went (which window, and whether the main window was
  blocked by a dialog), and where a crash happened with the places it was called from (this fixes the offsets that
  showed as `0xlx`). Reported for Devil May Cry 4 Special Edition's second copy and for the emulators' mouse, which
  still need those reports.

## 0.1.25

### Added

- **One player on a screen is enough.** A game that wants two or more players now starts with a single player placed,
  so two controllers in one seat make a merged controller for a single-player game. Asked for by ShadySaiyan.

### Fixed

- **A game started from a watched launcher opened an empty emulator.** Couchlink restarted the program without what the
  launcher had passed it, so PCSX2 and Dolphin opened with no game. Couchlink now starts every copy with the same
  arguments the launcher used (the game's file).
- **The launcher stopped counting playtime.** The launcher's own copy is no longer closed: it is stopped and hidden
  while Couchlink plays, and ends with the session, so the launcher counts the whole session as playtime.
- **Emulator dialogs and menus could not be used.** A dialog or menu on top of the emulator's window (PCSX2 and
  Dolphin's update question, menus, settings) now gets a player's mouse under the pointer and keys, instead of the
  blocked main window. Escape and Enter reach the dialog too.
- **A second copy of a game from its own folder.** The window check added in 0.1.24 only recognised copies that run
  from the same folder; copies from Couchlink's own folders are now recognised too, and the launcher's parked copy is
  left out of the check.

### Changed

- When a copy of a game crashes, the report and the game's log now say where (the program or library and the place in
  it), so a game that closes by itself a moment after it starts leaves something to work from. Reported for Devil May
  Cry 4 Special Edition's second copy, which still needs that report.

## 0.1.24

### Added

- **Watch a launcher.** Under Start from other apps, pick the program of any launcher, store or emulator menu. When it
  starts a game, Couchlink asks whether to play that game with your players instead, closes the copy the launcher
  started and starts it the Couchlink way. The answer can be kept for that game, and Ask again about every game
  forgets them. Nothing is closed when the players are not on a screen yet. Asked for by ShadySaiyan.
- **Win+D puts the games down too.** The games sit above every other window, so Win+D left them on screen. While a
  session runs, Win+D now hides them with the rest of the desktop, and the next Win+D brings them back. Asked for by
  ShadySaiyan.

### Fixed

- **A second copy of a game that looks for its own window.** Many games check for a window of their own before they
  start and quit when they find one. Copies running next to another copy of the same game no longer see each other's
  windows. Other programs' windows are found as before. Reported for Devil May Cry 4 Special Edition, which could not
  open a second copy; that game itself has not been tried here.

### Changed

- The report now says when a game hides or shows the cursor of a player on a keyboard and mouse, and which call did
  it. A cursor that goes away on a player's screen can be traced to the game's own call.

## 0.1.23

### Fixed

- **A laptop's mouse did not move the other PC's cursor** (the buttons and keys worked). On a laptop with display
  scaling (125% or 150%, as most have) every mouse move was read as a large jump, so the player's cursor stuck in a
  corner of their window. Mouse movement now reads the same pixels the laptop's pointer does. Thanks to ShadySaiyan
  for the report.

## 0.1.22

### New

- **A laptop as one more player.** Another PC on the same network lends its keyboard, mouse and controllers: pair
  it once with a 6 digit code (Players, Another PC), and "Laptop keyboard + mouse" and its controllers show up as
  devices that take a seat. No driver on either PC. See `docs/remote-input.md`.
- **Fallout: New Vegas co-op on nv-rs** (the FNV Co-Op package): a copy of the package per seat, player 1 hosts and
  the others join on this PC without a join code, and each window reads its seat's controller itself.

### Fixed

- **Saves that a game writes to a temporary file and then moves into place** (Moon Sweepers) now land in each
  player's own save folder, so they no longer fail or end up half written. Thanks to tloftis on GitHub.
- **Pairing a Bluetooth controller** from the app did nothing: the request lost its own id on the way.

## 0.1.21

### Fixed

- **The Library stayed empty on a PC with many Steam games** ("Looking for your games"), so added games never showed
  either. Couchlink looked through every Steam library once for each game, which took most of a minute with a few
  hundred games, and the app stopped waiting after five seconds. The list now takes a second or two, and the app waits
  for it and asks again if it fails.
- **A game that showed an error box instead of starting still counted as playing** (Steam's "Application load error",
  a missing DLL). The session now fails and shows the box's text.
- **The language and theme you pick are kept** for the next start.
- **Removing the virtual display said it was added**, and adding it said nothing.
- **Check for updates** now says how it went.
- **Saving a layout without a name** says to type one, and deleting a layout asks first.
- **Russian and Portuguese:** texts that were still English are translated (seat cards, Screens, the catalog, Settings),
  and two Settings buttons no longer cut off their Russian labels.
- The log now tells a session's story (start, each player's steps, errors, end), so "Copy log" can explain a failed
  start.
- "Add your game" no longer has a "Check my couchlink.json" button that checked nothing.

## 0.1.20

### Added

- **Couchlink in Brazilian Portuguese.** It follows a Portuguese system language, and Settings has a PT switch next to
  EN and RU. Thanks to CaduGimenes.

### Fixed

- **A game added by its program showed up as "Binaries"** (or "bin", "Win64"), and its copies held only that folder,
  without the game's data next to it. Couchlink now takes the game's own folder above those, and names the game after it.
- **Linux: a player's own Steam crashed on start and was never seen running.** Each player's Steam now gets an IPC
  address Linux Steam accepts, and Couchlink finds it while it runs. Thanks to CaduGimenes.
- **Linux: Proton games quit on start for a player on their own Steam** (older Steamworks games, such as Dead Island
  Riptide). The copy now keeps your home folder and still reaches that player's Steam. Thanks to CaduGimenes.

## 0.1.19

### Added

- **Couchlink remembers your last setup.** Starting a game saves who sat where with which devices, the screens and the
  layout. The next time Couchlink starts, each device goes back to its seat as it connects, also a controller turned
  on later, until you change a seat by hand.

### Fixed

- **The virtual display was drawn on top of your monitor** in Screens. It now sits next to the real monitors.
- **The window could not be moved while a dialog was open.** Drag it by its top edge, as usual.
- **A game could stall if its window was changed while a mod had it paused** (seen with REFramework in Resident Evil 7).
  Couchlink now leaves a window alone until it answers, tries again, and no longer waits on a game that stops answering.
  Recipes can also hold placement back with the new `window.place_after`, until a file or a line in it appears.
- **Copies on an exFAT or FAT32 drive failed with "Incorrect function".** The message now says copies need an NTFS drive.

## 0.1.18

### Added

- **Games started from a launcher are added on the fly.** LaunchBox, Playnite and shortcuts can start any game with
  `--play-exe`, and a game Couchlink does not know yet joins the Library first. A switch under Start from other apps
  turns this off.
- **Virtual display for streaming.** Screens can add a screen that exists only while a session plays on it, to stream
  to a TV with Steam Link and the like.
- **Show their Steam.** A player's own Steam that is already running gets its window shown, instead of being started
  again.
- Players shows a hint that four more seats open once the first four are taken (up to 8 players).

### Fixed

- **Shift+Tab did not open Steam's overlay for player 2.** A player on their own Steam account now gets their own
  overlay in their own copy, next to player 1's.
- **Shift+Tab again did not close the overlay.** It now closes it, for every player.
- **Player 2's Steam window vanished when a session started.** Their Steam was talking to yours and fell over as soon
  as a game started. Each Steam now keeps to its own.
- **Stopping a session could report a failed undo** because a game that was just closed still held Couchlink's DLL.
  Couchlink now waits for it to let go.

### Changed

- Sign in to your own Steam first: with players on their own accounts, Couchlink starts your Steam and waits for your
  sign-in before starting theirs.

## 0.1.17

### Fixed

- **With Steam Input on, a controller reached the wrong copy.** Steam hooks the game's controller reads and answered
  them with its own pick, so a pad could drive player 1 and player 2 at once, or a copy whose seat had no pad. Each
  copy now reads only its own player's controller, with Steam Input on or off.
- **PlayStation controllers were drawn with the Xbox layout.** The controller page now shows the d-pad top left and
  both sticks low, like a real DualSense or DualShock.

## 0.1.16

### Fixed

- **.NET games did not start: "the program did not reach its entry point".** Celeste and other games built on .NET
  (FNA and XNA games among them) never run their exe's own entry point, which Couchlink waited for before putting its
  controls in. Couchlink now waits for their .NET runtime instead.

## 0.1.15

### New

- **Shift+Tab opens Steam's overlay in a player's game.** Steam only takes Shift+Tab from the window in front, and
  during a session no game is. Now Shift+Tab on a player's own keyboard asks Steam to open the overlay in their copy
  and brings that copy in front so they can use it; Shift+Tab again or Esc closes it. Shift on its own does nothing
  new. It also works for the host after taking every keyboard and mouse (Ctrl+Shift+K).
- **Controllers move while games run.** A controller given to another player (or swapped) in Players reaches that
  player's game straight away, also for a player who started with only a keyboard. Taken away, it shows as unplugged.
- **Turn a controller off.** A power button on wireless controllers under Devices, and a button combo held for two
  seconds (Settings, Bindings; off by default) turn a Bluetooth or Xbox wireless controller off.
- **Pair a controller.** "Pair a controller" under Devices finds controllers in pairing mode (PlayStation, Switch,
  Xbox over Bluetooth) and pairs them. Windows only.
- **Player 1's Steam.** Player 1 has a Steam button too: whether your Steam runs, Open Steam, and the Steam folder
  Couchlink uses, with a way to pick another one when Steam is somewhere else.

### Fixed

- **Your Steam did not open by itself** for a game that needs Steam, when it had been closed: Couchlink took the
  account Steam leaves behind for a running Steam. It checks that Steam runs now.
- **Linux: player 2's Steam crashed on sign-in** in some setups: its helper programs now also get the seat's own IPC
  name, so they do not talk to your Steam.
- **Linux: reports say why a game stopped.** Each game's log has Wine's errors, and "Save full report" has each
  player's own Steam logs.

## 0.1.14

### New

- **Start from other apps.** A new page in the sidebar has the launch command for every installed game, with steps
  and copy buttons for Steam, Playnite and LaunchBox. `couchlink.exe --play <game>` starts the game with the players
  and screens set up in Couchlink, and starts Couchlink first when it is not running.
  - **Steam:** "Add to Steam" puts the game in your library as a non-Steam game (Steam closes and opens again to show
    it; your other non-Steam games stay, and the old list is kept as a backup). Press Play in Steam, Big Picture too.
  - **LaunchBox:** add Couchlink once as an emulator with `--play-exe`, and every game on that platform opens through
    Couchlink by itself.
  - **Desktop shortcut:** one button, with the game's own icon.
- **Steam per game.** Each game's page has Steam: Automatic, Needed or Not needed. Needed opens your Steam and every
  extra player's own Steam when a session starts, and waits until they are signed in. Automatic picks Needed for
  Steam games and games with online-fix, which now also say so on their page.

## 0.1.13

### New

- **Steam's overlay (Shift+Tab) in games on real Steam.** Couchlink starts each copy itself, so Steam never put
  its overlay in. Now each copy loads Steam's own overlay, also for players on their own Steam account, so Shift+Tab
  opens friends, invites and achievements for that player. On by default; each game's page has a switch to turn it
  off. Games on the Steam emulator have the same switch for its overlay.
- **Saved layouts.** In the screen editor, "Save layout" keeps the screen as it is, gaps included. Keep as many as
  you like and put any of them on a screen in any game. A game's page can pin one, so that game always starts with
  it.
- **Close a player's own Steam.** Players, a player's Steam account: "Close their Steam". Settings, General:
  "Close their Steam when a session ends". Your own Steam stays open.
- **Show a cursor for each player** (Settings, Bindings): turn off Couchlink's extra cursor for games that draw their
  own.
- **Keyboards and mice only control the games while a game is in front** (Settings, Bindings, on by default):
  typing in Discord or another app no longer reaches the games.

### Fixed

- **A game lost frames while another one was in front.** Windows gives the window in front more of the PC.
  Couchlink already took the focus away from the games at the start; now it does so again whenever a game copy is
  clicked into, so every copy runs alike. Not when someone plays on the desktop's own keyboard and mouse.
- **Couchlink's cursor showed on top of other apps** after switching away from the game. It now stays with its game
  window.
- **Checking whether a player's own Steam runs took up to a minute** on some PCs, which also slowed starting games
  with it. It is instant now.

## 0.1.12

### Fixed

- **Games with online-fix play on each player's own Steam account.** A game whose folder has online-fix
  (`OnlineFix64.dll` or `OnlineFix.ini`) talks to the Steam running on the PC, so before every copy ended up on
  player 1's account. Couchlink now treats such a game like a Steam game: every player who has their own Steam
  account set up (Players, "Own Steam account") plays on it, under the app id online-fix names.

## 0.1.11

### Fixed

- **Changing keyboards and mice while games run.** Moving a keyboard or mouse to another player (or swapping
  players) in the hub now reaches the running copies straight away, in every game. Before, the copies kept the
  devices they started with. A player whose copy started without any keyboard or mouse of their own gets the new one
  from the next start; the hub says so. Controllers still keep the ones they started with. Windows only for now.
- **Linux: Proton games find their settings.** For a Windows game that runs through Proton, a recipe's Documents
  and AppData folders are now the ones in the game's Steam prefix, where the game keeps its settings, instead of the
  home folder. This fixes the Fallout: New Vegas co-op recipe saying its setup is not done on Linux.
- **Linux: each player's copy starts with the game's settings.** Every player's own Proton prefix now starts with a
  copy of the Documents, AppData and Saved Games folders from the game's Steam prefix (once, folders up to 1 GB),
  so games that need files there no longer start without them.
- **Linux: signing in to Steam for player 2 and up.** Each extra player's Steam now gets its own user name and its
  own config, data, state and cache folders, which should stop it looping between "setting up runtime" and
  "updating" and then closing.

## 0.1.10

### New

- **Virtual screens.** In the screen editor, "Show games as" now offers Virtual screens (most compatible) next to
  Windows (fastest). Each player gets a virtual monitor sized exactly to their part of the screen, so games that only
  run full screen play properly in split screen, at the right size. Couchlink shows each virtual monitor live in its
  player's part. It adds about a frame of delay. Windows only.
  - The first time, the screen editor offers to install the free Virtual Display Driver (MIT). It is one Windows
    prompt; the download is checked before it is installed.
  - The virtual monitors exist only while a session runs. Afterwards, and after a crash, the driver's settings are put
    back exactly as they were, and the virtual monitors never show up as screens to put players on.
- **Host control.** Keyboards and mice no player has now work in whichever game the pointer is over, for example to
  change a game's settings. Turn it off in Settings if you prefer. Takes effect from the next start.
- **Take every keyboard and mouse.** A new shortcut (Ctrl+Shift+K by default, changeable or off in Settings) hands
  every keyboard and mouse to the game under the pointer. Press it again to give them back to their players.
- **Start without the recipe.** Every game with a recipe now also offers a plain split screen: the game's own program,
  one copy per player in borderless windows, without the recipe's mods or setup. Use it with another co-op mod you
  installed yourself (for example a different New Vegas co-op mod), or to play split screen without one. It works
  before the recipe's setup is done too.
- **Nitrox finds more installs.** The Subnautica (Nitrox) recipe looks in more folders, and when it cannot find
  Nitrox it says where to unzip it and to point it at the same Subnautica folder.
- **Make your own recipe.** A new tab under "Find more" has a prompt to copy into an AI coding agent. It has the agent
  look at the game on your PC, write a recipe for it and check it, in the folder Couchlink reads recipes from.

### Good to know

- Third-party tools Couchlink downloads are credited in `hook/THIRD_PARTY.md`: the Virtual Display Driver and nefcon
  (used once to install it) join the existing credits.

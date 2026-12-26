# Security

If you find a security problem in Lintel, please report it privately rather than in a public
issue: on GitHub, open the **Security** tab and choose **Report a vulnerability**. You'll get a
reply as soon as possible, and credit in the fix's release notes if you'd like it.

Useful things to include: what an attacker could do, the steps to reproduce it, and the Lintel
and Windows versions you tried.

## What Lintel does and doesn't do

- It never connects to the internet, and nothing it reads leaves the PC. There's no update
  check, account or telemetry, and the content security policy keeps the pages from loading
  anything that isn't part of the app.
- What it reads stays on your PC: the running apps, their windows and icons, what's playing and
  its cover, volumes, CPU, memory and network counters, the battery, the name of the network
  you're on, whether Wi-Fi and Bluetooth are on and your paired Bluetooth devices' names, your
  screens' brightness, your wallpaper (for the glass look), and your clock and calendar format
  from Windows' settings.
- The pages can't run programs of their choosing. They can ask Windows to open Task Manager,
  File Explorer, Oriel (only the exe Oriel's own installer registered), the Wi-Fi list and
  `ms-settings:` pages, and nothing else (`run_action` in `src-tauri/src/main.rs`). For
  Notifications, Quick Settings, Cast and Project, which Windows has no API to open, it presses
  their shortcut (<kbd>Win</kbd> with N, A, K or P) with `SendInput`.
- A middle click on an open app opens a new window of it (`launch_app`), as the taskbar does:
  Lintel runs the program that app was started from, or the Store app by its id, found from the
  app's own window at that moment. The page only names which of the running apps.
- It can bring a running app's window to the front, minimize it, or ask it to close, as the
  menus' items do (`window_action`). **Quit** asks each of that app's windows to close,
  the way clicking their × would; the app can still ask to save your work. Lintel never ends a
  process, and checks a window still belongs to the process you saw before it acts, since
  Windows reuses window handles.
- **The notification area's icons come from Apron**, over a named pipe on this PC
  (`\\.\pipe\Mullion.Apron.tray.<session>`, `core/src/tray.rs`), never over the network: the pipe
  refuses remote clients, and only your own user account may open it. Lintel only listens to it
  when the process at the other end is `apron.exe`. What it receives, and keeps in memory only:
  each icon's picture, its tooltip, its program's file name and process id, and whether Windows
  keeps it hidden. What it sends back: whether the bar shows the icons, and which icon you
  clicked or pointed at, how, and where on the screen. Apron passes the click to that icon's
  program as the taskbar would; Lintel lets that program bring its window to the front for the
  click (`AllowSetForegroundWindow`). Without Apron, there's no pipe and nothing to show.
- It can play, pause or skip the current track, like a keyboard's media keys, and change the
  volume of your output and of the apps playing through it.
- It can turn Wi-Fi and Bluetooth on and off, through the radio API Windows' own quick settings
  use (`src-tauri/src/radios.rs`), and set your screens' brightness: a laptop's own through the
  power plan's display brightness, as Windows' slider does, and a monitor's over DDC/CI
  (`src-tauri/src/brightness.rs`).
- With **Hide the Windows taskbar** on, it sets the taskbar to auto-hide, the same setting
  Windows offers, and notes how it was in `%APPDATA%\Lintel\taskbar-state` so it can put it
  back when you turn the setting off or quit (`taskbar.rs` in Mullion's `core/`).
  `lintel-guard.exe`, which Lintel starts beside it, waits for Lintel to end and, if that note is
  still there, runs `lintel.exe --restore-taskbar` to put the taskbar back; Lintel's and Mullion's
  uninstallers run the same. It changes nothing else about the taskbar or Explorer.
- It can lock the PC, put it to sleep, sign out, restart or shut down (`power.rs` in Mullion's `core/`).
  Sign out, restart and shut down ask first, and none of them force apps to close.
- It runs as you, without admin rights, and installs per user. Its settings are in
  `%APPDATA%\Lintel\settings.json`, beside the taskbar note above while there is one.
- Like any app run from a folder you can write to, the portable exe loads some Windows DLLs
  by name, so a malicious DLL dropped next to it could be loaded. Keep the portable copy in a
  folder of its own, not in Downloads.
- Releases are built by GitHub Actions from the tagged commit. Each release lists the SHA-256 of
  its files in `SHA256SUMS.txt`. They aren't code-signed: see the README's FAQ for why.

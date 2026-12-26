# Contributing to Lintel

Thanks for taking a look. Bug reports, ideas and pull requests are all welcome. A menu bar is
on screen all day, so Lintel has to stay light: changes that make it heavier (a bundler, a
framework, a background service, polling something many times a second) need a very good
reason.

## Building from source

You need:

- [Rust](https://rustup.rs)
- [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with
  the **Desktop development with C++** workload
- The WebView2 runtime, which is built into Windows 11 and comes with Edge on Windows 10

Lintel lives in [Mullion](../../README.md)'s repo, with the other apps and the code they share
(`core/`). Clone it, then:

```powershell
cd apps\lintel\src-tauri
cargo run
```

The first build takes a few minutes. The app ends up in `target\debug\lintel.exe` at the top of
the repo, and **Start Lintel when I sign in** works with that copy too. `cargo build` also makes
`lintel-guard.exe` beside it, which puts the taskbar back if a Lintel that hid it stops without
doing it.

Lintel stops its own window from closing (only **Quit Lintel** ends it), so to replace the exe
while it's running, end it first with `taskkill /IM lintel.exe /F`. Windows takes the bar's
space back when the process ends.

> [!NOTE]
> With Smart App Control on, `cargo build --release` may fail with *os error 4551*: Windows won't
> run one of the helper programs Cargo compiles during the build. The `cargo run` debug build above
> works. You can turn Smart App Control off while you build and back on afterwards, but only on
> Windows 11 24H2 or later, fully updated; on earlier versions it can't be turned back on without
> resetting or reinstalling Windows. Release builds are made by GitHub Actions instead (see [Making
> a release](#making-a-release)).

## How it works

```
src-tauri/            the app: Rust, on Tauri 2 and the system WebView2
  src/main.rs         the bar and menu windows, settings, and the commands the pages can call
  src/appbar.rs       registers each bar as a Windows app bar (SHAppBarMessage) on its screen
  src/apps.rs         the app in front and the running apps (WinEvent hooks on their own thread)
  src/stats.rs        CPU, memory, network, battery and the network's name, once a second
  src/radios.rs       Wi-Fi and Bluetooth on and off, and the paired Bluetooth devices
  src/brightness.rs   screen brightness: the power plan for a laptop's own, DDC/CI for monitors
  src/wallpaper.rs    the wallpaper behind each bar, for the glass look
  src/taskbar.rs      auto-hiding Windows' taskbar while Lintel runs, and putting it back
  src/guard.rs        lintel-guard.exe: waits for Lintel to end, and puts the taskbar back if it must
  src/settings.rs     the settings file
  src/ffi.rs          the Win32 functions only Lintel uses (the rest are the core's)
  windows/            extra steps for the installer
ui/                   the bar and its menus: plain HTML, CSS and JavaScript, no build step
  themes.css          the palettes: a copy of ui-common/themes.css, shared with Oriel and Fanlight
  common.js           helpers and icons for both pages
  index.html, bar.*   the bar
  menu.html, menu.*   the menu window, one view per bar item
tools/preview/        runs the bar and its menus in a browser on made-up data
assets/               the logo and banners
```

What the apps share is in Mullion's `core/` (the `mullion-core` crate): the Win32 bindings more
than one uses, the settings files, the running apps' icons, the Alt+Tab window list, the power
commands (lock, sleep, sign out, restart, shut down) and the window's look, plus, behind features
Lintel turns on, Windows' performance counters (`pdh`), what's playing (`media`) and Core Audio
volume (`audio`). `ui-common/themes.css` is where the palettes are edited, and the repo's `tools/`
has the scripts every app's preview uses (`icons.py`, `preview/demo.py`, `preview/Shots.psm1`).
[Mullion's CONTRIBUTING](../../CONTRIBUTING.md) has more.

There are two kinds of window. Each **bar** is an app bar, one per screen it's on: it never
takes focus, so clicking it doesn't pull the keyboard away from the window you're in. The
**menu** is one see-through popup window, a "stage" lying along the bar it opened from (`stage`
in `main.rs`). The page draws the panel inside it, places it against the bar under its item and
says so (`menu_ready`); only then does the backend show the window. Because the stage stays put
while menus change, the panel can grow out of the bar, slide and reshape between items and fold
back in with CSS alone (`menu.css`), while the bar's tab under the open item follows it. The
stage hides a moment after a menu closes, once that has played, and whenever it loses focus. A
click on the item whose menu just closed that way is treated as "close", not "open again"
(`BLUR_CLICK` in `main.rs`).

With glass on, the bar and the menu each paint the blurred wallpaper behind themselves
(`backdrop` in `common.js`) under the palette's tint, since Windows only blurs behind windows
that have the focus.

The backend pushes a sample to both pages every second over Tauri's IPC, with no local web
server and no open port. While an app is full screen the bar hides and nothing is sampled.

The pages can only ask Windows to open a fixed list of things (Task Manager, File Explorer,
Oriel if it's installed, `ms-settings:` pages and the Wi-Fi list; `run_action` in `main.rs`),
press the shortcuts for the panels Windows has no API for, open a new window of a running app
(`launch_app`), act on running apps' windows (`window_action`, `quit_app`), control media,
volume, brightness and the radios, and run the power actions in the core's `power.rs`.
[SECURITY.md](SECURITY.md) has the full list.

Anything Windows-specific that a test can check without a screen has one (`cargo test`): app bar
geometry, which screens get a bar, where the menu's stage lies on each edge, settings validation,
the Wi-Fi API's struct layout, and in the core, app icons and the window list
(`cargo test --workspace` runs them all).

## Working on the bar

You don't need the Rust side to work on the bar or its menus. This serves the real `ui/` pages
with a stand-in backend (`tools/preview/mock.js` and `host.js`); edit anything in `ui/` and
reload:

```powershell
python -I tools\preview\serve.py
```

Then open <http://127.0.0.1:5299/tools/preview/>. Options go after the address, for example
`?edge=left&palette=nord&theme=light`, `?open=clock` (a menu open from the start), `?glass=on`,
`?screens=2`, `?apps=off`, `?media=off`, `?battery=off`, `?wifi=off`, `?offline=1`, `?desktop=1`
or `?hot=1`. The top of `host.js` lists them all. The running apps, windows, devices and track
are made up, so the pictures never show your own PC.

`tools\preview\shots.ps1` renders the README's images and the repo's social preview again with
headless Edge, Chrome or another Chromium browser, on a fixed clock. With `-Demo` it records the
animation at the top of the README (`docs/images/demo.webp`) from `?demo=1` (`demo.py`), which
needs [ffmpeg](https://ffmpeg.org) (`winget install Gyan.FFmpeg`). With `-Icons` it renders
`assets\lintel.svg` and makes the app icons from it (needs Python with
[Pillow](https://pypi.org/project/pillow/)).
`python -I tools\banner.py apps\lintel`, from the top of the repo, draws the banners from the logo.

```powershell
powershell -ExecutionPolicy RemoteSigned -File tools\preview\shots.ps1
```

## Making a release

Lintel is released with the rest of Mullion, at the suite's version, by GitHub Actions:
[Mullion's CONTRIBUTING](../../CONTRIBUTING.md#making-a-release) has the steps. Each release has
`Lintel-<version>-setup.exe` and `Lintel-<version>-portable.zip` of its own, beside Mullion's
installer; both carry `lintel-guard.exe` with `lintel.exe`.

The installer is Tauri's NSIS installer. It installs per user, needs no admin rights, quits Lintel
before installing or uninstalling, runs `lintel.exe --restore-taskbar` before uninstalling and,
when "Delete the application data" is ticked, also removes the settings and the sign-in entry
(`src-tauri/windows/installer-hooks.nsh`).

Releases aren't code-signed yet, so SmartScreen may warn about them and Smart App Control may
block them. Signing would slot into the workflow's Build step once there's a certificate.

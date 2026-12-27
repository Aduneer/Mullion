# Contributing to Shutter

Thanks for taking a look. Bug reports, ideas and pull requests are all welcome, and most of all nags
it doesn't know yet. Shutter watches all day, so it has to stay light: changes that make it heavier (a
bundler, a framework, a background service, polling the registry) need a very good reason. It never
gets to send a notification.

## Building from source

You need:

- [Rust](https://rustup.rs)
- [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with
  the **Desktop development with C++** workload
- The WebView2 runtime, which is built into Windows 11 and comes with Edge on Windows 10

Shutter lives in [Mullion](../../README.md)'s repo, with the other apps and the code they share
(`core/`). Clone it, then:

```powershell
cd apps\shutter\src-tauri
cargo run
```

The first build takes a few minutes. The app ends up in `target\debug\shutter.exe` at the top of the
repo, and **Start at sign-in** works with that copy too. It changes your own Windows settings once you
close something: **Put everything back** before you delete `%APPDATA%\Shutter`, which has what they
were.

Shutter keeps running with its window closed (only **Quit Shutter** ends it), so to replace the exe
while it's running, run `shutter.exe --quit` first.

> [!NOTE]
> With Smart App Control on, a build may fail with *os error 4551*: Windows won't run one of the
> programs Cargo just compiled. `cargo clean -p shutter` and building again usually gets past it. You
> can turn Smart App Control off while you build and back on afterwards, but only on Windows 11 24H2
> or later, fully updated; on earlier versions it can't be turned back on without resetting or
> reinstalling Windows. Release builds are made by GitHub Actions instead (see [Making a
> release](#making-a-release)).

## How it works

```
src-tauri/            the app: Rust, on Tauri 2 and the system WebView2
  src/main.rs         the tray icon, the window, and the commands the page can call
  src/nags.rs         the nags, and the registry values behind each one
  src/keeper.rs       closing them, remembering what was there, keeping watch, and the diary
  src/reg.rs          reading, writing and watching the registry
  src/who.rs          whether it was the person who turned one back on
  src/settings.rs     the theme and palette
  windows/            extra steps for the installer
ui/                   the page: plain HTML, CSS and JavaScript, no build step
  themes.css          the palettes: a copy of ui-common/themes.css, shared with the other apps
  index.html, shutter.*  the house
tools/preview/        runs the page in a browser, on made-up nags
assets/               the logo and banners
```

### Closing one

1. `Keeper::close` notes each of the nag's values as it is, or that it (or its key) isn't there, and
   saves that to `nags.json` before it changes anything. It's noted only once, so it stays what was
   there before Shutter, however often the nag is opened and closed.
2. Then it writes 0 to each. That's what Windows' own switch does.
3. `Keeper::restore` writes the noted values back, and removes the ones that weren't there. One that
   Windows refuses stays noted, to try again.

### Keeping watch

`keep_watch` runs on a thread of its own and asks Windows to signal an event when a key changes
(`RegNotifyChangeKeyValue`), then waits on them all, so it costs nothing in between. A key that
doesn't exist is watched through its nearest parent, for when it appears. When one changes, `check`
looks at the nags Shutter keeps closed. For one that's open again:

- Settings, Folder Options or the Registry Editor is in front: the person did it. Shutter lets go of
  that nag and says so. Windows doesn't say who changed a value, so this is the best there is; its
  weak spot is Windows changing one while you're in Settings.
- Otherwise it's closed again, up to three times in an hour. After that Shutter lets go of it: two
  programs undoing each other all day would be worse than the nag.

What was turned back on while Shutter wasn't running is closed when it next starts.

### Adding a nag

Find what Windows' own switch writes: note the values under
`HKCU\Software\Microsoft\Windows\CurrentVersion`, flip the switch, and see what changed. Then add it to
`NAGS` in `nags.rs`, with `sure: true` only if you saw that, its words to `NAGS` in `ui/shutter.js` and
to `tools/preview/mock.js`, and its values to [SECURITY.md](SECURITY.md) and the README's table. Only values
of the user's own, where 0 is off. No updates, no security warnings, and no other app's notifications.

## Working on the page

You don't need the Rust side to work on the page, and it won't touch your settings. This serves the
real `ui/` page with a stand-in backend (`tools/preview/mock.js`); edit anything in `ui/` and reload:

```powershell
python -I tools\preview\serve.py
```

Then open <http://127.0.0.1:5291/ui/index.html>, with `?mode=dark`, `?palette=nord`, `?state=mixed` (or
`quiet`), `?panel=diary` (or `paint`), `?mullion=1` or `?look=1`; the top of `mock.js` lists them all.

`tools\preview\shots.ps1` renders the README's images and the social preview again with headless Edge,
Chrome or another Chromium browser. With `-Icons` it renders `assets\shutter.svg` and makes the app icons
from it (needs Python with [Pillow](https://pypi.org/project/pillow/)). `python -I tools\banner.py
apps\shutter`, from the top of the repo, draws the banners from the logo.

```powershell
powershell -ExecutionPolicy RemoteSigned -File tools\preview\shots.ps1
```

## Making a release

Shutter is released with the rest of Mullion, at the suite's version, by GitHub Actions:
[Mullion's CONTRIBUTING](../../CONTRIBUTING.md#making-a-release) has the steps. Each release has
`Shutter-<version>-setup.exe` and `Shutter-<version>-portable.zip` of its own, beside Mullion's
installer.

The installer is Tauri's NSIS installer. It installs per user, needs no admin rights and, when
"Delete the application data" is ticked on uninstall, also puts every nag back as it was and removes
the settings and the sign-in entry (`src-tauri/windows/installer-hooks.nsh`).

Releases aren't code-signed yet, so SmartScreen may warn about them and Smart App Control may
block them. Signing would slot into the workflow's Build step once there's a certificate.

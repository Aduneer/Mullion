# Contributing to Oriel

Thanks for taking a look. Bug reports, ideas and pull requests are all welcome. Oriel's main
promise is that it stays light, so changes that make it heavier (a bundler, a framework, a
background service, polling something every frame) need a very good reason.

## Building from source

You need:

- [Rust](https://rustup.rs)
- [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with
  the **Desktop development with C++** workload
- The WebView2 runtime, which is built into Windows 11 and comes with Edge on Windows 10

Oriel lives in [Mullion](../../README.md)'s repo, with the other apps and the code they share
(`core/`). Clone it, then:

```powershell
cd apps\oriel\src-tauri
cargo run
```

The first build takes a few minutes. The app ends up in `target\debug\oriel.exe` at the top of
the repo, and **Start at sign-in** in Settings works with that copy too.

> [!NOTE]
> With Smart App Control on, `cargo build --release` fails with *os error 4551*: Windows won't run
> one of the helper programs Cargo compiles during the build. The `cargo run` debug build above
> works. You can turn Smart App Control off while you build and back on afterwards, but only on
> Windows 11 24H2 or later, fully updated; on earlier versions it can't be turned back on without
> resetting or reinstalling Windows. Release builds are made by GitHub Actions instead (see [Making
> a release](#making-a-release)).

## How it works

```
src-tauri/            the app: Rust, on Tauri 2 and the system WebView2
  src/main.rs         window placement, tray, settings and actions the page can call
  src/collect.rs      builds one snapshot per tick from the modules below
  src/gpu.rs          GPU names via DXGI, NVIDIA extras via NVML on its own thread
  src/procs.rs        every process's CPU time, memory and parent in one NtQuerySystemInformation call
  src/lhm.rs          optional LibreHardwareMonitor reader on its own thread
  src/feed.rs         when a widget that goes online fetches, and what it keeps when a fetch fails
  src/weather.rs      the weather widget (Open-Meteo forecast) and Settings' place search
  src/calendar.rs     the calendar widget: fetches the .ics links, works out what's coming up
  src/ics.rs          .ics files: events and their recurrence (RRULE, EXDATE, overrides)
  src/tz.rs           time zones and dates, from Windows' own zone rules
  src/plugins.rs      serves widgets from the plugin folder over the oriel-plugins:// scheme
  src/openwin.rs      the open windows Alt+Tab would list, and focusing or closing one
  src/settings.rs     the settings file
  src/note.rs         the sticky note's file, beside the settings
  src/ffi.rs          the Win32 and NT functions only Oriel uses (the rest are the core's)
  windows/            extra steps for the installer
ui/                   the dashboard: plain HTML, CSS and canvas, no build step, no dependencies
  themes.css          the themes: a copy of ui-common/themes.css, shared with Lintel and Fanlight
  core.js             widget registry, charts, formatting
  widgets/*.js        one file per widget
  plugins.js          loads widgets from the plugin folder and keeps a broken one contained
  editor.js           Edit layout: moving and resizing tiles on the dashboard
  settings.js         the settings panel
  settings-online.js  its weather and calendar sections
  app.js              layout and the update loop
docs/examples/        an example plugin to copy
tools/preview/        runs the dashboard in a browser on made-up data
assets/               the logo and banners
```

What the apps share is in Mullion's `core/` (the `mullion-core` crate). Oriel uses most of it:
the performance counters (`pdh.rs`: CPU, GPU engines, disk, network, thermal zone), what's playing
(`media.rs`) and the volume mixer (`audio.rs`), each on its own thread, as well as the Win32
bindings more than one app uses, the settings files, the Alt+Tab window list and the window's
look. `ui-common/themes.css` is where the themes are edited, and the repo's `tools/` has the
scripts every app's preview uses. [Mullion's CONTRIBUTING](../../CONTRIBUTING.md) has more.

The backend pushes a sample to the page every tick over Tauri's IPC, with no local web server
and no open port. While the window is hidden it keeps the graphs' history but sends and draws
nothing. Nearly all of Oriel's memory is the WebView2 page; the Rust backend that reads the
sensors is about 11 MB.

The page can only ask Windows to open a fixed list of things (Task Manager, Resource Monitor
and `ms-settings:` pages), end processes the user picks, play, pause or skip the current track,
set volumes, and bring a window to the front or ask it to close. See `run_action`, `end_processes`,
`media_control`, `set_volume`, `focus_window` and `close_window` in `main.rs`.
It can also read the weather and calendar the backend fetched (`weather`, `calendar`), search for a
place (`search_places`; it never gets to choose an address to fetch), and read and save the sticky
note (`load_note`, `save_note`).

Weather and calendar are the only widgets that go online, and they do it the same careful way,
which anything new that does should too: opt in (nothing is fetched until the user gives it a
place or a link, and then only while the widget is on a page and the dashboard is on screen; the
default pages must stay offline, see `the_default_pages_dont_go_online`), https only, through
`net::get` (in the core, `core/src/net.rs`: Windows' HTTP client,
so no extra dependency, and with a size limit and a deadline), with the last good result kept in
memory and shown as out of date when a fetch fails (`feed::Watch`). Anything the user pastes in
that works as a secret, like a calendar link, is kept out of logs, errors and the data a tile is
sent, and what a widget sends must be listed in the README's "Weather and calendar"
section and in `SECURITY.md`.

With **Load widgets from the plugins folder** on, the page also loads `.js` and `.css` files
from `%APPDATA%\Oriel\widgets` through a custom URI scheme (`http://oriel-plugins.localhost/`
on Windows), which the CSP allows for scripts and styles and nothing else. `plugins.rs` serves
only plain files directly inside that folder, up to 512 KB each, and nothing at all while the
setting is off.

## Writing a widget

A widget is a script in `ui/widgets/` that calls `Oriel.register(id, {name, create(ctx)})` and
returns a root element plus an `update(sample)` function. `ui/widgets/network.js` is a short
one to start from. Add a `<script>` tag for it in `ui/index.html`, then add it to the
dashboard in Settings → Layout.

A widget's `size: {w, h}` is its default width within a row and its row's default height. They're
only weights: a page saved from Edit layout carries its own (`cols` and `rows` in
`settings.json`, one number per widget and per row, kept in range and dropped when they don't
match the layout, see `Page::clamp_sizes` in `settings.rs`). Pages without them, like those saved
by older versions, use the widgets' sizes. Anything that rebuilds tiles has to leave room for
the editor's overlay: `app.js` calls `Oriel.editor.refresh()` after it builds the page.

`ui/widgets/gauges.js` is the one to copy for a canvas widget that isn't a graph: it redraws
only when its number, size or colors change.

Use the theme's CSS variables (`var(--ink)`, `var(--cpu)` and so on, see `ui/themes.css`)
rather than fixed colors, so the widget works in every theme, dark and light.

### Writing a plugin

A plugin is a widget that lives in `%APPDATA%\Oriel\widgets` instead of in Oriel's source, so
nobody has to rebuild anything; the [README](README.md#plugins) says how to turn them on.
[`docs/examples/world-clock.js`](docs/examples/world-clock.js) and its `.css` are a complete
small one to copy. A plugin has the same rights as the built-in widgets, so
[SECURITY.md](SECURITY.md) is worth a read before you share one.

**The API** is the one the built-in widgets use, and `ui/core.js` documents it at the top:

```js
Oriel.register("my-widget", {      // id: lowercase letters, digits and dashes, up to 32
  name: "My widget",               // shown in Settings → Layout
  description: "What it shows",
  color: "s1",                     // a theme color for its dot there
  size: { w: 1, h: 1 },            // width within its row, and how tall the row should be
  create(ctx) {                    // once per tile; ctx: {info, inst, chart, go}
    const root = Oriel.el(`<article class="tile"><header><h2>My widget</h2></header>…</article>`);
    return {
      root,                        // the tile's element
      update(sample) { … },        // about once a second while the page is on screen
    };
  },
});
```

Helpers on `Oriel`: `el(html)` and `refs(root)` to build a tile and find its `data-k` parts,
`setText` and `setHTML` (they skip the DOM when nothing changed), `esc` for anything not yours
that goes into HTML, `fmt` (bytes, rates, durations), `ctx.chart(element, {series, max})` for a
graph, and `ctx.go(action, title)` for an "open in Windows" button.

**The sample** passed to `update` has these fields (see `src-tauri/src/collect.rs`):

| Field | |
|---|---|
| `t`, `uptime` | time of the sample and seconds since boot |
| `cpu` | `total` (%), `cores[]`, `mhz`, `temp`, `power`, `fans[]` (some can be null) |
| `mem` | `used`, `total`, `pct`, `commit_used`, `commit_limit` |
| `gpus[]` | per graphics card: `id`, `util`, `vram_used`, `temp`, `power`, … (names are in `ctx.info.gpus`) |
| `net`, `disk` | `net.down`/`up` and `disk.read`/`write`/`active`, bytes per second |
| `battery` | null on a desktop |
| `procs[]`, `drives[]` | processes (`pid`, `ppid`, `name`, `cpu`, `mem`) and drives |
| `media`, `audio` | what's playing and the volume mixer, when those widgets are on a page |

`Oriel.state.info` has the host, OS and hardware, `Oriel.state.settings` the settings.

**Looks.** Use the theme variables (`var(--ink)`, `var(--muted)`, `var(--surface)`,
`var(--s1)`, `var(--warn)`, `var(--crit)`, …) so the widget follows the theme, and the
classes the built-ins use: `tile` (with `<header><h2>`), `big` and `mid` for numbers,
`label`, `facts`, `chip warn|crit`, `chart`. Start every selector in your `.css` with your
own tile's class, so it can't change anything else.

**Mistakes are contained.** An error when the file loads, in `create` or in `update` turns that
tile into an error tile with the file name and message, and everything else keeps running.
Settings → Plugins lists the problems. If a plugin uses an id that's already taken, by a
built-in widget or an earlier file (files load in alphabetical order), the first one wins and
the clash is reported.

**Trying it without Oriel.** The preview (below) can load a plugin: serve your folder with
anything that adds `Access-Control-Allow-Origin: *`, then add
`?plugin=http://127.0.0.1:5300/my-widget.js&plugin_css=http://127.0.0.1:5300/my-widget.css&layout=cpu,my-widget`
to the page's address. `?plugins=on` loads a set of deliberately broken made-up plugins.

## Working on the dashboard

You don't need the Rust side to work on the dashboard. This opens it in your browser on
made-up data from `tools/preview/demo.js`; edit anything in `ui/` and reload:

```powershell
powershell -ExecutionPolicy RemoteSigned -File tools\preview\preview.ps1
```

Options go after the page's address, for example `?palette=nord&theme=light`, `?procs=tree`,
`?pages=Resources:cpu,gpu|processes;Media:media`, `?edit=1` (start in Edit layout) or
`?weather=error` (the weather is made up there too, and nothing goes online). The top of
`demo.js` lists them all.

Add `-Screenshots` to render the images in the README again (it uses Edge or Chrome,
headless). The demo data is seeded, so the pictures only change when the dashboard does.
`-Demo` renders the animation at the top of the README (`docs/images/demo.webp`) and an MP4 of
it for posts; it needs [ffmpeg](https://ffmpeg.org) on the PATH (`winget install Gyan.FFmpeg`).

## Making a release

Oriel is released with the rest of Mullion, at the suite's version, by GitHub Actions:
[Mullion's CONTRIBUTING](../../CONTRIBUTING.md#making-a-release) has the steps. Each release has
`Oriel-<version>-setup.exe` and `Oriel-<version>-portable.zip` of its own, beside Mullion's
installer.

The installer is Tauri's NSIS installer. It installs per user, needs no admin rights and, when
"Delete the application data" is ticked on uninstall, also removes the settings and the sign-in
entry (`src-tauri/windows/installer-hooks.nsh`). Its sidebar and header images are BMPs in
`src-tauri/windows/`; `preview.ps1 -Installer` renders them again (same Edge or Chrome as
`-Screenshots`). `python -I tools\banner.py apps\oriel`, from the top of the repo, draws the
README banners from the logo.

Releases aren't code-signed yet, so SmartScreen may warn about them and Smart App Control may
block them. Signing would slot into the workflow's Build step once there's a certificate.

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="apps/mullion/assets/banner-dark.svg">
  <img src="apps/mullion/assets/banner-light.svg" width="420" alt="Mullion">
</picture>

### A menu bar, a dock, search and more for Windows. Take only the parts you want.

Free and open source. No account, no telemetry.

<a href="../../releases/latest"><img src="apps/mullion/assets/download.svg" width="280" alt="Download for Windows"></a>

Windows 10 and 11 · pick **Mullion-*version*-setup.exe** and tick the apps you want

**[Try it in your browser first](https://aduneer.github.io/mullion/)**: a pretend PC, nothing to install

<img src="apps/mullion/docs/images/desktop.webp" alt="A Windows desktop with Mullion: Lintel's menu bar along the top with its Control Centre open, a few open windows, and Apron's dock along the bottom in the taskbar's place">

[![Latest release](https://img.shields.io/github/v/release/Aduneer/Mullion?color=%231c1b19)](../../releases/latest)
[![MIT license](https://img.shields.io/badge/license-MIT-1c1b19)](LICENSE)
![Built with Rust and Tauri 2](https://img.shields.io/badge/Rust-Tauri%202-9085e9?logo=rust)

</div>

> [!NOTE]
> **Windows may warn you when you run it.** Mullion isn't code-signed: that costs money every
> month, and Mullion earns nothing. If you see *Windows protected your PC*, click **More info**,
> then **Run anyway**. If Smart App Control blocks it, there's no such button: see
> [Install](#install). Every release is built from this source by GitHub Actions, in public.

| | | |
|---|---|---|
| <img src="apps/lintel/assets/lintel.svg" width="28" alt=""> | **[Lintel](#-lintel)** | A menu bar along the top |
| <img src="apps/apron/assets/apron.svg" width="28" alt=""> | **[Apron](#-apron)** | A dock in the taskbar's place |
| <img src="apps/fanlight/assets/fanlight.svg" width="28" alt=""> | **[Fanlight](#-fanlight)** | Search and launch on <kbd>Alt</kbd> + <kbd>Space</kbd> |
| <img src="apps/bay/assets/bay.svg" width="28" alt=""> | **[Bay](#-bay)** | Every open window at once |
| <img src="apps/sash/assets/sash.svg" width="28" alt=""> | **[Sash](#-sash)** | Windows snapped into place from the keyboard |
| <img src="apps/mitre/assets/mitre.svg" width="28" alt=""> | **[Mitre](#-mitre)** | Hot corners |
| <img src="apps/oriel/assets/oriel.svg" width="28" alt=""> | **[Oriel](#-oriel)** | A dashboard for your second screen |
| <img src="apps/shutter/assets/shutter.svg" width="28" alt=""> | **[Shutter](#-shutter)** | Windows' nags, closed and kept closed |

- **Separate apps.** Install one or all of them, quit any of them, and the rest carry on.
- **One look.** Six palettes, each in dark and light, solid or glass, for all of them at once or
  each on its own.
- **Private.** Nothing goes online but Oriel's weather and calendar, only once you add them, and
  Mullion's check for updates, once a day, which you can turn off.
- **Small.** Built with Rust and the WebView2 that Windows already has, so each app's installer is
  under 2 MB.

The names are all parts of a window. A mullion is the bar between two panes.

## The apps

### <img src="apps/lintel/assets/lintel.svg" width="32" align="top" alt=""> Lintel

**A menu bar along the top of the screen.** The app you're in, your open apps, what's playing, a
Control Centre and the clock, in one slim bar, the way macOS and Linux desktops have it. Click an
item and its menu grows out of the bar. With Apron, the notification area's icons sit on its
right too. [More about Lintel](apps/lintel/README.md)

<picture>
  <source media="(prefers-color-scheme: light)" srcset="apps/lintel/docs/images/bar-light.png">
  <img alt="Lintel along the top of a desktop: the app in front, the open apps, the notification area's icons, the track playing, CPU and memory, volume, Bluetooth, Wi-Fi, battery, the Control Centre and the clock, with Now playing open below the bar" src="apps/lintel/docs/images/bar-dark.png">
</picture>

### <img src="apps/fanlight/assets/fanlight.svg" width="32" align="top" alt=""> Fanlight

**Search and launch on <kbd>Alt</kbd> + <kbd>Space</kbd>.** Apps, files, settings, open windows,
sums, colors, the time in other places, what you copied and the web, in one field that opens over
whatever you're doing. Press <kbd>Space</kbd> to look at a result before you open it. [More about Fanlight](apps/fanlight/README.md)

<picture>
  <source media="(prefers-color-scheme: light)" srcset="apps/fanlight/docs/images/search-light.png">
  <img alt="Fanlight open over a desktop: code typed in the field, Visual Studio Code as the top result, then an open window, something copied from it and a web search" src="apps/fanlight/docs/images/search-dark.png">
</picture>

### <img src="apps/bay/assets/bay.svg" width="32" align="top" alt=""> Bay

**Every open window at once, on <kbd>Win</kbd> + <kbd>Ctrl</kbd> + <kbd>↑</kbd>.** Your windows
step back into a grid, live, over your blurred wallpaper. Pick one and it comes to the front, or
drag it to another screen. [More about Bay](apps/bay/README.md)

<picture>
  <source media="(prefers-color-scheme: light)" srcset="apps/bay/docs/images/overview-light.png">
  <img alt="Bay open over a desktop: windows in a grid over the blurred wallpaper, each with its icon and title below it, one of them selected" src="apps/bay/docs/images/overview-dark.png">
</picture>

### <img src="apps/sash/assets/sash.svg" width="32" align="top" alt=""> Sash

**Windows snapped into place, on <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + arrows.** The window in front
takes half the screen, then two-thirds or a third if you press again, or a quarter, meeting the
next one exactly. Maximize it, centre it, or send it to your other screen, all from the keyboard.
[More about Sash](apps/sash/README.md)

<picture>
  <source media="(prefers-color-scheme: light)" srcset="apps/sash/docs/images/snapped-light.png">
  <img alt="A desktop with three windows snapped by Sash: a code editor on the left half, a browser on the top-right quarter and a terminal below it, and Ctrl + Alt + ← shown as just pressed" src="apps/sash/docs/images/snapped-dark.png">
</picture>

### <img src="apps/mitre/assets/mitre.svg" width="32" align="top" alt=""> Mitre

**Hot corners.** Push the pointer into a corner of a screen and it opens Bay or Fanlight, shows
the desktop or Task View, locks the PC, turns the screens off or opens a program, file or folder
of yours, whichever you gave that corner. A glow grows there while it waits, so passing through
does nothing, and pushing again closes what it opened. [More about Mitre](apps/mitre/README.md)

<picture>
  <source media="(prefers-color-scheme: light)" srcset="apps/mitre/docs/images/settings-light.png">
  <img alt="Mitre Settings: two screens side by side, the main one picked, with a menu at each of its corners: Every window (Bay) top left, a Projects folder of the user's top right, Desktop bottom left, Apps (Fanlight) bottom right" src="apps/mitre/docs/images/settings-dark.png" width="560">
</picture>

### <img src="apps/apron/assets/apron.svg" width="32" align="top" alt=""> Apron

**A dock along the bottom of the screen.** Your pinned apps and the ones you have open, a dot
under each for its windows, Fanlight's apps at one end and the notification area's icons at the
other, in the taskbar's place. Or keep the taskbar, and have Apron float above it when you push
the pointer to the edge. [More about Apron](apps/apron/README.md)

<picture>
  <source media="(prefers-color-scheme: light)" srcset="apps/apron/docs/images/dock-light.png">
  <img alt="Apron along the bottom of a desktop in the taskbar's place: Fanlight's apps button, eight apps with dots under the open ones, and the notification area's icons at the right end" src="apps/apron/docs/images/dock-dark.png">
</picture>

### <img src="apps/oriel/assets/oriel.svg" width="32" align="top" alt=""> Oriel

**A dashboard for your second screen.** CPU, GPU, memory, network, disks and processes, plus
what's playing, the weather, your calendar, a focus timer and a sticky note, on one calm,
full-screen page you can read from across the desk. Arrange it as you like, over as many pages as you want. [More about Oriel](apps/oriel/README.md)

<picture>
  <source media="(prefers-color-scheme: light)" srcset="apps/oriel/docs/images/widgets-light.png">
  <img alt="Oriel full screen on its Desk page: the weather, the calendar, now playing, gauges for CPU, GPU and memory, the volume mixer and the open windows" src="apps/oriel/docs/images/widgets-dark.png">
</picture>

### <img src="apps/shutter/assets/shutter.svg" width="32" align="top" alt=""> Shutter

**Windows' nags, closed.** *Let's finish setting up your PC*, tips, app suggestions in Start, offers
in Settings and File Explorer: each is a lit window in a house, and **Remind me never** pulls the
shutters down on them all. Shutter then watches in the background, closes any that Windows turns
back on and writes it in its diary, and can put everything back as it was. Updates and security
warnings aren't nags, and are left alone. [More about Shutter](apps/shutter/README.md)

<picture>
  <source media="(prefers-color-scheme: light)" srcset="apps/shutter/docs/images/open-light.png">
  <img alt="Shutter's window: a house with twelve windows, most of them lit with one of Windows' nags in it and the rest with their shutters down, under a Remind me never button" src="apps/shutter/docs/images/open-dark.png" width="720">
</picture>

## Install

Download **Mullion-*version*-setup.exe** from the [latest release](../../releases/latest) and tick
the apps you want. It installs just for you, with no admin prompt. If you already have one of the
apps on its own, Mullion offers to take its place and keeps its settings.

The first time Mullion opens, it welcomes you: pick which apps to run, whether Mullion starts
when you sign in, and whether it checks for updates. Nothing starts until you press Start.

When there's a newer version, Mullion's icon and its settings say so, and **Update** installs it
for you: Mullion closes, updates every app you have and opens again. An app the update brings
arrives off, marked new, until you turn it on. Left an app out? **Get it**, on its row, adds it
the same way. **About**, at the end of Mullion Settings, has the version of Mullion and of each
app.

Want just one app? The same release has each app's own installer and a portable zip.

None of it is code-signed, as signing costs money every month and Mullion is free and earns
nothing. So SmartScreen may warn you and Smart App Control may block it; each app's README says
what to do, and if Windows blocks one of the apps, Mullion Settings says so on its row, with
**What to do**. Each release is built from its source by GitHub Actions, in public, and
`SHA256SUMS.txt` lists every file's SHA-256.

## One icon for all of them

Installed together, the apps share one icon in the notification area, one entry in Installed apps
and one sign-in entry, instead of one of each per app. Click the icon for Mullion Settings: turn
each app on or off, and open each one's own settings.

**Same look for every app** gives them all one theme, palette and glass, set in Mullion Settings
and changed in every running app at once. Each app's own look stays in its settings, and comes
back when you turn it off.

<picture>
  <source media="(prefers-color-scheme: light)" srcset="apps/mullion/docs/images/settings-light.png">
  <img alt="Mullion Settings: each app with a switch to run it or not and a way into its own settings, then Start Mullion when I sign in and Quit Mullion" src="apps/mullion/docs/images/settings-dark.png" width="560">
</picture>

Each app is still its own program underneath: one crashing or quitting leaves the others running,
and Mullion starts one that crashes again (once, so it can't go on crashing over and over).

## Contributing

Bug reports, ideas and pull requests are welcome: [open an issue](../../issues/new/choose) for a
bug, or start a [discussion](../../discussions) for an idea or a question.
[CONTRIBUTING.md](CONTRIBUTING.md) covers how the repo fits together and making a release; each
app's own CONTRIBUTING covers building and working on it.

## License

[MIT](LICENSE)

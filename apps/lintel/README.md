<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg">
  <img src="assets/banner-light.svg" width="640" alt="Lintel">
</picture>

**A menu bar for Windows.**

The app you're in, your open apps, what's playing, a Control Centre and the clock,<br>
in one slim bar along the top of your screen, the way macOS and Linux desktops have it.

[![Latest release](https://img.shields.io/github/v/release/Aduneer/Mullion?color=%23b84d35)](https://github.com/Aduneer/Mullion/releases/latest)
[![MIT license](https://img.shields.io/badge/license-MIT-b84d35)](LICENSE)
![Windows 10 and 11](https://img.shields.io/badge/Windows-10%20%C2%B7%2011-b84d35)
![Built with Rust and Tauri 2](https://img.shields.io/badge/Rust-Tauri%202-9085e9?logo=rust)

[Install](#install) · [What's in it](#whats-in-the-bar) · [Positions and themes](#positions-and-themes) · [FAQ](#faq) · [Contributing](CONTRIBUTING.md)

</div>

<img alt="Lintel running for a few seconds: a click on the track opens Now playing out of the bar, then the menu slides along to CPU and memory, volume, the Control Centre and the calendar, reshaping into each, and folds back into the bar" src="docs/images/demo.webp">

On a Mac or a Linux desktop, the top of the screen tells you which app you're in and gives you
its menu, with the clock, sound, network and battery in the corner. Windows puts all of that in
the taskbar, mixed in with the app buttons, or nowhere. Lintel is that bar for Windows: thin,
always there, and every item opens a small menu that does something.

## Why Lintel

- **It takes its own space.** Lintel registers with Windows as an app bar, like the taskbar
  does, so maximized windows stop below it instead of sliding underneath. Your taskbar stays
  where it is, or tucks itself away if you'd rather.
- **Menus, not settings pages.** Click an item and its menu grows out of the bar right under
  it: skip a track, change an app's volume, turn Bluetooth off, switch to another window, see
  the month. Slide along the bar and the menu follows, reshaping into the next one; click
  anywhere else and it folds back in.
- **Out of the way.** It hides while a game or video is full screen, and it never takes the
  keyboard away from the window you're working in.
- **Private.** No account, no telemetry, and it never goes online. See [SECURITY.md](SECURITY.md).
- **Looks like it belongs.** Six palettes, each in dark and light, and Auto to follow Windows.
  The same ones as [Oriel](../oriel/README.md). Solid, or glass that shows your
  wallpaper through the bar and its menus.

## What's in the bar

<picture>
  <source media="(prefers-color-scheme: light)" srcset="docs/images/bar-light.png">
  <img alt="Lintel along the top of the screen: the logo and Google Chrome as the app in front, the open apps in the middle, then the notification area's icons, the track that's playing, CPU and memory, volume, Bluetooth, Wi-Fi, battery, the Control Centre and the clock, with the Now playing menu growing out of the bar under the track" src="docs/images/bar-dark.png">
</picture>

From left to right:

- **The logo menu**: About This PC, System Settings, Task Manager, Sleep, Restart, Shut Down,
  Sign Out and Lock Screen, plus **Menu Bar Settings** and **Quit Lintel**. Restart, Shut Down
  and Sign Out ask first.
- **The app in front**, by name (*File Explorer*, *Terminal*, *Google Chrome*). Its menu lists
  that app's windows to switch to, and has Minimize, Close Window and Quit.
- **Your open apps**, in the middle, as the taskbar shows them, with a dot for each window. Click
  one to bring it forward (or minimize it if it's already in front, or pick a window if it has
  several), right-click for its menu, middle-click for a new window.
- **The notification area's icons**, with [Apron](../apron/README.md) running: Steam, Discord,
  OneDrive and the rest, as a Mac's menu bar shows its extras. Click, double-click or right-click
  one and its app answers as it does on the taskbar, with its own window or menu. The ones Windows
  keeps out of sight are in a menu under the chevron. Icons drawn in one colour, white or black
  for the taskbar, take the bar's own colour, so they show in any theme.
- **Now playing**: the track from Spotify, your browser or anything else that shows in Windows'
  media controls. The menu has the cover, play/pause, skip and how far in you are. Middle-click
  the item to play or pause.
- **CPU and memory**, with a minute of history for CPU, memory and network in the menu, and a
  shortcut to Task Manager.
- **Volume**: your output's volume and every app's, each with mute. Scroll over the item to
  change the volume without opening anything.
- **Bluetooth**: on or off, with a switch, and your paired devices, connected ones ticked.
- **Network**: Wi-Fi, wired or offline, and whether you're on the internet.
- **Battery**, on laptops: charge, whether it's plugged in and the time left.
- **The Control Centre**: Wi-Fi and Bluetooth to turn on and off, the brightness of each screen,
  the volume, what's playing, and shortcuts to Cast, Project, Night light, Energy saver,
  notifications and Windows' quick settings.
- **The clock**, 12- or 24-hour as Windows has it or as you pick, with the date and seconds if
  you want them. Its menu is a calendar that starts the week on your day.

<img alt="The notification area's icons at the left of the status items, in the light theme, with the chevron's menu open: the three icons Windows keeps out of sight, each with its picture and tooltip" src="docs/images/tray.png">

<img alt="The menu of the app in front: Google Chrome's three windows, the minimized one marked, then Minimize, Close Window and Quit Google Chrome" src="docs/images/app-menu.png">

<img alt="The CPU and memory menu in the Catppuccin palette: a minute of history for CPU, memory, download and upload" src="docs/images/stats.png">

<img alt="The Control Centre: Wi-Fi and Bluetooth tiles, shortcuts to Cast, Project, Night light and Energy saver, brightness and volume sliders, the track that's playing, and Notifications and Quick Settings" src="docs/images/control.png">

Some of the Control Centre's shortcuts open Windows' own panel rather than switching things
themselves: Night light and Energy saver open their page in Settings, and Cast, Project,
Notifications and Quick Settings press the shortcut Windows gives them. Windows has no supported
way for an app to do more.

## Positions and themes

Lintel can sit along the **top**, **bottom**, **left** or **right** of the screen (Menu Bar
Settings → Position), on your main screen, on every screen, or on the one you pick. Down the
side, the app's name runs vertically and the clock stacks hours over minutes. Three sizes:
Compact, Standard and Large.

<img alt="Lintel down the left side of the screen in the Nord palette, with the calendar open beside the clock" src="docs/images/side.png">

The palettes are Default, Catppuccin, Nord, Gruvbox, Rosé Pine and Solarized, each in dark and
light. Each comes solid or as **glass**, which shows your wallpaper, blurred, through the bar
and its menus:

<img alt="Lintel as glass over a purple wallpaper, with the calendar open under the clock and the wallpaper showing through both" src="docs/images/glass.png">

## Install

Lintel runs on Windows 10 and 11.

1. Download **Lintel-*version*-setup.exe** from the [latest release](https://github.com/Aduneer/Mullion/releases/latest),
   or **Mullion-*version*-setup.exe** there to pick from all of Mullion's apps at once.
2. Run it. It installs just for you, with no admin prompt, and adds Lintel to the Start menu.
3. Start Lintel. It takes its place along the top of your main screen; Menu Bar Settings, in the
   logo menu, moves it.

Prefer not to install anything? Download **Lintel-*version*-portable.zip** instead, unzip it
into a folder of its own (not straight into Downloads) and run `lintel.exe`. Keep
`lintel-guard.exe` beside it: it's what puts the taskbar back if Lintel was hiding it and stops
unexpectedly.

> [!IMPORTANT]
> Lintel isn't code-signed yet, so Windows doesn't know who made it:
> - **SmartScreen** may say *Windows protected your PC*. Click **More info**, then **Run anyway**.
> - **Smart App Control**, if it's on, may block Lintel: it only lets unsigned apps run when
>   Microsoft's cloud service judges them safe, and it has no "run anyway". It judges each file
>   on its own, so if it blocks the portable zip, try the installer. If it blocks that too, you
>   can [build Lintel yourself](CONTRIBUTING.md#building-from-source) until it's signed.
>
>   Turning Smart App Control off lets Lintel run, but then Windows stops checking every unsigned
>   program, not just this one, and SmartScreen still asks as above. On Windows 11 24H2 or later,
>   fully updated, you can turn it back on in Windows Security → App & browser control → Smart App
>   Control. On earlier versions, turning it off is for good unless you reset or reinstall Windows,
>   so check yours first (Settings → System → About). Windows 10 doesn't have Smart App Control.
>
> Each release lists the SHA-256 of its files in `SHA256SUMS.txt`, so you can check a download
> with `Get-FileHash`.

To uninstall, go to **Settings → Apps → Installed apps → Lintel**. Tick
**Delete the application data** to also remove your settings and the sign-in entry.

## Using it

Click an item to open its menu; click it again, press <kbd>Esc</kbd> or click anywhere else to
close it. With a menu open, moving along the bar opens the next one. In a menu, the arrow keys
move and <kbd>Enter</kbd> picks. Middle-click the track to play or pause, and scroll over the
volume to change it.

To quit, open the logo menu and choose **Quit Lintel**. The space it reserved goes back to your
windows.

## Settings

Logo menu → **Menu Bar Settings**. Changes apply and save as you make them, to
`%APPDATA%\Lintel\settings.json`:

- **Appearance**: Auto, light or dark
- **Material**: solid or glass
- **Palette**
- **Screens**, with more than one: the main one, all of them, or one you pick
- **Position**: top, bottom, left or right
- **Size**: Compact, Standard or Large
- **Clock**: Windows' format, 12-hour or 24-hour, with or without the date and seconds
- **Show in the bar**: open apps (with bars on every screen, optionally just each screen's own),
  now playing, CPU and memory, volume, network, Bluetooth, the Control Centre, battery, and
  **Notification area icons** (on by default; they need Apron, and the setting says when it isn't
  running. Turn it off to keep them in Apron's dock only, or turn on Apron's **Keep the icons in
  the dock too** to have them in both)
- **Hide the Windows taskbar**: sets it to auto-hide while Lintel runs, and puts it back when
  Lintel quits
- **Start Lintel when I sign in**

## Part of Mullion

Lintel is one of [Mullion](https://github.com/Aduneer/Mullion)'s apps, which rework the Windows
desktop, with [Oriel](../oriel/README.md), the dashboard for your second screen,
[Fanlight](../fanlight/README.md), search and launch, [Bay](../bay/README.md), every window at once,
[Sash](../sash/README.md), windows snapped from the keyboard, [Mitre](../mitre/README.md), hot
corners, [Apron](../apron/README.md), the dock, and [Shutter](../shutter/README.md), which closes
Windows' nags. They share their themes, and Mullion's installer installs any of them in one go. Each
is still its own program, which works alone. If Oriel is installed, the logo menu has a shortcut to
it. When Mullion runs Apron too, your open apps are in Apron's dock, so Lintel's bar leaves them out
until you tick **Open apps** under **Show in the bar**. The other way round, the notification area's
icons move from Apron's dock to Lintel's bar.

## FAQ

**Where are my tray icons?**
Only one program at a time can hold the notification area. With Apron running, that's Apron, which
takes the taskbar's place and passes the icons on to Lintel. Without it, Windows' taskbar has them
as always, and Lintel's bar shows none. An icon whose app runs as administrator can't be clicked
from Lintel (Windows keeps apps apart that way); clicking it says so and offers to open the app
again.

**My taskbar is at the top too. Where does Lintel go?**
Windows stacks app bars on the same edge, so Lintel sits just below the taskbar. Move one of
them (Lintel to another edge, or the taskbar back to the bottom) for the classic look.

**"Hide the Windows taskbar" is greyed out.**
Windows only auto-hides a taskbar at the bottom of the screen, so the setting is greyed out
while yours is anywhere else.

**Will my taskbar come back?**
Yes: when you untick the setting or quit Lintel, the taskbar goes back to how it was. If Lintel
stops some other way (it crashes, or Task Manager ends it), a small helper that waits beside it,
`lintel-guard.exe`, puts the taskbar back; failing that, the next time Lintel starts, it does
(unless the setting is still on). With Apron hiding the taskbar too, it comes back when both have
stopped.

**Why does the network item say "Wi-Fi" but not how strong it is?**
Windows only tells apps the Wi-Fi signal strength when they have location permission. Without
it, Lintel shows the network's name and that you're on Wi-Fi, but no bars.

**It disappeared while I was watching a video.**
Lintel hides while an app is full screen, so games and videos get the whole screen, and comes
back when you leave full screen.

**Does it slow my PC down?**
It updates once a second. A debug build uses about 2% of one CPU core and 140 MB of memory, most
of that for the WebView2 pages that draw the bar and its menus, plus a little for each extra
screen with a bar. No admin rights, drivers or
services.

**Does it go online?**
No. Everything comes from Windows itself, on your PC.

**Why isn't it signed?**
Honestly, because it costs money. Signing takes a certificate paid for every month, or a track
record before a free one for open source will sign it, and Mullion is free and earns nothing. So
it isn't, for now. What you can check instead: each release is built from its tagged source by
GitHub Actions, in public, `SHA256SUMS.txt` lists every file's SHA-256, and you can
[build it yourself](CONTRIBUTING.md#building-from-source). It'll be signed once one of those
becomes possible.

## Roadmap

- Signed releases, then winget

Something you'd like to see? Say so in [Discussions](https://github.com/Aduneer/Mullion/discussions).

## Contributing

Bug reports, ideas and pull requests are welcome: [open an issue](https://github.com/Aduneer/Mullion/issues/new/choose) for a
bug, or start a [discussion](https://github.com/Aduneer/Mullion/discussions) for an idea or a question.
[CONTRIBUTING.md](CONTRIBUTING.md) covers building from source, how Lintel works and working on
the bar in a browser without building the Rust side.

## License

[MIT](LICENSE)

The palettes other than the Default one (Oriel's own) are adapted from [Catppuccin](https://catppuccin.com),
[Nord](https://www.nordtheme.com), [Gruvbox](https://github.com/morhetz/gruvbox),
[Rosé Pine](https://rosepinetheme.com) and [Solarized](https://ethanschoonover.com/solarized/),
all MIT licensed.

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/banner-dark.svg">
  <img src="assets/banner-light.svg" width="640" alt="Shutter">
</picture>

**Windows' nags, closed.**

*Let's finish setting up your PC. Remind me in 3 days?*<br>
Remind me never.

[![Latest release](https://img.shields.io/github/v/release/Aduneer/Mullion?color=%23a84c66)](https://github.com/Aduneer/Mullion/releases/latest)
[![MIT license](https://img.shields.io/badge/license-MIT-a84c66)](LICENSE)
![Windows 11](https://img.shields.io/badge/Windows-11-a84c66)
![Built with Rust and Tauri 2](https://img.shields.io/badge/Rust-Tauri%202-9085e9?logo=rust)

[Install](#install) · [Using it](#using-it) · [What it closes](#what-it-closes) · [FAQ](#faq) · [Contributing](CONTRIBUTING.md)

</div>

<picture>
  <source media="(prefers-color-scheme: light)" srcset="docs/images/open-light.png">
  <img alt="Shutter's window: a house with twelve windows, most of them lit with one of Windows' nags in it and the rest with their shutters down, under a Remind me never button" src="docs/images/open-dark.png">
</picture>

Windows likes to ask. Whether you'd finish setting up a PC you set up two years ago, whether you'd
like an app you've never heard of, whether your files would be happier in the cloud. Most of it can
be turned off, one switch at a time, in half a dozen places. Shutter puts the switches in one house,
with one button.

## Why Shutter

- **One button.** **Remind me never** pulls the shutter down on every nag. Or click a window to
  close just that one.
- **It keeps them closed.** Windows sometimes turns one back on. Shutter closes it again within a
  second and writes it in its diary, so you can see who started it.
- **It knows when to stop.** Turn one back on yourself, in Windows' Settings, and Shutter leaves it
  alone. If Windows insists more than three times in an hour, it stops arguing.
- **Everything goes back.** It remembers each setting as it was before it touched it, and **Put
  everything back** does exactly that.
- **It never nags.** No notifications, ever.
- **Light.** It doesn't poll: Windows wakes it when one of those settings changes. With its window
  closed it's a few megabytes and no CPU.
- **Private.** No account, no telemetry, and it never goes online. See [SECURITY.md](SECURITY.md).

## Using it

Open Shutter and press **Remind me never**. That's it: night falls, and it's quiet.

<picture>
  <source media="(prefers-color-scheme: light)" srcset="docs/images/quiet-light.png">
  <img alt="Shutter with every shutter down: a night sky, a full moon and a cat on the roof" src="docs/images/quiet-dark.png">
</picture>

- **Click a window** to close or open just that nag. Point at a closed one to peek through the
  slats.
- **Diary**, at the bottom, has what Windows turned back on, and when.
- **Put everything back** gives each setting the value it had before Shutter.
- **Paint** picks the shutters' colour, one of Mullion's six palettes, and evening or afternoon.
- **Start at sign-in** keeps it watching after a restart. Run from Mullion, it starts with Mullion.

Closing the window leaves Shutter watching, from its icon in the notification area. Quitting it
leaves the closed ones closed; it only stops watching.

## What it closes

| Nag | What it is |
| --- | --- |
| Finish setting up | *Let's finish setting up your PC*, full screen, after an update or a restart |
| Tips and suggestions | Tips and suggestions as notifications |
| Apps in Start | Recommendations for apps, tips and more in Start |
| Account reminders | Reminders about your Microsoft account in Start |
| Offers in Settings | Suggested content in the Settings app |
| Account notices | Notices about your account in the Settings app |
| Cloud offers | OneDrive offers in File Explorer, and its other sync notices there |
| Link your phone | Suggestions for using your phone with Windows. A phone that's linked stays linked |

And four with **no promises**: Windows has no switch for them, or none it shows everyone, so Shutter
turns off the setting behind them and hopes.

| Nag | What it is |
| --- | --- |
| Welcome page | The page about what's new, after an update |
| Back up your PC | Reminders to back up to OneDrive, and Windows' "Suggested" notifications |
| Lock screen facts | Facts and tips over a picture of your own on the lock screen. Spotlight's own stay |
| Self-installing apps | Apps that Windows adds to Start by itself |

It leaves alone whatever you might need: Windows updates, security warnings, and your apps' own
notifications. It doesn't remove anything from Windows either.

## Install

Shutter is made for Windows 11. It runs on Windows 10 too, but hasn't been tried there, and some of
these nags don't exist on it.

1. Download **Shutter-*version*-setup.exe** from the [latest release](https://github.com/Aduneer/Mullion/releases/latest), or
   **Mullion-*version*-setup.exe** there to pick from all of Mullion's apps at once.
2. Run it. It installs just for you, with no admin prompt, and adds Shutter to the Start menu.
3. Start Shutter. Nothing changes until you close something.

Prefer not to install anything? Download **Shutter-*version*-portable.zip** instead, unzip it into a
folder of its own (not straight into Downloads) and run `shutter.exe`.

> [!IMPORTANT]
> Shutter isn't code-signed yet, so Windows doesn't know who made it:
> - **SmartScreen** may say *Windows protected your PC*. Click **More info**, then **Run anyway**.
> - **Smart App Control**, if it's on, may block Shutter: it only lets unsigned apps run when
>   Microsoft's cloud service judges them safe, and it has no "run anyway". It judges each file
>   on its own, so if it blocks the portable zip, try the installer. If it blocks that too, you
>   can [build Shutter yourself](CONTRIBUTING.md#building-from-source) until it's signed.
>
>   Turning Smart App Control off lets Shutter run, but then Windows stops checking every unsigned
>   program, not just this one, and SmartScreen still asks as above. On Windows 11 24H2 or later,
>   fully updated, you can turn it back on in Windows Security → App & browser control → Smart App
>   Control. On earlier versions, turning it off is for good unless you reset or reinstall Windows,
>   so check yours first (Settings → System → About). Windows 10 doesn't have Smart App Control.
>
> Each release lists the SHA-256 of its files in `SHA256SUMS.txt`, so you can check a download
> with `Get-FileHash`.

To uninstall, go to **Settings → Apps → Installed apps → Shutter**. What you closed stays closed. Tick
**Delete the application data** to put every setting back as it was, and remove Shutter's own files
and sign-in entry too.

## Part of Mullion

Shutter is one of [Mullion](https://github.com/Aduneer/Mullion)'s apps, which rework the Windows
desktop, with [Oriel](../oriel/README.md), the dashboard for your second screen,
[Lintel](../lintel/README.md), the menu bar, [Fanlight](../fanlight/README.md), search and launch,
[Bay](../bay/README.md), every window at once, [Sash](../sash/README.md), windows snapped from the
keyboard, [Mitre](../mitre/README.md), hot corners, and [Apron](../apron/README.md), the dock. They
share their themes, and Mullion's installer installs any of them in one go. Each is still its own
program, which works alone.

## FAQ

**Why is it called Shutter?**
Mullion's apps are all named after parts of a window. This is the part you close.

**A nag came back.**
If Shutter's window shows it lit, something turned it back on: the diary says what happened. If it's
closed and you still see the nag, Windows has a new way of asking. Please
[say what it says and where](https://github.com/Aduneer/Mullion/issues/new/choose), so Shutter can learn it.

**How does it know it was Windows, and not me?**
Windows doesn't say who changed a setting. If Settings, Folder Options or the Registry Editor is in
front at that moment, Shutter takes it that you did, and leaves it open. Otherwise it was Windows, or
another program.

**Is it safe?**
It only turns off settings of your own account, almost all of which have a switch in Windows' own
Settings, and needs no admin rights. [SECURITY.md](SECURITY.md) lists every one of them.

**Will it survive the next big Windows update?**
What's closed usually does, and Shutter closes what doesn't. But Microsoft renames these settings now
and then, and adds new ones, so a big update can bring a nag Shutter hasn't met.

**Does it go online?**
No.

**Why isn't it signed?**
Honestly, because it costs money. Signing takes a certificate paid for every month, or a track
record before a free one for open source will sign it, and Mullion is free and earns nothing. So
it isn't, for now. What you can check instead: each release is built from its tagged source by
GitHub Actions, in public, `SHA256SUMS.txt` lists every file's SHA-256, and you can
[build it yourself](CONTRIBUTING.md#building-from-source). It'll be signed once one of those
becomes possible.

## Roadmap

- More nags, as Windows thinks of them
- Signed releases, then winget

Something you'd like to see? Say so in [Discussions](https://github.com/Aduneer/Mullion/discussions).

## Contributing

Bug reports, ideas and pull requests are welcome: [open an issue](https://github.com/Aduneer/Mullion/issues/new/choose) for a
bug, or start a [discussion](https://github.com/Aduneer/Mullion/discussions) for an idea or a question.
[CONTRIBUTING.md](CONTRIBUTING.md) covers building from source, how Shutter works, adding a nag and working on
its page in a browser without building the Rust side.

## License

[MIT](LICENSE)

The palettes other than the Default one (Oriel's own) are adapted from [Catppuccin](https://catppuccin.com),
[Nord](https://www.nordtheme.com), [Gruvbox](https://github.com/morhetz/gruvbox),
[Rosé Pine](https://rosepinetheme.com) and [Solarized](https://ethanschoonover.com/solarized/),
all MIT licensed.

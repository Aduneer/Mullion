# Security

If you find a security problem in Shutter, please report it privately rather than in a public issue:
on GitHub, open the **Security** tab and choose **Report a vulnerability**. You'll get a reply as
soon as possible, and credit in the fix's release notes if you'd like it.

Useful things to include: what an attacker could do, the steps to reproduce it, and the Shutter and
Windows versions you tried.

## What Shutter does and doesn't do

- It never connects to the internet. There's no update check, account or telemetry, and the
  content security policy keeps its page from loading anything that isn't part of the app.
- What it changes in Windows, and only for a nag you close, or open again: these values, all numbers,
  under `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion` (`src-tauri/src/nags.rs`). Closed
  is 0.

  | Nag | Values |
  | --- | --- |
  | Finish setting up | `UserProfileEngagement\ScoobeSystemSettingEnabled` |
  | Tips and suggestions | `ContentDeliveryManager\SubscribedContent-338389Enabled` |
  | Apps in Start | `Explorer\Advanced\Start_IrisRecommendations` |
  | Account reminders | `Explorer\Advanced\Start_AccountNotifications` |
  | Offers in Settings | `ContentDeliveryManager\SubscribedContent-338393Enabled`, `-353694Enabled` and `-353696Enabled` |
  | Account notices | `SystemSettings\AccountNotifications\EnableAccountNotifications` |
  | Cloud offers | `Explorer\Advanced\ShowSyncProviderNotifications` |
  | Link your phone | `Mobility\OptedIn` |
  | Welcome page | `ContentDeliveryManager\SubscribedContent-310093Enabled` |
  | Back up your PC | `Enabled` in `Notifications\Settings\Windows.SystemToast.BackupReminder` and `...\Windows.SystemToast.Suggested` |
  | Lock screen facts | `ContentDeliveryManager\RotatingLockScreenOverlayEnabled` and `SubscribedContent-338387Enabled` |
  | Self-installing apps | `ContentDeliveryManager\SilentInstalledAppsEnabled` |

- It asks Windows to be told when one of those keys changes (`RegNotifyChangeKeyValue`), and then
  reads those values again. When a closed one was turned back on, it also looks at which program's
  window is in front, only to tell whether that's Settings, Folder Options or the Registry Editor,
  and keeps nothing of it.
- What it keeps, in `%APPDATA%\Shutter`: `nags.json`, each value as it was before Shutter changed it,
  which nags are closed, and the diary (the last 200 lines); and `settings.json`, its theme and
  palette. The values are saved before anything is changed. Nothing else.
- **Put everything back**, `shutter.exe --put-back`, and uninstalling with **Delete the application
  data** ticked, all give each value what it had, and remove the ones that weren't there.
- It runs as you, without admin rights, and installs per user. **Start at sign-in** adds an entry
  under `HKEY_CURRENT_USER\...\Run`, which uninstalling removes.
- Like any app run from a folder you can write to, the portable exe loads some Windows DLLs by
  name, so a malicious DLL dropped next to it could be loaded. Keep the portable copy in a folder
  of its own, not in Downloads.
- Releases are built by GitHub Actions from the tagged commit. Each release lists the SHA-256 of
  its files in `SHA256SUMS.txt`. They aren't code-signed: see the README's FAQ for why.

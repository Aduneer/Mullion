//! The nags: what Windows says, and the per-user values that decide whether it says it. Each was
//! found on Windows 11 build 26300 by flipping Windows' own switch and reading what it wrote,
//! except those with `sure: false`, for which Windows shows no switch: the window says so.

/// A value under HKCU\Software\Microsoft\Windows\CurrentVersion. 0 is off for all of them.
pub struct Val {
    pub key: &'static str,
    pub name: &'static str,
    /// Whether Windows nags while the value isn't there.
    pub unset_on: bool,
}

pub struct Nag {
    /// Also what `ui/shutter.js` finds its words by.
    pub id: &'static str,
    pub sure: bool,
    pub vals: &'static [Val],
}

const fn on(key: &'static str, name: &'static str) -> Val {
    Val { key, name, unset_on: true }
}

const CDM: &str = "ContentDeliveryManager";
const EXPLORER: &str = r"Explorer\Advanced";

pub const NAGS: &[Nag] = &[
    Nag { id: "finish-setup", sure: true, vals: &[on("UserProfileEngagement", "ScoobeSystemSettingEnabled")] },
    Nag { id: "tips", sure: true, vals: &[on(CDM, "SubscribedContent-338389Enabled")] },
    Nag { id: "start-recommendations", sure: true, vals: &[on(EXPLORER, "Start_IrisRecommendations")] },
    Nag { id: "start-account", sure: true, vals: &[on(EXPLORER, "Start_AccountNotifications")] },
    Nag {
        id: "settings-suggestions",
        sure: true,
        vals: &[on(CDM, "SubscribedContent-338393Enabled"), on(CDM, "SubscribedContent-353694Enabled"), on(CDM, "SubscribedContent-353696Enabled")],
    },
    Nag { id: "settings-notifications", sure: true, vals: &[on(r"SystemSettings\AccountNotifications", "EnableAccountNotifications")] },
    Nag { id: "explorer-offers", sure: true, vals: &[on(EXPLORER, "ShowSyncProviderNotifications")] },
    // Only the suggestions: a phone that's linked stays linked.
    Nag { id: "phone", sure: true, vals: &[Val { key: "Mobility", name: "OptedIn", unset_on: false }] },
    Nag { id: "welcome", sure: false, vals: &[on(CDM, "SubscribedContent-310093Enabled")] },
    Nag {
        id: "backup",
        sure: false,
        vals: &[
            on(r"Notifications\Settings\Windows.SystemToast.BackupReminder", "Enabled"),
            on(r"Notifications\Settings\Windows.SystemToast.Suggested", "Enabled"),
        ],
    },
    Nag { id: "lock-tips", sure: false, vals: &[on(CDM, "RotatingLockScreenOverlayEnabled"), on(CDM, "SubscribedContent-338387Enabled")] },
    Nag { id: "silent-apps", sure: false, vals: &[on(CDM, "SilentInstalledAppsEnabled")] },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_nag_has_its_words_on_the_page() {
        let page = include_str!("../../ui/shutter.js");
        for (i, n) in NAGS.iter().enumerate() {
            assert!(page.contains(&format!("\"{}\": [", n.id)), "{}", n.id);
            assert!(NAGS[i + 1..].iter().all(|m| m.id != n.id));
        }
    }
}

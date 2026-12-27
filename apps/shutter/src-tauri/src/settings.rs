//! Shutter's look, stored as JSON in %APPDATA%\Shutter\settings.json (beside the other apps'
//! folders). What it closed, and what was there before, is in nags.json next to it (`keeper`).

use mullion_core::look::{self, THEMES};
use mullion_core::settings::{read_json, write_json, PALETTES};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Settings {
    /// "auto" (follow Windows), "dark" (evening) or "light" (afternoon).
    pub theme: String,
    /// One of the suite's palettes: what the shutters are painted in.
    pub palette: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { theme: "auto".into(), palette: "oriel".into() }
    }
}

pub fn dir() -> PathBuf {
    mullion_core::settings::dir("Shutter")
}

fn path() -> PathBuf {
    dir().join("settings.json")
}

impl Settings {
    pub fn load() -> Self {
        read_json::<Settings>(&path()).unwrap_or_default().clamp()
    }

    pub fn save(&self) -> std::io::Result<()> {
        write_json(&path(), self, true)
    }

    /// What the window shows: Mullion's look for every app, while there is one.
    pub fn shown(&self) -> Self {
        let mut s = self.clone();
        look::overlay(&mut s.theme, &mut s.palette, None);
        s
    }

    /// Anything a hand-edited file got wrong goes back to its default.
    pub fn clamp(mut self) -> Self {
        let d = Settings::default();
        if !THEMES.contains(&self.theme.as_str()) {
            self.theme = d.theme;
        }
        if !PALETTES.contains(&self.palette.as_str()) {
            self.palette = d.palette;
        }
        self
    }
}

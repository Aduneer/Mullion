//! The sticky note widget's text, in %APPDATA%\Oriel\note.json. A file of its own rather than one of
//! the settings: every settings save writes them all, as the page last knew them, so a note among
//! them could be put back to an older one, and an older Oriel would drop it.

use mullion_core::settings::{dir, write_json};
use serde::{Deserialize, Serialize};
use std::io::ErrorKind;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Default)]
struct Note {
    text: String,
}

fn path() -> PathBuf {
    dir("Oriel").join("note.json")
}

/// The note, or nothing if there isn't one yet. A file that's there but can't be read is an error,
/// so the widget doesn't take it for an empty note and save over it.
pub fn load() -> Result<String, String> {
    let text = match std::fs::read_to_string(path()) {
        Ok(text) => text,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(String::new()),
        Err(e) => return Err(e.to_string()),
    };
    // Notepad and PowerShell can save with a byte-order mark, which serde_json rejects.
    let note: Note = serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())?;
    Ok(note.text)
}

pub fn save(text: String) -> Result<(), String> {
    write_json(&path(), &Note { text }, true).map_err(|e| e.to_string())
}

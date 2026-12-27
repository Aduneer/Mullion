//! Closing nags, remembering what was there, and keeping them closed without a fight.

use crate::nags::{Nag, NAGS};
use crate::{reg, who};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use windows::Win32::Foundation::{HANDLE, WAIT_OBJECT_0};
use windows::Win32::System::Threading::{CreateEventW, WaitForMultipleObjects, INFINITE};

/// Windows opening a nag again after this many closings within an hour is a fight. Shutter stops
/// rather than win it.
const ROUNDS: usize = 3;
const HOUR: u64 = 3600;
/// How much of the diary is kept.
const PAGES: usize = 200;

/// A value as it was before Shutter first touched it.
#[derive(Clone, Serialize, Deserialize)]
struct Was {
    key: String,
    name: String,
    had_key: bool,
    value: Option<u32>,
}

#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(default)]
struct Kept {
    /// Shutter closed it and keeps it closed.
    shut: bool,
    was: Vec<Was>,
    /// When Windows opened it again and Shutter closed it.
    again: Vec<u64>,
    /// Why Shutter leaves it open: "you" or "fight".
    left: Option<String>,
}

/// A line of the diary.
#[derive(Clone, Serialize, Deserialize)]
pub struct Entry {
    t: u64,
    id: String,
    /// "again", "away" (it was open when Shutter started), "you" or "fight".
    kind: String,
    count: usize,
}

/// nags.json.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    nags: BTreeMap<String, Kept>,
    log: Vec<Entry>,
}

/// A nag, as the window shows it.
#[derive(Serialize)]
pub struct Row {
    id: &'static str,
    sure: bool,
    open: bool,
    shut: bool,
    /// Shutter has changed it, so there's something to put back.
    touched: bool,
    left: Option<String>,
    count: usize,
    since: Option<u64>,
}

pub struct Keeper {
    saved: Saved,
    file: PathBuf,
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

fn find(id: &str) -> Result<&'static Nag, String> {
    NAGS.iter().find(|n| n.id == id).ok_or_else(|| format!("There's no nag called {id}"))
}

fn is_open(n: &Nag) -> bool {
    n.vals.iter().any(|v| reg::read(v.key, v.name).map_or(v.unset_on, |x| x != 0))
}

/// Whether Windows, having opened a nag at each of these times, has now opened it once too often.
fn insists(again: &[u64], now: u64) -> bool {
    again.iter().filter(|t| **t + HOUR > now).count() >= ROUNDS
}

impl Keeper {
    pub fn load() -> Self {
        let file = crate::settings::dir().join("nags.json");
        let saved = match std::fs::read(&file).map(|b| serde_json::from_slice(&b)) {
            Ok(Ok(s)) => s,
            // Unreadable: keep it aside, since it has what was there before.
            Ok(Err(_)) => {
                let _ = std::fs::rename(&file, file.with_extension("unreadable"));
                Saved::default()
            }
            Err(_) => Saved::default(),
        };
        Keeper { saved, file }
    }

    fn save(&self) -> Result<(), String> {
        mullion_core::settings::write_json(&self.file, &self.saved, true).map_err(|e| e.to_string())
    }

    fn note(&mut self, id: &str, kind: &str) {
        let count = self.saved.nags.get(id).map_or(0, |k| k.again.len());
        self.saved.log.push(Entry { t: now(), id: id.into(), kind: kind.into(), count });
        let extra = self.saved.log.len().saturating_sub(PAGES);
        self.saved.log.drain(..extra);
    }

    pub fn rows(&self) -> Vec<Row> {
        NAGS.iter()
            .map(|n| {
                let k = self.saved.nags.get(n.id).cloned().unwrap_or_default();
                Row { id: n.id, sure: n.sure, open: is_open(n), shut: k.shut, touched: !k.was.is_empty(), left: k.left, count: k.again.len(), since: k.again.first().copied() }
            })
            .collect()
    }

    pub fn log(&self) -> &[Entry] {
        &self.saved.log
    }

    /// Close a nag. What was there is on disk before anything is changed.
    pub fn close(&mut self, id: &str) -> Result<(), String> {
        let n = find(id)?;
        let k = self.saved.nags.entry(id.into()).or_default();
        if k.was.is_empty() {
            k.was = n.vals.iter().map(|v| Was { key: v.key.into(), name: v.name.into(), had_key: reg::key_exists(v.key), value: reg::read(v.key, v.name) }).collect();
        }
        k.shut = true;
        k.left = None;
        self.save()?;
        n.vals.iter().try_for_each(|v| reg::write(v.key, v.name, 0))
    }

    /// Open a nag: as it was before Shutter, or on, if it was off already.
    pub fn open(&mut self, id: &str) -> Result<(), String> {
        let n = find(id)?;
        self.put_back(id)?;
        if !is_open(n) {
            n.vals.iter().try_for_each(|v| reg::write(v.key, v.name, 1))?;
        }
        self.save()
    }

    /// Stop keeping a nag closed, and put its values back as they were.
    fn put_back(&mut self, id: &str) -> Result<(), String> {
        let Some(k) = self.saved.nags.get_mut(id) else { return Ok(()) };
        k.shut = false;
        k.left = None;
        k.was.iter().try_for_each(|w| match w.value {
            Some(v) => reg::write(&w.key, &w.name, v),
            None => reg::remove(&w.key, &w.name, !w.had_key),
        })
    }

    /// Put every nag back exactly as it was before Shutter. One that Windows won't let go back
    /// keeps what's remembered of it, to try again.
    pub fn restore(&mut self) -> Result<(), String> {
        let mut failed = None;
        for n in NAGS {
            match self.put_back(n.id) {
                Ok(()) => {
                    if let Some(k) = self.saved.nags.get_mut(n.id) {
                        k.was.clear();
                    }
                }
                Err(e) => failed = Some(e),
            }
        }
        self.save()?;
        failed.map_or(Ok(()), Err)
    }

    /// Look at the nags Shutter keeps closed. One that's open again was opened by the person, if
    /// they're in Settings right now, and is left alone; otherwise by Windows, and is closed again,
    /// unless it `insists`. True if anything changed.
    fn check(&mut self, away: bool) -> bool {
        let mut any = false;
        for n in NAGS {
            let Some(k) = self.saved.nags.get_mut(n.id).filter(|k| k.shut && is_open(n)) else { continue };
            any = true;
            let kind = if !away && who::person_in_settings() {
                "you"
            } else if insists(&k.again, now()) {
                "fight"
            } else {
                k.again.push(now());
                for v in n.vals {
                    let _ = reg::write(v.key, v.name, 0);
                }
                if away { "away" } else { "again" }
            };
            if matches!(kind, "you" | "fight") {
                k.shut = false;
                k.left = Some(kind.into());
            }
            self.note(n.id, kind);
        }
        if any {
            let _ = self.save();
        }
        any
    }
}

/// Wait, on this thread and using no CPU, for Windows to say one of the keys changed.
pub fn keep_watch(keeper: Arc<Mutex<Keeper>>, changed: impl Fn()) {
    if keeper.lock().unwrap().check(true) {
        changed();
    }
    let mut keys: Vec<&str> = NAGS.iter().flat_map(|n| n.vals).map(|v| v.key).collect();
    keys.sort();
    keys.dedup();
    let events: Vec<HANDLE> = keys.iter().filter_map(|_| unsafe { CreateEventW(None, false, false, None) }.ok()).collect();
    if events.len() < keys.len() {
        return;
    }
    let mut held: Vec<_> = keys.iter().zip(&events).map(|(k, e)| reg::watch(k, *e)).collect();
    loop {
        let r = unsafe { WaitForMultipleObjects(&events, false, INFINITE) };
        let i = r.0.wrapping_sub(WAIT_OBJECT_0.0) as usize;
        if i >= keys.len() {
            return;
        }
        // Watch again before looking, so a change in between isn't missed.
        held[i] = reg::watch(keys[i], events[i]);
        // Settings writes one switch's values one after another.
        std::thread::sleep(Duration::from_millis(150));
        keeper.lock().unwrap().check(false);
        // Also for a change it does nothing about, so an open window shows it.
        changed();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_closings_in_an_hour_is_enough() {
        let t = 1_000_000;
        assert!(!insists(&[], t));
        assert!(!insists(&[t - 20, t - 10], t));
        assert!(insists(&[t - 30, t - 20, t - 10], t));
        // The same three, spread over days, are no fight.
        assert!(!insists(&[t - 90_000, t - 50_000, t - 10], t));
    }
}

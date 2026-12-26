//! Setting Windows' taskbar to auto-hide, as its own settings can, for the apps that stand in for
//! it (Lintel, when asked, and Apron), and putting it back as it was.
//!
//! Getting it back is what matters most. How it was is kept in a note beside the app's settings
//! until it's put back: on quit; by the app's guard (`lintel-guard.exe`, `apron-guard.exe`), which
//! waits for the app to end and runs it with `--restore-taskbar` if it ended without doing it (a
//! crash, or ended from Task Manager); and by the next start, which finds the note.
//!
//! Both apps can hide it at once. The second notes what the first found, not what the first did,
//! and whichever stops first leaves the taskbar hidden for the other.

use crate::ffi::*;
use crate::{settings, suite};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

/// What the guards and the uninstallers pass to have the taskbar put back.
pub const RESTORE: &str = "--restore-taskbar";
/// What a guard passes with it: not if the app has been started again meanwhile (Mullion does,
/// when it crashes), as that one has the note now.
const UNLESS_RUNNING: &str = "--unless-running";

/// The apps that hide it.
const HIDERS: &[&str] = &["Lintel", "Apron"];

fn note(app: &str) -> PathBuf {
    settings::dir(app).join("taskbar-state")
}

fn noted(app: &str) -> Option<isize> {
    std::fs::read_to_string(note(app)).ok()?.trim().parse().ok()
}

fn others(app: &str) -> impl Iterator<Item = &'static str> + '_ {
    HIDERS.iter().copied().filter(move |a| *a != app)
}

fn data(tray: isize, state: isize) -> APPBARDATA {
    APPBARDATA { cbSize: std::mem::size_of::<APPBARDATA>() as u32, hWnd: tray, uCallbackMessage: 0, uEdge: 0, rc: RECT::default(), lParam: state }
}

fn state(tray: isize) -> isize {
    unsafe { SHAppBarMessage(ABM_GETSTATE, &mut data(tray, 0)) as isize }
}

fn set_state(tray: isize, state: isize) {
    unsafe { SHAppBarMessage(ABM_SETSTATE, &mut data(tray, state)) };
}

/// Set the taskbar (`tray`, Explorer's window) to auto-hide for `app`, noting first how it was,
/// and have the app's guard watch. False if it couldn't be noted, and so wasn't hidden.
pub fn hide(app: &str, tray: isize) -> bool {
    let now = state(tray);
    // Only the first time: after that, what's on screen is our doing.
    if !note(app).exists() {
        let was = others(app).find_map(noted).unwrap_or(now);
        let _ = std::fs::create_dir_all(settings::dir(app));
        if std::fs::write(note(app), was.to_string()).is_err() {
            return false; // without a note of how it was, it couldn't be put back
        }
    }
    keep_hidden(tray);
    guard(app);
    true
}

/// Set it to auto-hide again if it's been set back by hand.
pub fn keep_hidden(tray: isize) {
    let now = state(tray);
    if now & ABS_AUTOHIDE == 0 {
        set_state(tray, now | ABS_AUTOHIDE);
    }
}

/// Put the taskbar back as it was before `app` hid it, if it did (now, or in a run that didn't get
/// to). While the other app that hides it still does, it stays hidden, and that one puts it back.
pub fn restore(app: &str, tray: isize) {
    if !note(app).is_file() {
        return;
    }
    let was = noted(app);
    // The note goes first, so that of two apps stopping together, one finds the other's gone.
    let _ = std::fs::remove_file(note(app));
    if others(app).any(|o| note(o).is_file() && suite::is_running(o)) {
        return;
    }
    if let Some(was) = was {
        set_state(tray, was);
    }
}

/// For `RESTORE`: whether an `app` that hid the taskbar ended without putting it back, as the note
/// it leaves says. Otherwise the taskbar is to be left alone.
pub fn left_hidden(app: &str) -> bool {
    let started_again = || {
        let me = std::env::current_exe().unwrap_or_default();
        suite::running(&me).iter().any(|&pid| pid != std::process::id())
    };
    note(app).is_file() && !(std::env::args().any(|a| a == UNLESS_RUNNING) && started_again())
}

/// Start the app's guard (`<app>-guard.exe`, beside this exe), once, to put the taskbar back if the
/// app ends without doing it. If it's missing (a build without it), the next start still does.
fn guard(app: &str) {
    static GUARDED: AtomicBool = AtomicBool::new(false);
    if GUARDED.swap(true, Ordering::Relaxed) {
        return;
    }
    let Ok(me) = std::env::current_exe() else { return };
    let guard = me.with_file_name(format!("{}-guard.exe", app.to_lowercase()));
    if !guard.is_file() {
        return;
    }
    use std::os::windows::process::CommandExt;
    // DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP: no console, and not ended with the app's.
    let _ = std::process::Command::new(guard).arg(std::process::id().to_string()).arg(&me).creation_flags(0x0000_0008 | 0x0000_0200).spawn();
}

/// All a guard does: wait for the app that started it (its process id and exe are the arguments)
/// to end, and if its note is still there, have it put the taskbar back.
pub fn watch(app: &str) {
    let args: Vec<String> = std::env::args().collect();
    let (Some(pid), Some(exe)) = (args.get(1).and_then(|p| p.parse::<u32>().ok()), args.get(2)) else { return };
    let Some(process) = suite::Process::open(pid) else { return };
    process.wait();
    if note(app).exists() {
        let _ = std::process::Command::new(exe).args([RESTORE, UNLESS_RUNNING]).status();
    }
}

//! Apron standing in for Windows' taskbar: every taskbar (Explorer's `Shell_TrayWnd`, and each
//! screen's `Shell_SecondaryTrayWnd`) is hidden outright, and set to auto-hide as its own settings
//! can, so it neither shows nor pops up when the pointer touches the edge. Explorer shows them
//! again now and then by itself, so each beat of the host hides any that are showing.
//!
//! Getting it back is what matters most (`mullion_core::taskbar`, which Lintel uses too). How it was
//! is kept in a file beside the settings until it's put back: on quit; by `apron-guard.exe`, which waits for Apron to end and runs
//! `apron.exe --restore-taskbar` if it ended without doing it (a crash, or ended from Task Manager);
//! and by the next start, which finds the file. Signing out or restarting Windows brings the
//! taskbar back too, since hiding it isn't saved anywhere; only the auto-hide is, and the file
//! has what it was.
//!
//! Hidden like this, Explorer stops keeping the dock's strip out of the work area (the part of
//! the screen windows maximize into), so Apron keeps it out itself (`keep_work_area`).

use crate::ffi::*;
use mullion_core::taskbar;
pub use mullion_core::taskbar::RESTORE;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

static HIDING: AtomicBool = AtomicBool::new(false);
/// Each screen's work area (by the screen's rectangle) before Apron moved it in, and where Apron
/// moved it to.
static WORK: Mutex<Vec<(RECT, RECT, RECT)>> = Mutex::new(Vec::new());

/// Whether Apron is hiding the taskbar now.
pub fn hiding() -> bool {
    HIDING.load(Ordering::Relaxed)
}

/// Explorer's taskbars, one per screen, not our host window.
fn taskbars() -> Vec<isize> {
    let ours = crate::host::hwnd();
    let mut all: Vec<isize> = windows_of_class("Shell_TrayWnd").into_iter().filter(|&h| h != ours).collect();
    all.extend(windows_of_class("Shell_SecondaryTrayWnd"));
    all
}

/// Hide the taskbars, noting first how they were, and have the guard watch.
pub fn hide() {
    if !taskbar::hide("Apron", crate::host::explorer_tray()) {
        return;
    }
    HIDING.store(true, Ordering::Relaxed);
    rehide();
}

/// Hide any taskbar Explorer has shown again. Quick: it never waits on Explorer, so the host's
/// beat can call it.
pub fn rehide() {
    if !hiding() {
        return;
    }
    for t in taskbars() {
        if unsafe { IsWindowVisible(t) } != 0 {
            unsafe { ShowWindowAsync(t, SW_HIDE) };
        }
    }
}

/// Auto-hide set back by hand: set it again. Once a second, off the host's thread, since this one
/// waits on Explorer.
pub fn keep_autohide() {
    if hiding() {
        taskbar::keep_hidden(crate::host::explorer_tray());
    }
}

/// For `--restore-taskbar` (apron-guard.exe, the uninstallers): put the taskbar back only if an Apron
/// that hid it ended without doing so, as the state file it leaves says. Otherwise leave it be:
/// Lintel may be hiding it. (The uninstallers quit Apron first.)
pub fn restore_if_left() {
    if taskbar::left_hidden("Apron") {
        restore();
    }
}

/// Put the taskbars back as they were, if Apron hid them (now, or in a run that didn't get to).
pub fn restore() {
    HIDING.store(false, Ordering::Relaxed);
    give_back_work_area();
    taskbar::restore("Apron", crate::host::explorer_tray());
    for t in taskbars() {
        unsafe { ShowWindowAsync(t, SW_SHOWNA) };
    }
}

/// Keep `dock` (a dock's strip) out of its screen's work area, so maximized windows stop at the
/// dock as they did at the taskbar. Only moves the edge the dock is on, and only inwards, so
/// Lintel's strip at the top stays as Explorer keeps it. Once a second, off the host's thread:
/// changing it tells every window.
pub fn keep_work_area(dock: RECT, edge: u32) {
    if !hiding() {
        return;
    }
    let (screen, work) = screen_at(POINT { x: (dock.left + dock.right) / 2, y: (dock.top + dock.bottom) / 2 });
    let mut want = work;
    match edge {
        ABE_LEFT => want.left = want.left.max(dock.right),
        ABE_RIGHT => want.right = want.right.min(dock.left),
        _ => want.bottom = want.bottom.min(dock.top),
    }
    if want == work {
        return;
    }
    let mut w = WORK.lock().unwrap();
    let before = w.iter().find(|(s, _, _)| *s == screen).map_or(work, |(_, b, _)| *b);
    let mut set = want;
    if unsafe { SystemParametersInfoW(SPI_SETWORKAREA, 0, (&mut set as *mut RECT).cast(), SPIF_SENDCHANGE) } != 0 {
        w.retain(|(s, _, _)| *s != screen);
        w.push((screen, before, want));
    }
}

/// Undo `keep_work_area` on every screen, where the work area is still as Apron left it: on
/// quitting, or before the docks move. Explorer works it out again when the taskbar's state is
/// put back.
pub fn give_back_work_area() {
    let all = std::mem::take(&mut *WORK.lock().unwrap());
    for (_, before, ours) in all {
        let (_, work) = screen_at(POINT { x: (ours.left + ours.right) / 2, y: (ours.top + ours.bottom) / 2 });
        let mut back = given_back(work, before, ours);
        if back != work {
            unsafe { SystemParametersInfoW(SPI_SETWORKAREA, 0, (&mut back as *mut RECT).cast(), SPIF_SENDCHANGE) };
        }
    }
}

/// `work` with each edge Apron moved (from `before` to `ours`) put back, where it's still Apron's.
fn given_back(work: RECT, before: RECT, ours: RECT) -> RECT {
    let edge = |now: i32, b: i32, o: i32| if b != o && now == o { b } else { now };
    RECT {
        left: edge(work.left, before.left, ours.left),
        top: edge(work.top, before.top, ours.top),
        right: edge(work.right, before.right, ours.right),
        bottom: edge(work.bottom, before.bottom, ours.bottom),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_edges_apron_moved_go_back() {
        let r = |left, top, right, bottom| RECT { left, top, right, bottom };
        let before = r(0, 0, 2560, 1080);
        let ours = r(0, 0, 2560, 1016);
        // Lintel took the top meanwhile: that stays.
        assert_eq!(given_back(r(0, 30, 2560, 1016), before, ours), r(0, 30, 2560, 1080));
        // Someone else moved the bottom since: theirs now.
        assert_eq!(given_back(r(0, 0, 2560, 1000), before, ours), r(0, 0, 2560, 1000));
    }
}

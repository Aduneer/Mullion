//! Hiding Windows' own taskbar while Lintel stands in for it: the taskbar is set to auto-hide, as
//! its own settings can, and put back as it was when Lintel quits or the setting is turned off, or
//! by `lintel-guard.exe` if Lintel ends without doing it (`mullion_core::taskbar`, which Apron
//! uses too). Windows only auto-hides a taskbar at the bottom of the screen; elsewhere it ignores
//! the request.

use crate::ffi::{wide, FindWindowW, SHAppBarMessage, ABE_BOTTOM, APPBARDATA, RECT};
use mullion_core::taskbar;
pub use mullion_core::taskbar::RESTORE;

const ABM_GETTASKBARPOS: u32 = 0x05;

fn tray() -> isize {
    unsafe { FindWindowW(wide("Shell_TrayWnd").as_ptr(), std::ptr::null()) }
}

/// Whether Windows will auto-hide the taskbar where it is: only at the bottom.
pub fn can_hide() -> bool {
    let mut d = APPBARDATA { cbSize: std::mem::size_of::<APPBARDATA>() as u32, hWnd: tray(), uCallbackMessage: 0, uEdge: 0, rc: RECT::default(), lParam: 0 };
    unsafe { SHAppBarMessage(ABM_GETTASKBARPOS, &mut d) != 0 && d.uEdge == ABE_BOTTOM }
}

/// Hide the taskbar (or, with `hide` false, put it back as it was).
pub fn apply(hide: bool) {
    if hide {
        taskbar::hide("Lintel", tray());
    } else {
        restore();
    }
}

/// Put the taskbar back as it was before Lintel hid it, if it did.
pub fn restore() {
    taskbar::restore("Lintel", tray());
}

/// For `--restore-taskbar` (lintel-guard.exe, the uninstallers): only if a Lintel that hid it ended
/// without putting it back.
pub fn restore_if_left() {
    if taskbar::left_hidden("Lintel") {
        restore();
    }
}

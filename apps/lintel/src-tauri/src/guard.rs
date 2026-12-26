// No console window in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! lintel-guard.exe: started by Lintel when it hides the taskbar, with Lintel's process id and exe. It
//! waits for that Lintel to end, and if it ended without putting the taskbar back (it crashed, or
//! was ended from Task Manager), has `lintel.exe --restore-taskbar` do it. It's a separate exe with
//! its own name so that ending every lintel.exe doesn't end it too; it does nothing else.

fn main() {
    mullion_core::taskbar::watch("Lintel");
}

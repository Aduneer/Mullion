//! Who opened it? Windows doesn't say who changed a value, so this asks what's in front: a person
//! turning a nag on again does it in Settings, Folder Options or the Registry Editor.

use mullion_core::ffi;

/// The exe's name, in lower case, of the program a window belongs to.
fn exe(hwnd: isize) -> String {
    let mut pid = 0;
    unsafe { ffi::GetWindowThreadProcessId(hwnd, &mut pid) };
    ffi::image_path(pid).and_then(|p| p.rsplit('\\').next().map(str::to_lowercase)).unwrap_or_default()
}

unsafe extern "system" fn is_settings(hwnd: isize, found: isize) -> i32 {
    if exe(hwnd) != "systemsettings.exe" {
        return 1;
    }
    unsafe { *(found as *mut bool) = true };
    0
}

pub fn person_in_settings() -> bool {
    let hwnd = unsafe { ffi::GetForegroundWindow() };
    match exe(hwnd).as_str() {
        "systemsettings.exe" | "regedit.exe" => true,
        // Settings' window belongs to a host, with Settings' own window inside it.
        "applicationframehost.exe" => {
            let mut found = false;
            unsafe { ffi::EnumChildWindows(hwnd, is_settings, &mut found as *mut bool as isize) };
            found
        }
        // Folder Options is a dialog.
        "explorer.exe" | "rundll32.exe" => {
            let mut class = [0u16; 32];
            unsafe { ffi::GetClassNameW(hwnd, class.as_mut_ptr(), class.len() as i32) };
            ffi::from_wide(&class) == "#32770"
        }
        _ => false,
    }
}

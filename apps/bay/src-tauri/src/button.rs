//! The overview from a mouse button: the back or forward button on the side of many mice. Bay
//! listens with Raw Input (`RIDEV_INPUTSINK`, so it hears the mouse whatever's in front), as Mitre
//! does, and never with a hook: it can only hear the button, not keep it from the app in front,
//! which gets it too (a browser goes back a page). With no button chosen, Bay doesn't listen to
//! the mouse at all.
//!
//! All of it is on a thread of its own, with a window of its own that's never shown.
#![allow(non_snake_case, clippy::upper_case_acronyms)]

use mullion_core::ffi::{wide, DispatchMessageW, GetMessageW, PostMessageW, MSG};
use std::ffi::c_void;
use std::sync::atomic::{AtomicIsize, AtomicU16, Ordering};

/// The buttons Bay offers, by name: "" for none.
pub const BUTTONS: &[&str] = &["", "back", "forward"];

// RAWMOUSE's usButtonFlags: the side buttons going down.
const BUTTON_4_DOWN: u16 = 0x0040;
const BUTTON_5_DOWN: u16 = 0x0100;

const WM_INPUT: u32 = 0x00FF;
const WM_APP: u32 = 0x8000;
/// Ours: the button chosen changed, so listen to the mouse or stop.
const WM_CHANGED: u32 = WM_APP + 7;
const RIDEV_INPUTSINK: u32 = 0x0000_0100;
const RIDEV_REMOVE: u32 = 0x0000_0001;
const RID_INPUT: u32 = 0x1000_0003;
const RIM_TYPEMOUSE: u32 = 0;
const WS_POPUP: u32 = 0x8000_0000;
const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;

type WNDPROC = unsafe extern "system" fn(isize, u32, usize, isize) -> isize;

#[repr(C)]
struct WNDCLASSW {
    style: u32,
    lpfnWndProc: WNDPROC,
    cbClsExtra: i32,
    cbWndExtra: i32,
    hInstance: isize,
    hIcon: isize,
    hCursor: isize,
    hbrBackground: isize,
    lpszMenuName: *const u16,
    lpszClassName: *const u16,
}

#[repr(C)]
struct RAWINPUTDEVICE {
    usUsagePage: u16,
    usUsage: u16,
    dwFlags: u32,
    hwndTarget: isize,
}

/// RAWINPUTHEADER and the start of RAWMOUSE, as far as the button flags.
#[repr(C)]
#[derive(Default)]
struct RawMouse {
    kind: u32,
    size: u32,
    device: isize,
    wparam: usize,
    flags: u16,
    _pad: u16,
    button_flags: u16,
    button_data: u16,
    raw_buttons: u32,
    x: i32,
    y: i32,
    extra: u32,
}

#[link(name = "user32", kind = "raw-dylib")]
extern "system" {
    fn RegisterClassW(class: *const WNDCLASSW) -> u16;
    fn CreateWindowExW(ex: u32, class: *const u16, name: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: isize, menu: isize, instance: isize, param: *mut c_void) -> isize;
    fn DefWindowProcW(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> isize;
    fn RegisterRawInputDevices(devices: *const RAWINPUTDEVICE, count: u32, size: u32) -> i32;
    fn GetRawInputData(input: isize, command: u32, data: *mut c_void, size: *mut u32, header: u32) -> u32;
}

#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> isize;
}

static WINDOW: AtomicIsize = AtomicIsize::new(0);
/// The flag of the button chosen (`BUTTON_4_DOWN`, `BUTTON_5_DOWN`), or 0 for none.
static WANTED: AtomicU16 = AtomicU16::new(0);
static PRESSED: std::sync::OnceLock<Box<dyn Fn() + Send + Sync>> = std::sync::OnceLock::new();

fn flag(name: &str) -> u16 {
    match name {
        "back" => BUTTON_4_DOWN,
        "forward" => BUTTON_5_DOWN,
        _ => 0,
    }
}

/// Start listening for `button` ("" for none), calling `pressed` (from this module's thread) each
/// time it goes down.
pub fn start(button: &str, pressed: impl Fn() + Send + Sync + 'static) {
    let _ = PRESSED.set(Box::new(pressed));
    WANTED.store(flag(button), Ordering::Relaxed);
    let _ = std::thread::Builder::new().name("button".into()).spawn(run);
}

/// The button chosen changed.
pub fn set(button: &str) {
    WANTED.store(flag(button), Ordering::Relaxed);
    let hwnd = WINDOW.load(Ordering::Relaxed);
    if hwnd != 0 {
        unsafe { PostMessageW(hwnd, WM_CHANGED, 0, 0) };
    }
}

fn run() {
    unsafe {
        let instance = GetModuleHandleW(std::ptr::null());
        let class = wide("BayButton");
        let wc = WNDCLASSW {
            style: 0,
            lpfnWndProc: wndproc,
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: instance,
            hIcon: 0,
            hCursor: 0,
            hbrBackground: 0,
            lpszMenuName: std::ptr::null(),
            lpszClassName: class.as_ptr(),
        };
        RegisterClassW(&wc);
        let hwnd = CreateWindowExW(WS_EX_TOOLWINDOW, class.as_ptr(), class.as_ptr(), WS_POPUP, 0, 0, 0, 0, 0, 0, instance, std::ptr::null_mut());
        if hwnd == 0 {
            eprintln!("Bay can't make the mouse button's window: {}", std::io::Error::last_os_error());
            return;
        }
        WINDOW.store(hwnd, Ordering::Relaxed);
        listen(hwnd);
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            DispatchMessageW(&msg);
        }
    }
}

/// Hear the mouse while a button is chosen, and not at all otherwise.
fn listen(hwnd: isize) {
    let on = WANTED.load(Ordering::Relaxed) != 0;
    let dev = RAWINPUTDEVICE { usUsagePage: 0x01, usUsage: 0x02, dwFlags: if on { RIDEV_INPUTSINK } else { RIDEV_REMOVE }, hwndTarget: if on { hwnd } else { 0 } };
    if unsafe { RegisterRawInputDevices(&dev, 1, std::mem::size_of::<RAWINPUTDEVICE>() as u32) } == 0 && on {
        eprintln!("Bay can't hear the mouse: {}", std::io::Error::last_os_error());
    }
}

unsafe extern "system" fn wndproc(hwnd: isize, msg: u32, w: usize, l: isize) -> isize {
    match msg {
        WM_CHANGED => listen(hwnd),
        WM_INPUT => {
            let mut data = RawMouse::default();
            let mut size = std::mem::size_of::<RawMouse>() as u32;
            let header = (std::mem::size_of::<u32>() * 2 + std::mem::size_of::<isize>() + std::mem::size_of::<usize>()) as u32;
            let read = GetRawInputData(l, RID_INPUT, (&mut data as *mut RawMouse).cast(), &mut size, header);
            let wanted = WANTED.load(Ordering::Relaxed);
            if read != u32::MAX && data.kind == RIM_TYPEMOUSE && wanted != 0 && data.button_flags & wanted != 0 {
                if let Some(f) = PRESSED.get() {
                    f();
                }
            }
        }
        _ => {}
    }
    // DefWindowProc frees each WM_INPUT's data.
    DefWindowProcW(hwnd, msg, w, l)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buttons_have_their_flags() {
        assert_eq!(BUTTONS.iter().map(|b| flag(b)).collect::<Vec<_>>(), [0, BUTTON_4_DOWN, BUTTON_5_DOWN]);
        // RAWINPUTHEADER is 24 bytes on 64-bit Windows, and the button flags follow RAWMOUSE's
        // usFlags and its padding.
        assert_eq!(std::mem::offset_of!(RawMouse, button_flags), 28);
    }
}

//! Where the docks are, and when they show. There's one, on the screen the settings name (it has
//! the notification area's icons), or with **Every screen** one more on each of the others. In the
//! taskbar's place each is an app bar on its screen, as the taskbar is: it claims its strip along
//! the edge, so maximized windows stop at it. Floating (auto-hide), it claims nothing: it sits at
//! the edge of its screen's work area (above the taskbar, if Apron keeps it), hidden until the
//! pointer reaches that edge, and goes again when the pointer leaves it. Either way it gets out of
//! the way of a full-screen video or game on its screen.
//!
//! The app bars are set up and moved on the main thread, which owns the docks' windows; the beat
//! (from the host's thread) and the pointer's watch only show or hide them, without waiting. The
//! table of docks is only locked to read or change it, never across a call to the shell, which
//! may tell another dock something on the way.

use crate::ffi::*;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

/// The message the shell sends the app bar its notifications with.
const CALLBACK: u32 = WM_APP + 1;
/// Ours, to place the dock again once the window has finished with a display or DPI change.
const REPLACE: u32 = WM_APP + 2;
const SETTLE: usize = 0x5349;
const SUBCLASS_ID: usize = 0x5349_4c4c; // "APRON"
/// Floating: how far above the taskbar (or in from a side) the shelf sits, at 100%.
const GAP: i32 = 6;
/// Floating: how long the pointer rests at the edge before the dock comes, and how long it's
/// away from the dock before it goes.
const REVEAL_AFTER: Duration = Duration::from_millis(90);
const CONCEAL_AFTER: Duration = Duration::from_millis(450);
/// The ends of the edge are Mitre's corners, which shouldn't bring the dock too.
const CORNER: i32 = 12;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub edge: u32,
    /// How far it reaches into the screen at 100%.
    pub thickness: u32,
    pub float: bool,
}

/// One dock, on one screen.
#[derive(Clone, Debug)]
struct Dock {
    hwnd: isize,
    /// Its screen, as Windows names it; empty for the main dock, which is on the screen the
    /// settings name (`ffi::screen`).
    device: String,
    registered: bool,
    /// The shelf's size the page last gave, in physical pixels: floating, the window is just that.
    shelf: (i32, i32),
    full_screen: bool,
    revealed: bool,
}

static DOCKS: Mutex<Vec<Dock>> = Mutex::new(Vec::new());
static LAYOUT: Mutex<Layout> = Mutex::new(Layout { edge: ABE_BOTTOM, thickness: 66, float: false });
/// A menu of a dock's is open: the docks stay while it is.
pub static MENU_OPEN: AtomicBool = AtomicBool::new(false);
static ON_SLIDE: OnceLock<Box<dyn Fn(isize, bool) + Send + Sync>> = OnceLock::new();
static ON_SCREENS: OnceLock<Box<dyn Fn() + Send + Sync>> = OnceLock::new();

/// What to call when a floating dock (by its window) comes (true) or goes (false), for its page
/// to slide it.
pub fn on_slide(f: impl Fn(isize, bool) + Send + Sync + 'static) {
    let _ = ON_SLIDE.set(Box::new(f));
}

/// What to call when the screens changed (one plugged in or out, or moved), so there's a dock on
/// each that wants one.
pub fn on_screens(f: impl Fn() + Send + Sync + 'static) {
    let _ = ON_SCREENS.set(Box::new(f));
}

pub fn edge(name: &str) -> u32 {
    match name {
        "left" => ABE_LEFT,
        "right" => ABE_RIGHT,
        _ => ABE_BOTTOM,
    }
}

pub fn layout() -> Layout {
    *LAYOUT.lock().unwrap()
}

fn dock(hwnd: isize) -> Option<Dock> {
    DOCKS.lock().unwrap().iter().find(|d| d.hwnd == hwnd).cloned()
}

fn change(hwnd: isize, f: impl FnOnce(&mut Dock)) {
    if let Some(d) = DOCKS.lock().unwrap().iter_mut().find(|d| d.hwnd == hwnd) {
        f(d);
    }
}

/// Every dock's window, the main one first.
pub fn all() -> Vec<isize> {
    DOCKS.lock().unwrap().iter().map(|d| d.hwnd).collect()
}

/// The docks on screens of their own (not the main one), by window and screen.
pub fn extras() -> Vec<(isize, String)> {
    DOCKS.lock().unwrap().iter().filter(|d| !d.device.is_empty()).map(|d| (d.hwnd, d.device.clone())).collect()
}

/// A dock's window, on the main thread, once: `device` is its screen, or empty for the main dock.
pub fn init(hwnd: isize, device: &str) {
    {
        let mut docks = DOCKS.lock().unwrap();
        if docks.iter().any(|d| d.hwnd == hwnd) {
            return;
        }
        let d = Dock { hwnd, device: device.to_string(), registered: false, shelf: (0, 0), full_screen: false, revealed: false };
        if device.is_empty() {
            docks.insert(0, d);
        } else {
            docks.push(d);
        }
    }
    unsafe { SetWindowSubclass(hwnd, proc_, SUBCLASS_ID, 0) };
}

/// A dock whose screen has gone, or that's no longer wanted: its strip goes back, and it's
/// forgotten. Main thread, before its window goes.
pub fn remove(hwnd: isize) {
    unregister(hwnd);
    DOCKS.lock().unwrap().retain(|d| d.hwnd != hwnd);
    unsafe { RemoveWindowSubclass(hwnd, proc_, SUBCLASS_ID) };
}

/// A dock's screen: its rectangle and work area. None for one whose screen has just gone.
fn screen_of(hwnd: isize) -> Option<(RECT, RECT)> {
    let d = dock(hwnd)?;
    if d.device.is_empty() {
        return Some(screen());
    }
    screens().into_iter().find(|s| s.device == d.device).map(|s| (s.rect, s.work))
}

/// The screen a dock is on, as Windows has it (HMONITOR), to tell which windows are on it.
pub fn monitor(hwnd: isize) -> u64 {
    unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) as u64 }
}

/// Put every dock where `layout` says. Main thread.
pub fn apply(layout: Layout) {
    let was = std::mem::replace(&mut *LAYOUT.lock().unwrap(), layout);
    for hwnd in all() {
        apply_to(hwnd, was);
    }
}

/// Put one dock where the layout says, as one just made: `was` is the layout it had. Main thread.
pub fn apply_to(hwnd: isize, was: Layout) {
    let layout = layout();
    if layout.float {
        unregister(hwnd);
        change(hwnd, |d| d.revealed = false);
        place_floating(hwnd);
    } else {
        if was.edge != layout.edge {
            unregister(hwnd);
        }
        register(hwnd);
        place(hwnd);
        change(hwnd, |d| d.revealed = true);
    }
    update(hwnd);
}

/// A dock just made: put it where the others are. Main thread.
pub fn place_new(hwnd: isize) {
    apply_to(hwnd, layout());
}

/// Explorer started again and forgot every app bar: claim the strips again. Main thread.
pub fn register_again() {
    if !layout().float {
        for hwnd in all() {
            unregister(hwnd);
            register(hwnd);
            place(hwnd);
        }
    }
}

fn data(hwnd: isize, edge: u32) -> APPBARDATA {
    APPBARDATA { cbSize: std::mem::size_of::<APPBARDATA>() as u32, hWnd: hwnd, uCallbackMessage: 0, uEdge: edge, rc: RECT::default(), lParam: 0 }
}

fn registered(hwnd: isize) -> bool {
    dock(hwnd).is_some_and(|d| d.registered)
}

fn register(hwnd: isize) {
    let Some(d) = dock(hwnd) else { return };
    if d.registered {
        return;
    }
    change(hwnd, |d| d.registered = true);
    let mut abd = data(hwnd, layout().edge);
    abd.uCallbackMessage = CALLBACK;
    unsafe { SHAppBarMessage(ABM_NEW, &mut abd) };
}

/// Give a dock's strip back. Main thread.
fn unregister(hwnd: isize) {
    if registered(hwnd) {
        change(hwnd, |d| d.registered = false);
        unsafe { SHAppBarMessage(ABM_REMOVE, &mut data(hwnd, layout().edge)) };
    }
}

/// Give every strip back. Main thread; also on quit.
pub fn unregister_all() {
    for hwnd in all() {
        unregister(hwnd);
    }
}

fn depth(hwnd: isize, at_100: u32) -> i32 {
    let dpi = unsafe { GetDpiForWindow(hwnd) }.max(96);
    (at_100 * dpi).div_ceil(96) as i32
}

/// The `depth` pixels of `area` along `edge`.
pub fn strip(area: RECT, edge: u32, depth: i32) -> RECT {
    match edge {
        ABE_LEFT => RECT { right: area.left + depth, ..area },
        ABE_RIGHT => RECT { left: area.right - depth, ..area },
        _ => RECT { top: area.bottom - depth, ..area },
    }
}

/// In the taskbar's place: ask the shell for the strip and move the dock into it.
fn place(hwnd: isize) {
    let l = layout();
    if l.float {
        return;
    }
    let Some((screen, _)) = screen_of(hwnd) else { return };
    let depth = depth(hwnd, l.thickness);
    let mut abd = data(hwnd, l.edge);
    abd.rc = strip(screen, l.edge, depth);
    unsafe {
        // Lintel on the same edge, say, may push us inwards; the shell adjusts rc.
        SHAppBarMessage(ABM_QUERYPOS, &mut abd);
        abd.rc = strip(abd.rc, l.edge, depth);
        SHAppBarMessage(ABM_SETPOS, &mut abd);
        let rc = abd.rc;
        SetWindowPos(hwnd, HWND_TOPMOST, rc.left, rc.top, rc.right - rc.left, rc.bottom - rc.top, SWP_NOACTIVATE);
    }
}

/// Floating: just the shelf, centred along the edge of its screen's work area, which a kept
/// taskbar keeps out of (a hidden one, auto-hiding, doesn't).
fn place_floating(hwnd: isize) {
    let l = layout();
    if !l.float {
        return;
    }
    let (Some(d), Some((_, work))) = (dock(hwnd), screen_of(hwnd)) else { return };
    let gap = depth(hwnd, GAP as u32);
    let (w, h) = (d.shelf.0.max(1), d.shelf.1.max(1));
    let (x, y) = floating_spot(work, l.edge, w, h, gap);
    unsafe { SetWindowPos(hwnd, HWND_TOPMOST, x, y, w, h, SWP_NOACTIVATE | 0x4000) }; // SWP_ASYNCWINDOWPOS
}

/// Where a floating shelf of `w` by `h` goes: centred along `edge` of `work`, `gap` in from it.
fn floating_spot(work: RECT, edge: u32, w: i32, h: i32, gap: i32) -> (i32, i32) {
    let cx = (work.left + work.right - w) / 2;
    let cy = (work.top + work.bottom - h) / 2;
    match edge {
        ABE_LEFT => (work.left + gap, cy),
        ABE_RIGHT => (work.right - gap - w, cy),
        _ => (cx, work.bottom - gap - h),
    }
}

/// A dock's page says its shelf is this size now (physical pixels).
pub fn shelf(hwnd: isize, w: i32, h: i32) {
    let mut changed = false;
    change(hwnd, |d| changed = std::mem::replace(&mut d.shelf, (w, h)) != (w, h));
    if changed && layout().float {
        place_floating(hwnd);
    }
}

/// A dock's rectangle on screen.
pub fn rect(hwnd: isize) -> Option<RECT> {
    let mut rc = RECT::default();
    (hwnd != 0 && unsafe { GetWindowRect(hwnd, &mut rc) } != 0).then_some(rc)
}

/// Show or hide a dock as things stand: not over a full-screen app on its screen, and,
/// floating, only once the pointer has called it. Never waits.
fn update(hwnd: isize) {
    let Some(d) = dock(hwnd) else { return };
    let want = !d.full_screen && (!layout().float || d.revealed);
    let shown = unsafe { IsWindowVisible(hwnd) } != 0;
    if want && !shown {
        unsafe {
            ShowWindowAsync(hwnd, SW_SHOWNOACTIVATE);
            SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | 0x4000);
        }
    } else if !want && shown {
        unsafe { ShowWindowAsync(hwnd, SW_HIDE) };
    }
}

/// The host's beat: a full-screen app or game on a dock's screen hides that dock until it's gone.
pub fn beat() {
    for hwnd in all() {
        let full = full_screen(hwnd);
        let mut was = full;
        change(hwnd, |d| was = std::mem::replace(&mut d.full_screen, full));
        if was != full {
            update(hwnd);
        }
    }
}

fn full_screen(hwnd: isize) -> bool {
    unsafe {
        let fg = GetForegroundWindow();
        if fg == 0 || all().contains(&fg) {
            return false;
        }
        if image_path(pid_of(fg)).is_some_and(|p| ours(&p)) {
            return false;
        }
        let Some((screen, _)) = screen_of(hwnd) else { return false };
        if MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST) != MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) {
            return false;
        }
        let style = GetWindowLongW(fg, GWL_STYLE) as u32;
        let mut wr = RECT::default();
        GetWindowRect(fg, &mut wr);
        // A window with a title bar isn't full screen even if it covers the screen: with the
        // taskbar hidden, a maximized one does.
        style & WS_CAPTION != WS_CAPTION && wr.left <= screen.left && wr.top <= screen.top && wr.right >= screen.right && wr.bottom >= screen.bottom
    }
}

/// The windows of these programs are never a full-screen app: Explorer's (the desktop, Start)
/// and the suite's own (Bay's overview), as Mitre has it.
fn ours(exe: &str) -> bool {
    let name = exe.rsplit(['\\', '/']).next().unwrap_or(exe).to_lowercase();
    let name = name.trim_end_matches(".exe");
    name == "explorer" || name == "mullion" || mullion_core::suite::APPS.iter().any(|a| a.exe == name)
}

/// Floating: watch the pointer, ten times a second, from a thread of its own; only while
/// floating, and it does nothing else. Each dock comes from its own screen's edge.
pub fn watch_pointer() {
    let _ = std::thread::Builder::new().name("pointer".into()).spawn(|| {
        let mut at_edge: HashMap<isize, Instant> = HashMap::new();
        let mut away: HashMap<isize, Instant> = HashMap::new();
        loop {
            std::thread::sleep(Duration::from_millis(100));
            let l = layout();
            let docks: Vec<Dock> = DOCKS.lock().unwrap().clone();
            at_edge.retain(|h, _| docks.iter().any(|d| d.hwnd == *h));
            away.retain(|h, _| docks.iter().any(|d| d.hwnd == *h));
            if !l.float || docks.is_empty() {
                at_edge.clear();
                away.clear();
                continue;
            }
            let mut pt = POINT::default();
            if unsafe { GetCursorPos(&mut pt) } == 0 {
                continue;
            }
            for d in docks {
                let Some((screen, _)) = screen_of(d.hwnd) else { continue };
                if !d.revealed {
                    if d.full_screen || !touches_edge(screen, l.edge, pt) {
                        at_edge.remove(&d.hwnd);
                        continue;
                    }
                    let since = *at_edge.entry(d.hwnd).or_insert_with(Instant::now);
                    if since.elapsed() >= REVEAL_AFTER {
                        at_edge.remove(&d.hwnd);
                        slide(d.hwnd, true);
                    }
                } else {
                    let near = rect(d.hwnd).is_some_and(|r| near_dock(r, screen, l.edge, pt));
                    if near || MENU_OPEN.load(Ordering::Relaxed) {
                        away.remove(&d.hwnd);
                        continue;
                    }
                    let since = *away.entry(d.hwnd).or_insert_with(Instant::now);
                    if since.elapsed() >= CONCEAL_AFTER {
                        away.remove(&d.hwnd);
                        slide(d.hwnd, false);
                    }
                }
            }
        }
    });
}

/// The pointer is pushed against the edge, away from its corners.
fn touches_edge(screen: RECT, edge: u32, pt: POINT) -> bool {
    let along_x = pt.x >= screen.left + CORNER && pt.x < screen.right - CORNER;
    let along_y = pt.y >= screen.top + CORNER && pt.y < screen.bottom - CORNER;
    match edge {
        ABE_LEFT => pt.x <= screen.left && pt.x > screen.left - 2 && along_y,
        ABE_RIGHT => pt.x >= screen.right - 1 && pt.x < screen.right + 1 && along_y,
        _ => pt.y >= screen.bottom - 1 && pt.y < screen.bottom + 1 && along_x,
    }
}

/// The pointer is on the dock, or between it and the edge (over the taskbar, on its way up).
fn near_dock(dock: RECT, screen: RECT, edge: u32, pt: POINT) -> bool {
    let m = 14;
    let r = match edge {
        ABE_LEFT => RECT { left: screen.left, top: dock.top - m, right: dock.right + m, bottom: dock.bottom + m },
        ABE_RIGHT => RECT { left: dock.left - m, top: dock.top - m, right: screen.right, bottom: dock.bottom + m },
        _ => RECT { left: dock.left - m, top: dock.top - m, right: dock.right + m, bottom: screen.bottom },
    };
    pt.x >= r.left && pt.x < r.right && pt.y >= r.top && pt.y < r.bottom
}

/// Floating: bring a dock (its page slides it in), or send it away (the page slides it out,
/// then the window hides).
fn slide(hwnd: isize, show: bool) {
    change(hwnd, |d| d.revealed = show);
    if let Some(f) = ON_SLIDE.get() {
        f(hwnd, show);
    }
    if show {
        place_floating(hwnd);
        update(hwnd);
    } else {
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(180));
            if dock(hwnd).is_some_and(|d| !d.revealed) {
                update(hwnd);
            }
        });
    }
}

unsafe extern "system" fn settled(hwnd: isize, _msg: u32, id: usize, _time: u32) {
    KillTimer(hwnd, id);
    place(hwnd);
}

unsafe extern "system" fn proc_(hwnd: isize, msg: u32, wparam: usize, lparam: isize, _id: usize, _data: usize) -> isize {
    match msg {
        CALLBACK if wparam == ABN_POSCHANGED => {
            place(hwnd);
            // While the taskbar hides or shows, the shell can answer with where things were.
            SetTimer(hwnd, SETTLE, 400, settled);
        }
        REPLACE => {
            place(hwnd);
            place_floating(hwnd);
            if let Some(f) = ON_SCREENS.get() {
                f();
            }
        }
        WM_DISPLAYCHANGE | WM_DPICHANGED => {
            let r = DefSubclassProc(hwnd, msg, wparam, lparam);
            PostMessageW(hwnd, REPLACE, 0, 0);
            return r;
        }
        // The shell asks app bars to pass these on, so it can keep their z-order right.
        WM_ACTIVATE if registered(hwnd) => {
            SHAppBarMessage(ABM_ACTIVATE, &mut data(hwnd, layout().edge));
        }
        WM_WINDOWPOSCHANGED if registered(hwnd) => {
            SHAppBarMessage(ABM_WINDOWPOSCHANGED, &mut data(hwnd, layout().edge));
        }
        WM_NCDESTROY => {
            unregister(hwnd);
            DOCKS.lock().unwrap().retain(|d| d.hwnd != hwnd);
            RemoveWindowSubclass(hwnd, proc_, SUBCLASS_ID);
        }
        _ => {}
    }
    DefSubclassProc(hwnd, msg, wparam, lparam)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: RECT = RECT { left: 0, top: 0, right: 2560, bottom: 1080 };

    #[test]
    fn the_strip_is_along_the_edge() {
        assert_eq!(strip(SCREEN, ABE_BOTTOM, 66), RECT { top: 1014, ..SCREEN });
        assert_eq!(strip(SCREEN, ABE_LEFT, 66), RECT { right: 66, ..SCREEN });
        assert_eq!(strip(SCREEN, ABE_RIGHT, 66), RECT { left: 2494, ..SCREEN });
        assert_eq!([edge("bottom"), edge("left"), edge("right"), edge("top")], [ABE_BOTTOM, ABE_LEFT, ABE_RIGHT, ABE_BOTTOM]);
    }

    #[test]
    fn floating_sits_above_the_taskbar_centred() {
        let work = RECT { bottom: 1032, ..SCREEN };
        assert_eq!(floating_spot(work, ABE_BOTTOM, 600, 60, 6), (980, 966));
        assert_eq!(floating_spot(work, ABE_LEFT, 60, 400, 6), (6, 316));
        assert_eq!(floating_spot(work, ABE_RIGHT, 60, 400, 6), (2494, 316));
    }

    #[test]
    fn the_pointer_calls_it_from_the_edge_not_the_corners() {
        let p = |x, y| POINT { x, y };
        assert!(touches_edge(SCREEN, ABE_BOTTOM, p(1200, 1079)));
        assert!(!touches_edge(SCREEN, ABE_BOTTOM, p(1200, 1070)));
        assert!(!touches_edge(SCREEN, ABE_BOTTOM, p(3, 1079)));
        assert!(!touches_edge(SCREEN, ABE_BOTTOM, p(2555, 1079)));
        assert!(touches_edge(SCREEN, ABE_LEFT, p(0, 500)));
        assert!(touches_edge(SCREEN, ABE_RIGHT, p(2559, 500)));
        // A screen to the right, its bottom lower: its pointer doesn't call this screen's dock.
        let right = RECT { left: 2560, top: 0, right: 4480, bottom: 1200 };
        assert!(touches_edge(right, ABE_BOTTOM, p(3000, 1199)));
        assert!(!touches_edge(SCREEN, ABE_BOTTOM, p(2000, 1199)));
        assert!(!touches_edge(right, ABE_LEFT, p(100, 500)));
        let dock = RECT { left: 980, top: 966, right: 1580, bottom: 1026 };
        assert!(near_dock(dock, SCREEN, ABE_BOTTOM, p(1000, 1060)));
        assert!(near_dock(dock, SCREEN, ABE_BOTTOM, p(1000, 960)));
        assert!(!near_dock(dock, SCREEN, ABE_BOTTOM, p(1000, 900)));
        assert!(!near_dock(dock, SCREEN, ABE_BOTTOM, p(500, 1060)));
    }

    #[test]
    fn explorer_and_the_suite_are_never_full_screen() {
        assert!(ours(r"C:\Windows\explorer.exe"));
        assert!(ours(r"C:\Users\a\AppData\Local\Mullion\bay.exe"));
        assert!(!ours(r"C:\Program Files\Game\game.exe"));
    }
}

// No console window in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Shutter: closes Windows' nags and keeps them closed. Its window is a house, with a nag in each
//! lit window; closing one turns Windows' own switch for it off (`nags`, `reg`). It then waits in
//! the background (with a tray icon, or in Mullion's) for Windows to turn one back on, and closes
//! it again (`keeper`). Nothing is changed until the person closes something.

mod keeper;
mod nags;
mod reg;
mod settings;
mod who;

use keeper::Keeper;
use mullion_core::look;
use mullion_core::suite::{self, Ask};
use serde::Serialize;
use settings::Settings;
use std::sync::{Arc, Mutex};
use tauri::image::Image;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, RunEvent, State, WebviewUrl, WebviewWindow, WebviewWindowBuilder, Wry};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};

/// Its sign-in entry's flag: start without the window, which any other start opens.
const SIGN_IN: &str = "--sign-in";
/// For the uninstallers: put every nag back as it was, and end.
const PUT_BACK: &str = "--put-back";

type KeeperState = Arc<Mutex<Keeper>>;
struct SettingsState(Mutex<Settings>);
struct AutostartItem(CheckMenuItem<Wry>);

/// What the window shows.
#[derive(Serialize)]
struct Hello {
    nags: Vec<keeper::Row>,
    log: Vec<keeper::Entry>,
    look: Settings,
    /// Mullion's look for every app stands in for Shutter's own.
    shared_look: bool,
    autostart: bool,
    /// Mullion started Shutter, and has its tray icon and sign-in entry.
    mullion: bool,
    version: &'static str,
}

fn main() {
    if std::env::args().any(|a| a == PUT_BACK) {
        std::process::exit(put_back());
    }
    tauri::Builder::default()
        // Starting it again (from Start, say) opens its window. Mullion starts it again to ask
        // something of it (`mullion_core::suite`).
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            let from_mullion = suite::from_mullion(&args);
            if from_mullion {
                leave_to_mullion(app);
            }
            match suite::ask(&args) {
                Ask::Quit => app.exit(0),
                Ask::Show | Ask::Settings | Ask::Toggle => show(app),
                Ask::Look => changed(app),
                Ask::Nothing if !from_mullion => show(app),
                Ask::Nothing => {}
            }
        }))
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec![SIGN_IN])))
        .invoke_handler(tauri::generate_handler![hello, close, open, restore, set_look, set_autostart, ready])
        .setup(|app| {
            let args: Vec<String> = std::env::args().collect();
            // A --quit that gets this far found no Shutter running, so there's nothing to quit.
            if suite::ask(&args) == Ask::Quit {
                std::process::exit(0);
            }
            // Mullion's tray icon stands in for Shutter's when Mullion started it.
            let from_mullion = suite::from_mullion(&args);
            if from_mullion {
                leave_to_mullion(app.handle());
            } else {
                build_tray(app.handle())?;
            }

            let keeper: KeeperState = Arc::new(Mutex::new(Keeper::load()));
            app.manage(keeper.clone());
            app.manage(SettingsState(Mutex::new(Settings::load())));
            let handle = app.handle().clone();
            std::thread::spawn(move || keeper::keep_watch(keeper, || changed(&handle)));

            match suite::ask(&args) {
                Ask::Show | Ask::Settings | Ask::Toggle => show(app.handle()),
                _ if !from_mullion && !args.iter().any(|a| a == SIGN_IN) => show(app.handle()),
                _ => {}
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building Shutter")
        .run(|_app, event| {
            // Closing the window leaves Shutter watching.
            if let RunEvent::ExitRequested { code: None, api, .. } = event {
                api.prevent_exit();
            }
        });
}

/// The uninstallers ask the running Shutter to quit first, but don't wait for it: one still
/// watching would close everything again.
fn put_back() -> i32 {
    let me = std::process::id();
    if let Ok(exe) = std::env::current_exe() {
        for _ in 0..50 {
            if suite::running(&exe).iter().all(|&pid| pid == me) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    }
    Keeper::load().restore().is_err() as i32
}

/// Something the window shows is different now: a nag, or Mullion's look for every app.
fn changed(app: &AppHandle) {
    let _ = app.emit("changed", ());
}

// --- tray and window ---------------------------------------------------------------------

fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    let autostart_on = app.autolaunch().is_enabled().unwrap_or(false);
    let show_i = MenuItem::with_id(app, "show", "Open Shutter", true, None::<&str>)?;
    let autostart_i = CheckMenuItem::with_id(app, "autostart", "Start at sign-in", true, autostart_on, None::<&str>)?;
    let quit_i = MenuItem::with_id(app, "quit", "Quit Shutter (closed ones stay closed)", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show_i, &PredefinedMenuItem::separator(app)?, &autostart_i, &PredefinedMenuItem::separator(app)?, &quit_i])?;
    app.manage(AutostartItem(autostart_i));

    TrayIconBuilder::with_id("main")
        .icon(Image::from_bytes(include_bytes!("../icons/tray.png"))?)
        .tooltip("Shutter")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => show(app),
            "autostart" => {
                let on = !app.autolaunch().is_enabled().unwrap_or(false);
                let _ = set_autostart(app.clone(), on);
                changed(app);
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                show(tray.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}

/// Mullion started Shutter, or reached the one running: Mullion's tray icon and sign-in entry
/// stand in for Shutter's own, so there's one of each for the whole suite.
fn leave_to_mullion(app: &AppHandle) {
    let _ = app.remove_tray_by_id("main");
    let al = app.autolaunch();
    if al.is_enabled().unwrap_or(false) {
        let _ = al.disable();
    }
}

/// The window: made when it opens and dropped when it closes, so Shutter keeps no page at all
/// while it watches.
fn show(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        return;
    }
    // The page is drawn at 920 × 720: a little larger where there's room, and smaller where there
    // isn't.
    let k = app.primary_monitor().ok().flatten().map_or(1.0, |m| {
        let (area, scale) = (m.work_area().size, m.scale_factor());
        (area.width as f64 / scale / 960.0).min(area.height as f64 / scale / 750.0).min(1.15)
    });
    // Hidden until the page has drawn itself (`ready`), so it never flashes white.
    let _ = WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
        .title("Shutter")
        .inner_size((920.0 * k).round(), (720.0 * k).round())
        .center()
        .decorations(false)
        .shadow(true)
        .resizable(false)
        .maximizable(false)
        .visible(false)
        .build();
}

// --- the window's commands ---------------------------------------------------------------

#[tauri::command]
fn hello(app: AppHandle, keeper: State<KeeperState>, settings: State<SettingsState>) -> Hello {
    let keeper = keeper.lock().unwrap();
    Hello {
        nags: keeper.rows(),
        log: keeper.log().to_vec(),
        look: settings.0.lock().unwrap().shown(),
        shared_look: look::shared().is_some(),
        autostart: app.autolaunch().is_enabled().unwrap_or(false),
        mullion: suite::is_run_by_mullion(),
        version: env!("CARGO_PKG_VERSION"),
    }
}

#[tauri::command]
fn close(keeper: State<KeeperState>, id: String) -> Result<(), String> {
    keeper.lock().unwrap().close(&id)
}

#[tauri::command]
fn open(keeper: State<KeeperState>, id: String) -> Result<(), String> {
    keeper.lock().unwrap().open(&id)
}

/// Put everything back.
#[tauri::command]
fn restore(keeper: State<KeeperState>) -> Result<(), String> {
    keeper.lock().unwrap().restore()
}

/// Shutter's own look. The page doesn't offer it while Mullion's stands in for it.
#[tauri::command]
fn set_look(state: State<SettingsState>, look: Settings) -> Result<(), String> {
    let mut s = state.0.lock().unwrap();
    *s = look.clamp();
    s.save().map_err(|e| e.to_string())
}

#[tauri::command]
fn set_autostart(app: AppHandle, enabled: bool) -> Result<(), String> {
    let al = app.autolaunch();
    if enabled { al.enable() } else { al.disable() }.map_err(|e| e.to_string())?;
    if let Some(item) = app.try_state::<AutostartItem>() {
        let _ = item.0.set_checked(enabled);
    }
    Ok(())
}

/// The page has drawn itself: show its window.
#[tauri::command]
fn ready(window: WebviewWindow) {
    let _ = window.show();
    let _ = window.set_focus();
}

// No console window in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Mullion.exe: the suite as one app. It has the one tray icon, the one sign-in entry and the
//! settings window, and starts each app that's on with `--mullion`, so the apps leave those to
//! it (`mullion_core::suite`). Each app is still its own process, so one crashing or quitting
//! leaves the others running, and one that crashes is started again, once (`watch`).
//!
//! It keeps no WebView of its own while the settings window is closed: the tray menu is Windows'
//! own, and the window is made when it opens and dropped when it closes.
//!
//! It also checks once a day for a newer Mullion, and can install it (`updates`).

mod settings;
mod updates;

use mullion_core::look::Shared;
use mullion_core::suite::{self, Ask, APPS};
use base64::Engine;
use mullion_core::{ffi, look, net};
use serde::Serialize;
use settings::Settings;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::image::Image;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, RunEvent, State, WebviewUrl, WebviewWindow, WebviewWindowBuilder, Wry};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};

/// What the sign-in entry passes, so starting at sign-in doesn't open the settings.
const SIGN_IN: &str = "--sign-in";
/// Where "Get it" goes for an app that isn't installed.
const RELEASES: &str = "https://github.com/Aduneer/Mullion/releases/latest";

struct SettingsState(Mutex<Settings>);
struct UpdateState(Mutex<updates::Status>);

#[derive(Serialize)]
struct AppInfo {
    name: &'static str,
    about: &'static str,
    /// It has a window to open and settings of its own to show.
    shows: bool,
    installed: bool,
    on: bool,
    running: bool,
    /// As its exe's version info has it, when it's installed.
    version: Option<String>,
    /// Windows wouldn't start it (Smart App Control) the last time Mullion tried, and it isn't
    /// running.
    blocked: bool,
    /// An update brought it, and it hasn't been turned on yet.
    new: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    icon: Option<String>,
}

#[derive(Serialize)]
struct Hello {
    apps: Vec<AppInfo>,
    /// Mullion's own icon.
    icon: Option<String>,
    autostart: bool,
    /// Off until the welcome has been through, so the page shows it.
    welcomed: bool,
    check_updates: bool,
    updates: updates::Status,
    /// The look for every app, on or off.
    look: Shared,
    version: String,
    settings_path: String,
}

fn main() {
    net::user_agent(format!("Mullion/{}", env!("CARGO_PKG_VERSION")));
    tauri::Builder::default()
        // Starting it again opens the settings; `--quit` (from the installer) quits it and its apps.
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| match suite::ask(&args) {
            Ask::Quit => quit_all(app),
            _ if args.iter().any(|a| a == SIGN_IN) => {}
            _ if suite::to_get(&args).is_some() => get_asked(app, &args),
            _ => open_settings(app),
        }))
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec![SIGN_IN])))
        .invoke_handler(tauri::generate_handler![hello, apps, set_app, welcome, open_app, get_app, set_autostart, set_check_updates, set_look, check_updates, release_notes, open_page, update, ready, quit])
        .setup(|app| {
            let args: Vec<String> = std::env::args().collect();
            // A --quit that gets this far found no Mullion running, so there's nothing to quit.
            if suite::ask(&args) == Ask::Quit {
                std::process::exit(0);
            }
            let mut settings = Settings::load();
            // Apps an update just brought arrive off, before anything's started.
            if let Ok(list) = std::fs::read_to_string(settings::new_apps_path()) {
                settings.arrived(&list);
                let _ = settings.save();
                let _ = std::fs::remove_file(settings::new_apps_path());
            }
            // Someone new picks their apps in the welcome first; it starts them.
            let welcomed = settings.welcomed;
            app.manage(SettingsState(Mutex::new(settings.clone())));
            if welcomed {
                start_apps(app.handle(), &settings);
            }
            app.manage(UpdateState(Mutex::new(updates::Status { can_install: updates::installed_here(), ..Default::default() })));
            build_tray(app.handle())?;
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                std::thread::sleep(updates::FIRST_CHECK);
                loop {
                    // Someone new sees the switch in the welcome before anything goes online.
                    let s = handle.state::<SettingsState>().0.lock().unwrap().clone();
                    if s.check_updates && s.welcomed {
                        check_for_updates(&handle);
                    }
                    std::thread::sleep(updates::EVERY);
                }
            });
            if suite::to_get(&args).is_some() {
                get_asked(app.handle(), &args);
            } else if !welcomed || !args.iter().any(|a| a == SIGN_IN) {
                open_settings(app.handle());
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building Mullion")
        .run(|_app, event| {
            // Closing the settings window leaves Mullion in the tray; only "Quit Mullion" ends it.
            if let RunEvent::ExitRequested { code: None, api, .. } = event {
                api.prevent_exit();
            }
        });
}

// --- the apps --------------------------------------------------------------------------

fn app_named(name: &str) -> Result<&'static suite::App, String> {
    APPS.iter().find(|a| a.name == name).ok_or_else(|| format!("no app called {name}"))
}

fn list(settings: &Settings, with_icons: bool) -> Vec<AppInfo> {
    APPS.iter()
        .map(|a| {
            let exe = suite::find_app(a);
            let running = exe.as_ref().is_some_and(|e| !suite::running(e).is_empty());
            AppInfo {
                name: a.name,
                about: a.about,
                shows: a.shows,
                installed: exe.is_some(),
                on: settings.is_on(a.name),
                running,
                version: exe.as_ref().and_then(|e| ffi::file_version(&e.to_string_lossy())),
                blocked: !running && BLOCKED.lock().unwrap().contains(&a.name),
                new: settings.new.iter().any(|n| n == a.name),
                icon: exe.filter(|_| with_icons).and_then(|_| icon_of(a.name)),
            }
        })
        .collect()
}

/// An app's icon (or Mullion's own), as a data: URL. They're built in rather than asked of the
/// shell, whose icon cache can keep showing an exe's old icon after it's replaced.
fn icon_of(name: &str) -> Option<String> {
    let png: &[u8] = match name {
        "Mullion" => include_bytes!("../icons/128x128.png"),
        "Oriel" => include_bytes!("../../../oriel/src-tauri/icons/128x128.png"),
        "Lintel" => include_bytes!("../../../lintel/src-tauri/icons/128x128.png"),
        "Fanlight" => include_bytes!("../../../fanlight/src-tauri/icons/128x128.png"),
        "Bay" => include_bytes!("../../../bay/src-tauri/icons/128x128.png"),
        "Sash" => include_bytes!("../../../sash/src-tauri/icons/128x128.png"),
        "Mitre" => include_bytes!("../../../mitre/src-tauri/icons/128x128.png"),
        "Apron" => include_bytes!("../../../apron/src-tauri/icons/128x128.png"),
        "Shutter" => include_bytes!("../../../shutter/src-tauri/icons/128x128.png"),
        _ => return None,
    };
    Some(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(png)))
}

/// The apps Windows wouldn't start the last time Mullion tried, for their rows to say so.
static BLOCKED: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());

/// Start an app, or ask the running one something. When Windows won't run it (Smart App Control
/// stops unsigned programs it doesn't know yet), Mullion notes it and says so plainly, rather than
/// "An Application Control policy has blocked this file".
fn send(app: &AppHandle, a: &'static suite::App, exe: &std::path::Path, ask: Ask) -> Result<(), String> {
    // One that was running before Mullion, or that something else started, is Mullion's from here.
    let before = suite::running(exe);
    let sent = suite::start(exe, ask).map(|p| {
        for p in std::iter::once(p).chain(before.into_iter().filter_map(suite::Process::open)) {
            watch(app, a, p);
        }
    });
    let mut blocked = BLOCKED.lock().unwrap();
    blocked.retain(|n| *n != a.name);
    match sent {
        Ok(()) => Ok(()),
        // ERROR_SYSTEM_INTEGRITY_POLICY_VIOLATION, and ERROR_ACCESS_DISABLED_BY_POLICY.
        Err(e) if matches!(e.raw_os_error(), Some(4551 | 1260)) => {
            blocked.push(a.name);
            Err(format!("Windows’ Smart App Control blocked {}, as it isn’t signed yet", a.name))
        }
        Err(e) => Err(e.to_string()),
    }
}

/// The processes being watched, by id.
static WATCHED: Mutex<Vec<u32>> = Mutex::new(Vec::new());
/// Mullion is quitting its apps, and then itself.
static QUITTING: AtomicBool = AtomicBool::new(false);
/// When Mullion last started each app again. One that crashes again this soon is left stopped, for
/// its row's Start, rather than crashing over and over.
static AGAIN: Mutex<Vec<(&'static str, Instant)>> = Mutex::new(Vec::new());
const SOON: Duration = Duration::from_secs(10 * 60);

/// Wait, on a thread that does nothing else, for an app's process to end, and start the app again
/// if it crashed. One that only handed the running app what was asked ends too, without a crash.
fn watch(app: &AppHandle, a: &'static suite::App, process: suite::Process) {
    {
        let mut watched = WATCHED.lock().unwrap();
        if watched.contains(&process.pid) {
            return;
        }
        watched.push(process.pid);
    }
    let app = app.clone();
    std::thread::spawn(move || {
        let code = process.wait();
        // Its id can't be another's while `process` is held.
        WATCHED.lock().unwrap().retain(|p| *p != process.pid);
        if suite::crashed(code) {
            start_again(&app, a);
        }
    });
}

/// An app crashed: start it again, if it's still on, and hasn't just been started again already.
fn start_again(app: &AppHandle, a: &'static suite::App) {
    let on = app.state::<SettingsState>().0.lock().unwrap().is_on(a.name);
    let signing_out = unsafe { ffi::GetSystemMetrics(ffi::SM_SHUTTINGDOWN) } != 0;
    if !on || signing_out || QUITTING.load(Ordering::Relaxed) {
        return;
    }
    let Some(exe) = suite::find_app(a).filter(|e| suite::running(e).is_empty()) else { return };
    {
        let mut again = AGAIN.lock().unwrap();
        if again.iter().any(|(n, at)| *n == a.name && at.elapsed() < SOON) {
            return;
        }
        again.retain(|(n, _)| *n != a.name);
        again.push((a.name, Instant::now()));
    }
    let _ = send(app, a, &exe, Ask::Nothing);
}

/// Start every app that's on, or tell the ones already running that they're Mullion's now.
fn start_apps(app: &AppHandle, settings: &Settings) {
    for a in APPS.iter().filter(|a| settings.is_on(a.name)) {
        if let Some(exe) = suite::find_app(a) {
            let _ = send(app, a, &exe, Ask::Nothing);
        }
    }
}

/// Quit Mullion, and the apps it runs; an app that's off and running on its own stays.
fn quit_all(app: &AppHandle) {
    QUITTING.store(true, Ordering::Relaxed);
    let settings = app.state::<SettingsState>().0.lock().unwrap().clone();
    for a in APPS.iter().filter(|a| settings.is_on(a.name)) {
        if let Some(exe) = suite::find_app(a).filter(|e| !suite::running(e).is_empty()) {
            let _ = suite::send(&exe, Ask::Quit);
        }
    }
    app.exit(0);
}

// --- updates ---------------------------------------------------------------------------

/// Ask GitHub for the latest release, and tell the page and the tray what came back. Blocks
/// while it asks, so off the main thread.
fn check_for_updates(app: &AppHandle) {
    let state = app.state::<UpdateState>();
    {
        let mut s = state.0.lock().unwrap();
        if s.checking || s.installing {
            return;
        }
        s.checking = true;
    }
    tell_update(app);
    let got = updates::check();
    {
        let mut s = state.0.lock().unwrap();
        s.checking = false;
        match got {
            Ok(newer) => {
                s.newer = newer;
                s.checked = Some(updates::now());
                s.error = None;
            }
            Err(e) => s.error = Some(e),
        }
    }
    tell_update(app);
    refresh_tray(app);
}

fn tell_update(app: &AppHandle) {
    let status = app.state::<UpdateState>().0.lock().unwrap().clone();
    let _ = app.emit_to("settings", "updates", status);
}

// --- the settings window -----------------------------------------------------------------

fn open_settings(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("settings") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        return;
    }
    let welcomed = app.state::<SettingsState>().0.lock().unwrap().welcomed;
    // Hidden until the page has drawn itself (`ready`), so it never flashes white.
    let _ = WebviewWindowBuilder::new(app, "settings", WebviewUrl::App("index.html".into()))
        .title(if welcomed { "Mullion Settings" } else { "Welcome to Mullion" })
        .inner_size(560.0, 680.0)
        .min_inner_size(460.0, 420.0)
        .center()
        .visible(false)
        .additional_browser_args(look::BROWSER_ARGS)
        .build();
}

// --- tray ------------------------------------------------------------------------------

fn tray_menu(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let settings = app.state::<SettingsState>().0.lock().unwrap().clone();
    let menu = Menu::new(app)?;
    if let Some(r) = &app.state::<UpdateState>().0.lock().unwrap().newer {
        menu.append(&MenuItem::with_id(app, "update", format!("Update to Mullion {}…", r.version), true, None::<&str>)?)?;
        menu.append(&PredefinedMenuItem::separator(app)?)?;
    }
    let mut opens = false;
    // Before the welcome no app is started, so there's none to open.
    for a in APPS.iter().filter(|a| settings.welcomed && a.shows && settings.is_on(a.name) && suite::find_app(a).is_some()) {
        menu.append(&MenuItem::with_id(app, format!("open:{}", a.name), format!("Open {}", a.name), true, None::<&str>)?)?;
        opens = true;
    }
    if opens {
        menu.append(&PredefinedMenuItem::separator(app)?)?;
    }
    let autostart_on = app.autolaunch().is_enabled().unwrap_or(false);
    menu.append(&MenuItem::with_id(app, "settings", "Mullion Settings…", true, None::<&str>)?)?;
    menu.append(&CheckMenuItem::with_id(app, "autostart", "Start at sign-in", true, autostart_on, None::<&str>)?)?;
    menu.append(&PredefinedMenuItem::separator(app)?)?;
    menu.append(&MenuItem::with_id(app, "quit", "Quit Mullion", true, None::<&str>)?)?;
    Ok(menu)
}

fn refresh_tray(app: &AppHandle) {
    if let (Some(tray), Ok(menu)) = (app.tray_by_id("main"), tray_menu(app)) {
        let _ = tray.set_menu(Some(menu));
    }
}

fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    TrayIconBuilder::with_id("main")
        .icon(Image::from_bytes(include_bytes!("../icons/tray.png"))?)
        .tooltip("Mullion")
        .menu(&tray_menu(app)?)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            // The settings say what's new, and have the Update button.
            "settings" | "update" => open_settings(app),
            "autostart" => {
                let on = !app.autolaunch().is_enabled().unwrap_or(false);
                if let Ok(on) = set_autostart(app.clone(), on) {
                    let _ = app.emit_to("settings", "autostart", on);
                }
            }
            "quit" => quit_all(app),
            id => {
                if let Some(Ok(a)) = id.strip_prefix("open:").map(app_named) {
                    if let Some(exe) = suite::find_app(a) {
                        let _ = send(app, a, &exe, Ask::Show);
                    }
                }
            }
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                open_settings(tray.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}

// --- commands --------------------------------------------------------------------------

#[tauri::command]
fn hello(app: AppHandle, state: State<SettingsState>) -> Hello {
    let settings = state.0.lock().unwrap().clone();
    Hello {
        apps: list(&settings, true),
        icon: icon_of("Mullion"),
        autostart: app.autolaunch().is_enabled().unwrap_or(false),
        welcomed: settings.welcomed,
        check_updates: settings.check_updates,
        updates: app.state::<UpdateState>().0.lock().unwrap().clone(),
        look: Shared::load(),
        version: env!("CARGO_PKG_VERSION").into(),
        settings_path: settings::path().display().to_string(),
    }
}

/// Which apps are installed, on and running, without their icons: the page asks every few
/// seconds while it's open, as apps start and quit.
#[tauri::command]
fn apps(state: State<SettingsState>) -> Vec<AppInfo> {
    list(&state.0.lock().unwrap(), false)
}

/// Turn an app on (start it) or off (quit it, and don't start it again).
#[tauri::command]
fn set_app(app: AppHandle, state: State<SettingsState>, name: String, on: bool) -> Result<Vec<AppInfo>, String> {
    let a = app_named(&name)?;
    let settings = {
        let mut s = state.0.lock().unwrap();
        s.set(a.name, on);
        s.save().map_err(|e| e.to_string())?;
        s.clone()
    };
    if let Some(exe) = suite::find_app(a) {
        if on {
            send(&app, a, &exe, Ask::Nothing)?;
        } else if !suite::running(&exe).is_empty() {
            suite::send(&exe, Ask::Quit).map_err(|e| e.to_string())?;
        }
    }
    // Lintel leaves its open apps to Apron's dock while Mullion runs Apron (unless they were
    // switched): have a running Lintel show them, or not, now.
    if a.name == "Apron" {
        if let Some(lintel) = app_named("Lintel").ok().and_then(suite::find_app).filter(|e| !suite::running(e).is_empty()) {
            let _ = suite::send(&lintel, Ask::Look);
        }
    }
    refresh_tray(&app);
    Ok(list(&settings, false))
}

/// The welcome's Start: keep the apps it turned off, and start the rest.
#[tauri::command]
fn welcome(app: AppHandle, window: WebviewWindow, state: State<SettingsState>, off: Vec<String>) -> Result<(), String> {
    let settings = {
        let mut s = state.0.lock().unwrap();
        for a in APPS.iter() {
            s.set(a.name, !off.iter().any(|o| o == a.name));
        }
        s.welcomed = true;
        s.save().map_err(|e| e.to_string())?;
        s.clone()
    };
    start_apps(&app, &settings);
    refresh_tray(&app);
    let _ = window.set_title("Mullion Settings");
    if settings.check_updates {
        std::thread::spawn(move || check_for_updates(&app));
    }
    Ok(())
}

/// Open an app's window, or its settings.
#[tauri::command]
fn open_app(app: AppHandle, name: String, settings: bool) -> Result<(), String> {
    let a = app_named(&name)?;
    let exe = suite::find_app(a).ok_or_else(|| format!("{name} isn't installed"))?;
    send(&app, a, &exe, if settings { Ask::Settings } else { Ask::Show })
}

/// An app Mullion runs is missing these (`--get`, from Apron's or Mitre's Get it): the settings,
/// where each one's row says how it's going, and with just one named, getting it.
fn get_asked(app: &AppHandle, args: &[String]) {
    open_settings(app);
    if let Some([name]) = suite::to_get(args).as_deref() {
        let _ = get(app, name);
    }
}

/// An app that isn't installed. Installed with Mullion's installer, Mullion downloads the latest
/// one and runs it to add the app (and update the rest, if it's newer): Mullion closes, and opens
/// again with the app on. Anywhere else, the release page.
#[tauri::command]
fn get_app(app: AppHandle, name: String) -> Result<(), String> {
    get(&app, &name)
}

fn get(app: &AppHandle, name: &str) -> Result<(), String> {
    let a = app_named(name)?;
    {
        let state = app.state::<UpdateState>();
        let mut s = state.0.lock().unwrap();
        if !s.can_install {
            return ffi::shell_open(RELEASES, None, "open");
        }
        if s.installing || s.getting.as_ref().is_some_and(|g| g.error.is_none()) {
            return Ok(());
        }
        s.getting = Some(updates::Getting { app: a.name.into(), downloaded: None, error: None });
    }
    // Asked for, so on when Mullion opens again.
    {
        let state = app.state::<SettingsState>();
        let mut s = state.0.lock().unwrap();
        s.set(a.name, true);
        s.save().map_err(|e| e.to_string())?;
    }
    tell_update(app);
    let app = app.clone();
    std::thread::spawn(move || {
        let mut shown = -1.0;
        let mut progress = |k: f64| {
            let k = (k * 100.0).floor() / 100.0;
            if k > shown {
                shown = k;
                if let Some(g) = app.state::<UpdateState>().0.lock().unwrap().getting.as_mut() {
                    g.downloaded = Some(k);
                }
                tell_update(&app);
            }
        };
        if let Err(e) = updates::latest().and_then(|r| updates::install(&r, Some(a.name), &mut progress)) {
            if let Some(g) = app.state::<UpdateState>().0.lock().unwrap().getting.as_mut() {
                g.error = Some(format!("{e}. The release page has the installer."));
            }
            let _ = ffi::shell_open(RELEASES, None, "open");
            tell_update(&app);
        }
    });
    Ok(())
}

#[tauri::command]
fn set_autostart(app: AppHandle, enabled: bool) -> Result<bool, String> {
    let al = app.autolaunch();
    if enabled { al.enable() } else { al.disable() }.map_err(|e| e.to_string())?;
    let on = al.is_enabled().map_err(|e| e.to_string())?;
    refresh_tray(&app);
    Ok(on)
}

/// Save the look for every app, and ask the apps Mullion runs to look again. An app running on
/// its own isn't asked: it keeps its own look.
#[tauri::command]
fn set_look(state: State<SettingsState>, look: Shared) -> Result<Shared, String> {
    let look = look.clamp();
    look.save().map_err(|e| e.to_string())?;
    let settings = state.0.lock().unwrap().clone();
    std::thread::spawn(move || {
        for a in APPS.iter().filter(|a| settings.is_on(a.name)) {
            if let Some(exe) = suite::find_app(a).filter(|e| !suite::running(e).is_empty()) {
                let _ = suite::send(&exe, Ask::Look);
            }
        }
    });
    Ok(look)
}

/// Turn the daily check for updates on or off. Turning it on checks straight away, unless it's
/// the welcome (that checks at Start).
#[tauri::command]
fn set_check_updates(app: AppHandle, state: State<SettingsState>, on: bool) -> Result<bool, String> {
    let welcomed = {
        let mut s = state.0.lock().unwrap();
        s.check_updates = on;
        s.save().map_err(|e| e.to_string())?;
        s.welcomed
    };
    if on && welcomed {
        std::thread::spawn(move || check_for_updates(&app));
    }
    Ok(on)
}

/// Check now, whatever the setting. The answer comes as an "updates" event.
#[tauri::command]
fn check_updates(app: AppHandle) {
    std::thread::spawn(move || check_for_updates(&app));
}

/// The newer release's page on GitHub, with its notes.
#[tauri::command]
fn release_notes(state: State<UpdateState>) -> Result<(), String> {
    let page = state.0.lock().unwrap().newer.as_ref().map(|r| r.page.clone()).ok_or("Mullion is up to date")?;
    ffi::shell_open(&page, None, "open")
}

/// One of About's links: this version's release notes, or Mullion's source.
#[tauri::command]
fn open_page(page: &str) -> Result<(), String> {
    let url = match page {
        "notes" => format!("{}tag/v{}", updates::PAGES, env!("CARGO_PKG_VERSION")),
        "source" => "https://github.com/Aduneer/Mullion".into(),
        // What to do when Windows blocks an app: its README's Install section says.
        p if p.starts_with("install:") => {
            let a = app_named(&p["install:".len()..])?;
            format!("https://github.com/Aduneer/Mullion/blob/main/apps/{}/README.md#install", a.exe)
        }
        _ => return Err(format!("no page called {page}")),
    };
    ffi::shell_open(&url, None, "open")
}

/// Install the newer release: download and run its installer, which quits Mullion and starts
/// it again once it's done. Where that can't happen, or fails, open the release page instead.
#[tauri::command]
fn update(app: AppHandle, state: State<UpdateState>) -> Result<(), String> {
    let (release, can_install) = {
        let mut s = state.0.lock().unwrap();
        let release = s.newer.clone().ok_or("Mullion is up to date")?;
        if s.installing {
            return Ok(());
        }
        s.installing = s.can_install;
        s.downloaded = None;
        s.error = None;
        (release, s.can_install)
    };
    if !can_install {
        return ffi::shell_open(&release.page, None, "open");
    }
    tell_update(&app);
    std::thread::spawn(move || {
        // Told to the page each whole percent, not for every chunk that arrives.
        let mut shown = -1.0;
        let mut progress = |k: f64| {
            let k = (k * 100.0).floor() / 100.0;
            if k > shown {
                shown = k;
                app.state::<UpdateState>().0.lock().unwrap().downloaded = Some(k);
                tell_update(&app);
            }
        };
        if let Err(e) = updates::install(&release, None, &mut progress) {
            {
                let state = app.state::<UpdateState>();
                let mut s = state.0.lock().unwrap();
                s.installing = false;
                s.error = Some(format!("{e}. The release page has the installer."));
            }
            let _ = ffi::shell_open(&release.page, None, "open");
            tell_update(&app);
        }
    });
    Ok(())
}

/// The page has drawn itself: show its window.
#[tauri::command]
fn ready(window: WebviewWindow) {
    let _ = window.show();
    let _ = window.set_focus();
}

#[tauri::command]
fn quit(app: AppHandle) {
    quit_all(&app);
}

//! Mullion as a suite: the apps it has, where each one's exe is, and how Mullion.exe (the hub in
//! apps/mullion) talks to them. It starts each app with `--mullion`, and from then on the app
//! leaves its tray icon and sign-in entry to Mullion. Later asks (`--show`, `--settings`,
//! `--quit`, and Mitre's `--toggle`) reach the running app the way a second start always does:
//! the single-instance plugin hands the new process's arguments to the one already running, and
//! the new one exits.
//!
//! An app started any other way runs on its own, exactly as it always has.

use crate::ffi;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

pub struct App {
    pub name: &'static str,
    /// The exe's file name, without .exe: the crate's name.
    pub exe: &'static str,
    pub about: &'static str,
    /// Whether it has a window `--show` opens, and settings `--settings` opens. Lintel's bar is
    /// always on screen and its settings are a menu of the bar's.
    pub shows: bool,
}

pub const APPS: &[App] = &[
    App { name: "Oriel", exe: "oriel", about: "A command centre for your second screen", shows: true },
    App { name: "Lintel", exe: "lintel", about: "A menu bar along the top of the screen", shows: false },
    App { name: "Fanlight", exe: "fanlight", about: "Search and launch on Alt+Space", shows: true },
    App { name: "Bay", exe: "bay", about: "Every open window at once, on Win+Ctrl+Up", shows: true },
    App { name: "Sash", exe: "sash", about: "Windows snapped into place, on Ctrl+Alt+arrows", shows: true },
    App { name: "Mitre", exe: "mitre", about: "Hot corners: push the pointer into a corner", shows: true },
    App { name: "Apron", exe: "apron", about: "A dock along the bottom of the screen", shows: true },
    App { name: "Shutter", exe: "shutter", about: "Windows’ nags, closed and kept closed", shows: true },
];

/// Mullion started this app: Mullion has the tray icon and the sign-in entry.
pub const RUN_BY_MULLION: &str = "--mullion";

/// What the process that started (or reached) an app asks of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ask {
    /// Nothing in particular: what starting it again has always done.
    Nothing,
    Show,
    Settings,
    Quit,
    /// Mullion's look for every app changed (`look::Shared`): look again.
    Look,
    /// Show it, or hide it if it's showing: a second push on Mitre's corner closes what the first
    /// opened. Apps with nothing to hide take it as `Show`.
    Toggle,
}

/// With `--show` or `--toggle`, Fanlight opens on its Apps grid rather than the search.
pub const APPS_GRID: &str = "--apps";

/// `--get Fanlight` (or `--get Bay,Fanlight`), to Mullion: open its settings and install the
/// apps named, which an app it runs is missing.
pub const GET: &str = "--get";

/// The apps a `--get` names, if there is one.
pub fn to_get(args: &[String]) -> Option<Vec<String>> {
    let i = args.iter().position(|a| a == GET)?;
    Some(args.get(i + 1).map(|l| l.split(',').map(|n| n.trim().to_string()).filter(|n| !n.is_empty()).collect()).unwrap_or_default())
}

/// Mullion's exe as its installer put it, when Mullion runs this app: then Mullion can install
/// an app this one is missing (`get_through_mullion`), and nothing need open the browser.
pub fn installed_mullion() -> Option<PathBuf> {
    if !is_run_by_mullion() {
        return None;
    }
    let dir = crate::ffi::reg_user_string(&format!(r"{UNINSTALL}\Mullion"), "InstallLocation")?;
    let exe = Path::new(dir.trim_matches('"')).join("mullion.exe");
    exe.is_file().then_some(exe)
}

/// Ask the installed Mullion to install these apps. Doesn't wait.
pub fn get_through_mullion(names: &[&str]) -> std::io::Result<()> {
    let exe = installed_mullion().ok_or(std::io::ErrorKind::NotFound)?;
    std::process::Command::new(exe).args([GET, &names.join(",")]).spawn().map(|_| ())
}

pub fn ask(args: &[String]) -> Ask {
    args.iter()
        .find_map(|a| match a.as_str() {
            "--show" => Some(Ask::Show),
            "--settings" => Some(Ask::Settings),
            "--quit" => Some(Ask::Quit),
            "--look" => Some(Ask::Look),
            "--toggle" => Some(Ask::Toggle),
            _ => None,
        })
        .unwrap_or(Ask::Nothing)
}

pub fn args_for(ask: Ask) -> &'static [&'static str] {
    match ask {
        Ask::Nothing => &[RUN_BY_MULLION],
        Ask::Show => &[RUN_BY_MULLION, "--show"],
        Ask::Settings => &[RUN_BY_MULLION, "--settings"],
        Ask::Quit => &[RUN_BY_MULLION, "--quit"],
        Ask::Look => &[RUN_BY_MULLION, "--look"],
        Ask::Toggle => &[RUN_BY_MULLION, "--toggle"],
    }
}

static RUN_BY: AtomicBool = AtomicBool::new(false);

/// Whether these arguments, the app's own or those a later start handed it, came from Mullion.
/// If they did, the app is Mullion's from then until it quits.
pub fn from_mullion(args: &[String]) -> bool {
    let yes = args.iter().any(|a| a == RUN_BY_MULLION);
    if yes {
        RUN_BY.store(true, Ordering::Relaxed);
    }
    yes
}

/// Whether Mullion has started or reached this app since it started.
pub fn is_run_by_mullion() -> bool {
    RUN_BY.load(Ordering::Relaxed)
}

/// Whether Mullion runs the app called `name` alongside this one: Mullion runs this app, has that
/// one on, and finds it installed. Lintel leaves the open apps to Apron's dock then, unless asked.
pub fn runs(name: &str) -> bool {
    #[derive(serde::Deserialize, Default)]
    #[serde(default)]
    struct Hub {
        off: Vec<String>,
    }
    if !is_run_by_mullion() {
        return false;
    }
    let hub: Hub = crate::settings::read_json(&crate::settings::dir("Mullion").join("settings.json")).unwrap_or_default();
    !hub.off.iter().any(|a| a == name) && APPS.iter().find(|a| a.name == name).and_then(find_app).is_some()
}

const UNINSTALL: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall";

/// Where an app's exe is: beside this exe (Mullion's folder, or target\debug while building),
/// then in Mullion's folder as its installer recorded it, then where the app's own installer
/// put it.
pub fn find_app(app: &App) -> Option<PathBuf> {
    let file = format!("{}.exe", app.exe);
    let here = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join(&file)));
    let mullion = crate::ffi::reg_user_string(&format!(r"{UNINSTALL}\Mullion"), "InstallLocation").map(|d| Path::new(d.trim_matches('"')).join(&file));
    let own = crate::ffi::reg_user_string(&format!(r"{UNINSTALL}\{}", app.name), "DisplayIcon").and_then(|icon| exe_from_icon(&icon));
    [here, mullion, own].into_iter().flatten().find(|p| p.is_file())
}

/// The exe in an Installed apps entry's icon, `"C:\…\app.exe",0` or plain `C:\…\app.exe`.
fn exe_from_icon(icon: &str) -> Option<PathBuf> {
    let path = icon.trim().trim_matches('"').split(',').next()?.trim().trim_matches('"');
    path.to_lowercase().ends_with(".exe").then(|| PathBuf::from(path))
}

/// The processes running from this exe (this user's; another's can't be read).
pub fn running(exe: &Path) -> Vec<u32> {
    let want = exe.to_string_lossy().to_lowercase();
    pids().into_iter().filter(|&pid| crate::ffi::image_path(pid).is_some_and(|p| p.to_lowercase() == want)).collect()
}

/// Whether the app called `name` is running, from whichever folder.
pub fn is_running(name: &str) -> bool {
    let file = format!("\\{}.exe", name.to_lowercase());
    pids().into_iter().any(|pid| ffi::image_path(pid).is_some_and(|p| p.to_lowercase().ends_with(&file)))
}

fn pids() -> Vec<u32> {
    let mut buf = vec![0u32; 1024];
    loop {
        let mut needed = 0u32;
        let size = (buf.len() * 4) as u32;
        if unsafe { crate::ffi::K32EnumProcesses(buf.as_mut_ptr(), size, &mut needed) } == 0 {
            return Vec::new();
        }
        // A full buffer may have cut the list short.
        if needed < size {
            buf.truncate(needed as usize / 4);
            return buf;
        }
        buf.resize(buf.len() * 2, 0);
    }
}

/// Start an app, or reach the running one, with what's asked of it. Doesn't wait.
pub fn send(exe: &Path, ask: Ask) -> std::io::Result<()> {
    start(exe, ask).map(|_| ())
}

/// `send`, with the process it started: the app itself, or, if it was running already, one that
/// hands it what's asked and ends.
pub fn start(exe: &Path, ask: Ask) -> std::io::Result<Process> {
    std::process::Command::new(exe).args(args_for(ask)).spawn().map(|c| Process { pid: c.id(), handle: c.into() })
}

/// A process, held on to so as to see how it ends.
pub struct Process {
    pub pid: u32,
    handle: OwnedHandle,
}

impl Process {
    pub fn open(pid: u32) -> Option<Process> {
        let handle = unsafe { ffi::OpenProcess(ffi::SYNCHRONIZE | ffi::PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
        (!handle.is_null()).then(|| Process { pid, handle: unsafe { OwnedHandle::from_raw_handle(handle) } })
    }

    /// Wait for it to end, and say with what exit code.
    pub fn wait(&self) -> u32 {
        let mut code = 0;
        unsafe {
            ffi::WaitForSingleObject(self.handle.as_raw_handle(), ffi::INFINITE);
            ffi::GetExitCodeProcess(self.handle.as_raw_handle(), &mut code);
        }
        code
    }
}

/// Whether an app that ended with this exit code crashed. An app that quits ends with 0; one ended
/// by Task Manager, taskkill or an installer, with 1 (PowerShell's Stop-Process, -1). A crash ends
/// it with the exception's code, 0xC0000005 for one, which is also how a panic ends a release build.
pub fn crashed(code: u32) -> bool {
    match code {
        // Ctrl+C or its console closing, and four ways Windows doesn't let one start: a DLL that's
        // missing, couldn't start or isn't signed right, and Smart App Control.
        0xC000_013A | 0xC000_0135 | 0xC000_0142 | 0xC000_0428 | 0xC0E9_0002 => false,
        // A panic in a debug build.
        101 => true,
        _ => (0xC000_0000..0xF000_0000).contains(&code),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn get_names_the_apps() {
        assert_eq!(to_get(&args(&["mullion.exe"])), None);
        assert_eq!(to_get(&args(&["mullion.exe", "--get", "Fanlight"])), Some(vec!["Fanlight".into()]));
        assert_eq!(to_get(&args(&["mullion.exe", "--get", "Bay, Fanlight"])), Some(vec!["Bay".into(), "Fanlight".into()]));
        assert_eq!(to_get(&args(&["mullion.exe", "--get"])), Some(vec![]));
    }

    #[test]
    fn asks_come_from_the_arguments() {
        assert_eq!(ask(&args(&["app.exe"])), Ask::Nothing);
        assert_eq!(ask(&args(&["app.exe", "--mullion", "--settings"])), Ask::Settings);
        assert_eq!(ask(&args(&["app.exe", "--quit"])), Ask::Quit);
        for a in [Ask::Nothing, Ask::Show, Ask::Settings, Ask::Quit, Ask::Look, Ask::Toggle] {
            let sent = args(&[&["app.exe"], args_for(a)].concat());
            assert_eq!(ask(&sent), a);
            assert!(sent.iter().any(|s| s == RUN_BY_MULLION));
        }
    }

    #[test]
    fn installed_apps_icons_name_their_exe() {
        assert_eq!(exe_from_icon(r#""C:\Users\a\AppData\Local\Oriel\oriel.exe",0"#), Some(PathBuf::from(r"C:\Users\a\AppData\Local\Oriel\oriel.exe")));
        assert_eq!(exe_from_icon(r"C:\Apps\Lintel\lintel.exe"), Some(PathBuf::from(r"C:\Apps\Lintel\lintel.exe")));
        assert_eq!(exe_from_icon(r"C:\Apps\Lintel\lintel.ico"), None);
    }

    #[test]
    fn finds_this_process_running() {
        let me = std::env::current_exe().unwrap();
        assert!(running(&me).contains(&std::process::id()));
        assert!(running(Path::new(r"C:\nowhere\nothing.exe")).is_empty());
    }

    #[test]
    fn quitting_is_no_crash() {
        // Quit, ended by Task Manager, by Stop-Process, by signing out, blocked by Windows.
        for code in [0, 1, u32::MAX, 0x4001_0004, 0xC0E9_0002] {
            assert!(!crashed(code), "{code:#x}");
        }
        // Access violation, a release build's panic, closed when not responding.
        for code in [0xC000_0005, 0xC000_0409, 0xCFFF_FFFF] {
            assert!(crashed(code), "{code:#x}");
        }
    }

    #[test]
    fn a_process_says_how_it_ended() {
        let mut child = std::process::Command::new("cmd").args(["/c", "exit 7"]).spawn().unwrap();
        assert_eq!(Process::open(child.id()).unwrap().wait(), 7);
        let _ = child.wait();
    }

    #[test]
    fn nothing_runs_alongside_an_app_on_its_own() {
        // These tests never come from Mullion.
        assert!(!runs("Apron"));
        assert!(!runs("Nothing"));
    }

    #[test]
    fn every_app_has_its_own_exe() {
        for (i, a) in APPS.iter().enumerate() {
            assert_eq!(a.exe, a.name.to_lowercase());
            assert!(APPS[i + 1..].iter().all(|b| b.exe != a.exe));
        }
    }
}

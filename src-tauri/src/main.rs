//! Porchlight: a small tray app that watches which devices are on the home Wi-Fi.
//! This file starts everything; the map of every file is docs/ARCHITECTURE.md.
//! - Scans every 15 minutes in the background (checks/devices.rs), saves to a local libSQL database (store.rs).
//! - Checks the router and the internet every minute (checks/health.rs) for the uptime history.
//! - Notifies once when a never-seen device joins, when something impersonates the router, when a device
//!   has a risky service open, when a known device joins at a night hour it never uses, and when a device
//!   you chose arrives.
//! - Asks GitHub once a day whether a newer version is out (checks/updates.rs); installs only on a click.
//! - Writes a weekly summary (wifi-week.json in the data folder) that your own scripts can read.
//! - The window is created only when opened and destroyed when closed, so between looks the app is just a
//!   tray icon with no web view in memory.
//! - Starts with Windows (in the background) once enabled; the tray menu and the window can turn that off.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod checks;
mod commands;
mod debug;
mod model;
mod network;
mod notify;
mod release_notes;
mod store;
mod tray;
mod window;

use checks::devices::run_scan;
use checks::health::health_check;
use checks::internet::periodic_net;
use commands::specta_builder;
use tray::build_tray;
use window::{open_window, warm_up_webview};

use model::Settings;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::time::Duration;
use tauri::path::BaseDirectory;
use tauri::{Manager, RunEvent};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};

const HEALTH_EVERY: Duration = Duration::from_secs(60);

struct AppState {
    store: store::Store,
    /// "system", "light" or "dark": picks the window's background and title bar before the page draws.
    theme: std::sync::Mutex<String>,
    /// Bumped each time the window is opened, so a pending "destroy after 10 minutes hidden" can tell it was reused.
    window_gen: std::sync::atomic::AtomicU64,
    scan_lock: tokio::sync::Mutex<()>,
    scanning: AtomicBool,
    /// Start time (ms) of the running speed test, 0 when none: the screen shows the countdown from it.
    speed_started: std::sync::atomic::AtomicI64,
    vendor_file: PathBuf,
    data_dir: PathBuf,
    settings: std::sync::Mutex<Settings>,
    /// An online check or speed test is running (so two don't overlap).
    net_busy: AtomicBool,
    /// When the app started (ms), for Developer tools.
    started: i64,
    /// A newer version found by the last update check (checks/updates.rs).
    update: std::sync::Mutex<Option<model::UpdateInfo>>,
    /// An update is downloading or installing (so two don't overlap).
    updating: AtomicBool,
    /// Just updated: the window opens with the release notes (release_notes.rs).
    notes_due: AtomicBool,
}

/// Hands memory the app no longer uses back to Windows (after the window closes and after each scan),
/// so the tray app stays small between looks.
fn trim_memory() {
    // SAFETY: both calls only act on this process.
    unsafe {
        let _ = windows::Win32::System::ProcessStatus::K32EmptyWorkingSet(
            windows::Win32::System::Threading::GetCurrentProcess(),
        );
    }
}

/// Timing log for diagnosing slow window opening (PORCHLIGHT_TRACE=1). Writes to %TEMP%\porchlight-trace.log.
fn trace(what: &str) {
    if std::env::var_os("PORCHLIGHT_TRACE").is_some() {
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(std::env::temp_dir().join("porchlight-trace.log"))
        {
            let _ = writeln!(f, "{} {what}", chrono::Local::now().format("%H:%M:%S%.3f"));
        }
    }
}

fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

fn main() {
    let builder = specta_builder();
    #[cfg(debug_assertions)]
    export_bindings(&builder);

    let background = std::env::args().any(|a| a == "--background");
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            // `porchlight.exe --run <action>` while the app runs: do it here, don't open the window
            if !debug::from_args(app, &args) {
                open_window(app)
            }
        }))
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec!["--background"]),
        ))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(builder.invoke_handler())
        .setup(move |app| {
            let handle = app.handle().clone();
            let dir = app.path().app_local_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let vendor_file = app
                .path()
                .resolve("resources/mac-prefixes.txt", BaseDirectory::Resource)?;
            let (store, notes_due, update) = tauri::async_runtime::block_on(async {
                let s = store::Store::open(&dir.join("porchlight.db")).await?;
                let used_before = s.get("autostart-set").await?.is_some();
                let version = handle.package_info().version.to_string();
                let notes_due = release_notes::due(&s, &version, used_before).await;
                if !used_before {
                    let _ = handle.autolaunch().enable();
                    s.set("autostart-set", "1").await?;
                }
                let update = checks::updates::recall(&s, &version).await;
                Ok::<_, String>((s, notes_due, update))
            })?;
            let theme = tauri::async_runtime::block_on(store.get("theme"))
                .ok()
                .flatten()
                .unwrap_or_else(|| "system".into());
            let settings: Settings = tauri::async_runtime::block_on(store.get("settings"))
                .ok()
                .flatten()
                .and_then(|j| serde_json::from_str(&j).ok())
                .unwrap_or_default();
            app.manage(AppState {
                store,
                theme: std::sync::Mutex::new(theme),
                window_gen: Default::default(),
                scan_lock: Default::default(),
                scanning: AtomicBool::new(false),
                speed_started: Default::default(),
                vendor_file,
                data_dir: dir.clone(),
                settings: std::sync::Mutex::new(settings),
                net_busy: AtomicBool::new(false),
                started: now_ms(),
                update: std::sync::Mutex::new(update),
                updating: AtomicBool::new(false),
                notes_due: AtomicBool::new(notes_due),
            });
            build_tray(&handle)?;
            debug::log(
                &handle,
                &format!(
                    "started, version {}{}",
                    handle.package_info().version,
                    if background { ", in the background" } else { "" }
                ),
            );
            let args: Vec<String> = std::env::args().collect();
            debug::from_args(&handle, &args);
            // router and internet check every minute
            let h2 = handle.clone();
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(Duration::from_secs(10)).await;
                let _ = h2.state::<AppState>().store.update_daily(now_ms()).await;
                loop {
                    health_check(&h2).await;
                    tokio::time::sleep(HEALTH_EVERY).await;
                }
            });
            // an update restarts the app the way it was started, often in the background: show it anyway, with what's new
            if !background || notes_due {
                open_window(&handle);
            }
            // background scans: one now, then every 15 minutes
            tauri::async_runtime::spawn(async move {
                if background {
                    // started with Windows: get the web view engine ready before anyone clicks
                    tokio::time::sleep(Duration::from_secs(20)).await;
                    let h = handle.clone();
                    let _ = handle.run_on_main_thread(move || warm_up_webview(&h));
                    tokio::time::sleep(Duration::from_secs(8)).await;
                } else {
                    // let the window open first; the scan's 254 parallel requests would compete with it
                    tokio::time::sleep(Duration::from_secs(5)).await;
                }
                loop {
                    let _ = run_scan(&handle).await;
                    let h = handle.clone();
                    tauri::async_runtime::spawn(async move {
                        periodic_net(&h).await;
                        checks::updates::maybe_check(&h).await;
                    });
                    let mins = handle.state::<AppState>().settings.lock().unwrap().scan_minutes.max(5);
                    tokio::time::sleep(Duration::from_secs(u64::from(mins) * 60)).await;
                }
            });
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while starting Porchlight")
        .run(|_app, ev| match ev {
            // closing the window keeps the tray app running; only "Quit" exits
            RunEvent::ExitRequested { api, code: None, .. } => api.prevent_exit(),
            RunEvent::WindowEvent {
                event: tauri::WindowEvent::Destroyed,
                ..
            } => {
                std::thread::spawn(|| {
                    std::thread::sleep(Duration::from_secs(2));
                    trim_memory();
                });
            }
            _ => {}
        });
}

#[cfg(debug_assertions)]
fn export_bindings(builder: &tauri_specta::Builder<tauri::Wry>) {
    builder
        .export(
            specta_typescript::Typescript::default()
                .header("// Generated by tauri-specta from src-tauri. Do not edit.\n"),
            "../ui/src/data/bindings.ts",
        )
        .expect("failed to export TypeScript bindings");
}

#[cfg(all(test, debug_assertions))]
mod tests {
    /// `cargo test export_bindings` writes ui/src/data/bindings.ts without starting the app (debug builds only).
    #[test]
    fn export_bindings() {
        super::export_bindings(&super::specta_builder());
    }
}

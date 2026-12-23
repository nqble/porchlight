//! The dashboard window. It is created only when opened and destroyed 10 minutes after it is closed, so between
//! looks the app is just a tray icon with no web view in memory. Also remembers the window's place on screen.

use crate::{trace, AppState};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

pub(crate) fn tauri_theme(t: &str) -> Option<tauri::Theme> {
    match t {
        "light" => Some(tauri::Theme::Light),
        "dark" => Some(tauri::Theme::Dark),
        _ => None,
    }
}

/// Windows' own app theme (Settings > Personalization > Colors).
pub(crate) fn windows_is_dark() -> bool {
    std::process::Command::new("reg")
        .args([
            "query",
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
            "/v",
            "AppsUseLightTheme",
        ])
        .creation_flags_hidden()
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).contains("0x0"))
        .unwrap_or(false)
}

pub(crate) trait HiddenCmd {
    fn creation_flags_hidden(&mut self) -> &mut Self;
}

impl HiddenCmd for std::process::Command {
    fn creation_flags_hidden(&mut self) -> &mut Self {
        use std::os::windows::process::CommandExt;
        self.creation_flags(0x0800_0000) // CREATE_NO_WINDOW
    }
}

pub(crate) const KEEP_WARM: Duration = Duration::from_secs(10 * 60);

/// The window's place on screen, kept in window.json in the data folder (physical pixels).
#[derive(serde::Serialize, serde::Deserialize)]
struct WinPlace {
    x: i32,
    y: i32,
    w: u32,
    h: u32,
    maximized: bool,
}

pub(crate) fn place_path(app: &AppHandle) -> std::path::PathBuf {
    app.state::<AppState>().data_dir.join("window.json")
}

/// Saves where the window is. While maximized only the flag changes, so un-maximizing later returns to the
/// last normal size and place.
pub(crate) fn save_place(app: &AppHandle, w: &tauri::WebviewWindow) {
    if w.is_minimized().unwrap_or(false) {
        return;
    }
    let maximized = w.is_maximized().unwrap_or(false);
    let old: Option<WinPlace> = std::fs::read_to_string(place_path(app))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok());
    let place = match (maximized, old, w.outer_position(), w.inner_size()) {
        (true, Some(o), _, _) => WinPlace { maximized: true, ..o },
        (_, _, Ok(p), Ok(sz)) => WinPlace {
            x: p.x,
            y: p.y,
            w: sz.width,
            h: sz.height,
            maximized,
        },
        _ => return,
    };
    let _ = std::fs::write(place_path(app), serde_json::to_string(&place).unwrap_or_default());
}

/// Puts a new window back where it was, if that place is still on a connected screen.
pub(crate) fn restore_place(app: &AppHandle, w: &tauri::WebviewWindow) {
    let Some(p) = std::fs::read_to_string(place_path(app))
        .ok()
        .and_then(|t| serde_json::from_str::<WinPlace>(&t).ok())
    else {
        return;
    };
    let on_screen = w.available_monitors().unwrap_or_default().iter().any(|m| {
        let (mp, ms) = (m.position(), m.size());
        // the title bar's middle must be on this screen, so the window can always be grabbed
        let (cx, cy) = (p.x + p.w as i32 / 2, p.y + 15);
        cx >= mp.x && cx < mp.x + ms.width as i32 && cy >= mp.y && cy < mp.y + ms.height as i32
    });
    if !on_screen || p.w < 300 || p.h < 200 {
        return;
    }
    let _ = w.set_size(tauri::PhysicalSize::new(p.w, p.h));
    let _ = w.set_position(tauri::PhysicalPosition::new(p.x, p.y));
    if p.maximized {
        let _ = w.maximize();
    }
}

/// Opens the dashboard without a white flash: the window is created hidden with the theme's background and
/// shown by the page once it has drawn (or after 4 s at the latest). Closing hides it; it is destroyed after
/// 10 minutes hidden, so reopening soon after is instant and the web view still leaves memory when not used.
pub(crate) fn open_window(app: &AppHandle) {
    let state = app.state::<AppState>();
    state.window_gen.fetch_add(1, Ordering::Relaxed);
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        return;
    }
    trace("open_window: creating");
    let theme = state.theme.lock().unwrap().clone();
    let dark = match theme.as_str() {
        "dark" => true,
        "light" => false,
        _ => windows_is_dark(),
    };
    let bg = if dark {
        tauri::window::Color(10, 10, 10, 255)
    } else {
        tauri::window::Color(249, 250, 251, 255)
    };
    let Ok(w) = WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
        .title("Porchlight")
        .inner_size(1240.0, 880.0)
        .min_inner_size(900.0, 600.0)
        // the window draws its own title bar (ui/src/components/titlebar.tsx); Windows keeps the shadow and the
        // resize edges
        .decorations(false)
        .visible(false)
        .background_color(bg)
        .theme(tauri_theme(&theme))
        .on_page_load(|_, p| trace(&format!("page {:?}", p.event())))
        .build()
    else {
        return;
    };
    trace("open_window: built");
    restore_place(app, &w);
    let handle = app.clone();
    let closed = Arc::new(AtomicBool::new(false));
    let closing = closed.clone();
    w.on_window_event(move |ev| {
        if let tauri::WindowEvent::Focused(true) = ev {
            trace("window focused (shown)");
        }
        if let tauri::WindowEvent::CloseRequested { api, .. } = ev {
            api.prevent_close();
            closing.store(true, Ordering::Relaxed);
            if let Some(w) = handle.get_webview_window("main") {
                save_place(&handle, &w);
                let _ = w.hide();
            }
            let gen = handle.state::<AppState>().window_gen.load(Ordering::Relaxed);
            let handle = handle.clone();
            tauri::async_runtime::spawn(async move {
                let keep = std::env::var("PORCHLIGHT_KEEP_WARM_SECS")
                    .ok()
                    .and_then(|s| s.parse().ok())
                    .map(Duration::from_secs)
                    .unwrap_or(KEEP_WARM);
                tokio::time::sleep(keep).await;
                if handle.state::<AppState>().window_gen.load(Ordering::Relaxed) == gen {
                    if let Some(w) = handle.get_webview_window("main") {
                        if !w.is_visible().unwrap_or(true) {
                            let _ = w.destroy();
                        }
                    }
                }
            });
        }
    });
    // safety net: show even if the page never says it is ready (unless it did, and was closed again already)
    let w2 = w.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_secs(4)).await;
        if !closed.load(Ordering::Relaxed) && !w2.is_visible().unwrap_or(true) {
            let _ = w2.show();
            let _ = w2.set_focus();
        }
    });
}

/// Loads Windows' web view engine once, in the background, by opening and closing a hidden blank window.
/// The first window an app creates pays ~3 s to load the engine; after this warm-up the dashboard opens in
/// well under a second. Costs a few seconds of extra memory once, then everything is released.
pub(crate) fn warm_up_webview(app: &AppHandle) {
    if app.get_webview_window("main").is_some() || app.get_webview_window("warmup").is_some() {
        return;
    }
    trace("warm-up: start");
    let Ok(url) = "about:blank".parse() else { return };
    let built = WebviewWindowBuilder::new(app, "warmup", WebviewUrl::External(url))
        .visible(false)
        .skip_taskbar(true)
        .build();
    if built.is_err() {
        trace("warm-up: failed");
        return;
    }
    // blank pages don't report "finished", so close it after a fixed few seconds
    let handle = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_secs(6)).await;
        if let Some(w) = handle.get_webview_window("warmup") {
            let _ = w.destroy();
        }
        trace("warm-up: done");
    });
}

//! The tray icon: its menu, and its color and tooltip (green, amber or red) from the latest status.

use crate::checks::devices::run_scan;
use crate::model;
use crate::window::{open_window, save_place};
use crate::{now_ms, AppState};
use model::Status;
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

pub(crate) async fn update_tray(app: &AppHandle, status: &Status) {
    let state = app.state::<AppState>();
    let new = state
        .store
        .devices()
        .await
        .map(|d| d.iter().filter(|d| d.is_new).count())
        .unwrap_or(0);
    let open = state.store.open_security_alerts(now_ms()).await.unwrap_or(0);
    let (icon, tip): (&[u8], String) = if open > 0 {
        (
            include_bytes!("../icons/tray-bad.png"),
            format!(
                "Porchlight: {open} security alert{} to look at",
                if open == 1 { "" } else { "s" }
            ),
        )
    } else if status.scan_error.is_some() {
        (
            include_bytes!("../icons/tray-warn.png"),
            "Porchlight: the last scan failed".into(),
        )
    } else if new > 0 {
        (
            include_bytes!("../icons/tray-warn.png"),
            format!(
                "Porchlight: {new} new device{} this week",
                if new == 1 { "" } else { "s" }
            ),
        )
    } else {
        (
            include_bytes!("../icons/tray-good.png"),
            "Porchlight: no unknown devices".into(),
        )
    };
    if let Some(tray) = app.tray_by_id("main") {
        let _ = tray.set_icon(Image::from_bytes(icon).ok());
        let _ = tray.set_tooltip(Some(tip));
    }
}

pub(crate) fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "Open Porchlight", true, None::<&str>)?;
    let scan = MenuItem::with_id(app, "scan", "Scan now", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &scan, &PredefinedMenuItem::separator(app)?, &quit])?;
    TrayIconBuilder::with_id("main")
        .icon(Image::from_bytes(include_bytes!("../icons/tray-good.png"))?)
        .tooltip("Porchlight")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, ev| match ev.id().as_ref() {
            "open" => open_window(app),
            "scan" => {
                let app = app.clone();
                tauri::async_runtime::spawn(async move {
                    let _ = run_scan(&app).await;
                });
            }
            "quit" => {
                if let Some(w) = app.get_webview_window("main") {
                    if w.is_visible().unwrap_or(false) {
                        save_place(app, &w);
                    }
                }
                app.exit(0)
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, ev| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = ev
            {
                open_window(tray.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}

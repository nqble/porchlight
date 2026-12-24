//! Commands that change settings: the home Wi-Fi, starting with Windows, the theme and the Settings tab.

use crate::checks::wifi::{set_listening, wifi_check};
use crate::model;
use crate::window::tauri_theme;
use crate::{now_ms, AppState};
use model::Settings;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_autostart::ManagerExt;

/// Which nearby network is your Wi-Fi (when it can't be told automatically).
#[tauri::command]
pub async fn set_home_wifi(app: AppHandle, state: State<'_, AppState>, ssid: String) -> Result<(), String> {
    state.store.set("home-ssid", &ssid).await?;
    for k in ["known-bssids", "wifi-learn"] {
        state.store.set(k, "").await?;
    }
    wifi_check(&app, now_ms()).await;
    let _ = app.emit("dashboard-updated", ());
    Ok(())
}

/// Start with Windows on or off. Returns the new setting.
#[tauri::command]
pub fn set_autostart(app: AppHandle, enabled: bool) -> Result<bool, String> {
    let al = app.autolaunch();
    if enabled { al.enable() } else { al.disable() }.map_err(|e| e.to_string())?;
    Ok(al.is_enabled().unwrap_or(false))
}

/// Theme choice: "system" (follow Windows), "light" or "dark". Saved so the next window opens in it.
#[tauri::command]
pub async fn set_theme(app: AppHandle, state: State<'_, AppState>, theme: String) -> Result<(), String> {
    let theme = match theme.as_str() {
        "light" | "dark" => theme,
        _ => "system".into(),
    };
    state.store.set("theme", &theme).await?;
    *state.theme.lock().unwrap() = theme.clone();
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.set_theme(tauri_theme(&theme));
    }
    Ok(())
}

/// Saves Settings. A shorter scan interval takes effect after the current wait.
#[tauri::command]
pub async fn set_settings(app: AppHandle, state: State<'_, AppState>, settings: Settings) -> Result<(), String> {
    let mut s = settings;
    if ![5, 15, 30, 60].contains(&s.scan_minutes) {
        s.scan_minutes = 15;
    }
    if s.speed_hour > 23 {
        s.speed_hour = 2;
    }
    if ![1, 3, 7].contains(&s.speed_days) {
        s.speed_days = 1;
    }
    state
        .store
        .set("settings", &serde_json::to_string(&s).map_err(|e| e.to_string())?)
        .await?;
    set_listening(&state.store, s.wifi_listen).await?;
    let before = state.settings.lock().unwrap().scan_minutes;
    state.store.note_scan_interval(now_ms(), before, s.scan_minutes).await?;
    *state.settings.lock().unwrap() = s;
    let _ = app.emit("dashboard-updated", ());
    Ok(())
}

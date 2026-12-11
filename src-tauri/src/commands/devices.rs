//! Commands about single devices and alerts: names, "I know this one", watching, forgetting, open services.

use crate::checks::devices::check_device_ports;
use crate::model;
use crate::tray::update_tray;
use crate::AppState;
use model::{IpSpan, OpenPort};
use tauri::{AppHandle, Emitter, State};

/// Give a device a name you'll recognize. Empty or null resets it.
#[tauri::command]
pub async fn set_nickname(state: State<'_, AppState>, mac: String, name: Option<String>) -> Result<(), String> {
    state.store.set_nickname(&mac, name).await
}

/// "That's mine": stops showing a device as new.
#[tauri::command]
pub async fn mark_known(state: State<'_, AppState>, mac: String) -> Result<(), String> {
    state.store.mark_known(&mac).await
}

/// "Tell me when it joins" on or off for one device.
#[tauri::command]
pub async fn set_watch(state: State<'_, AppState>, mac: String, on: bool) -> Result<(), String> {
    state.store.set_watch(&mac, on).await
}

/// Hides an alert from the banner (it stays in the history).
#[tauri::command]
pub async fn dismiss_alert(app: AppHandle, state: State<'_, AppState>, id: u32) -> Result<(), String> {
    state.store.dismiss_alert(id).await?;
    update_tray(&app, &state.store.status().await.unwrap_or_default()).await;
    Ok(())
}

/// Checks one device's open services right now (the "Check now" button).
#[tauri::command]
pub async fn check_ports(app: AppHandle, state: State<'_, AppState>, mac: String) -> Result<Vec<OpenPort>, String> {
    let dev = state
        .store
        .devices()
        .await?
        .into_iter()
        .find(|d| d.mac == mac)
        .ok_or("Unknown device")?;
    let ports = check_device_ports(&app, &dev).await?;
    let _ = app.emit("dashboard-updated", ());
    Ok(ports)
}

/// Removes a device and its history ("Forget this device").
#[tauri::command]
pub async fn forget_device(state: State<'_, AppState>, mac: String) -> Result<(), String> {
    if mac == "THIS-PC" {
        return Err("This PC can't be forgotten".into());
    }
    state.store.forget(&mac).await
}

/// Every address a device has had.
#[tauri::command]
pub async fn ip_history(state: State<'_, AppState>, mac: String) -> Result<Vec<IpSpan>, String> {
    state.store.ip_history(&mac).await
}

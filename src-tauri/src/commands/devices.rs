//! Commands about single devices and alerts: names, "I know this one", watching, forgetting, open services.

use crate::checks::devices::check_device_ports;
use crate::model;
use crate::tray::update_tray;
use crate::AppState;
use model::{Device, IpSpan, OpenPort};
use tauri::{AppHandle, Emitter, State};

/// Give a device a name you'll recognize. Empty or null resets it.
#[tauri::command]
pub async fn set_nickname(state: State<'_, AppState>, mac: String, name: Option<String>) -> Result<(), String> {
    state.store.set_nickname(&mac, name).await
}

/// "That's mine": stops showing a device as new.
#[tauri::command]
pub async fn mark_known(app: AppHandle, state: State<'_, AppState>, mac: String) -> Result<(), String> {
    state.store.mark_known(&mac).await?;
    update_tray(&app, &state.store.status().await.unwrap_or_default()).await;
    Ok(())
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
    let devices = state.store.devices().await?;
    let dev = devices.iter().find(|d| d.mac == mac).ok_or("Unknown device")?;
    // its last address may be nobody's now, or another device's
    if !in_latest_scan(dev, &devices) {
        return Err("it isn't on the Wi-Fi right now.".into());
    }
    let ports = check_device_ports(&app, dev).await?;
    let _ = app.emit("dashboard-updated", ());
    Ok(ports)
}

/// Removes a device and its history ("Forget this device").
#[tauri::command]
pub async fn forget_device(app: AppHandle, state: State<'_, AppState>, mac: String) -> Result<(), String> {
    if mac == "THIS-PC" {
        return Err("This PC can't be forgotten".into());
    }
    state.store.forget(&mac).await?;
    update_tray(&app, &state.store.status().await.unwrap_or_default()).await;
    Ok(())
}

/// Every address a device has had.
#[tauri::command]
pub async fn ip_history(state: State<'_, AppState>, mac: String) -> Result<Vec<IpSpan>, String> {
    state.store.ip_history(&mac).await
}

/// Whether a device answered the latest scan (this PC is in every one).
fn in_latest_scan(d: &Device, all: &[Device]) -> bool {
    all.iter().all(|x| x.last_seen <= d.last_seen)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_devices_from_the_latest_scan_are_checked() {
        let seen = |mac: &str, last_seen: f64| Device {
            mac: mac.into(),
            last_seen,
            ..Default::default()
        };
        let all = [seen("THIS-PC", 200.0), seen("TV", 200.0), seen("OLD-PHONE", 100.0)];
        assert_eq!(all.each_ref().map(|d| in_latest_scan(d, &all)), [true, true, false]);
    }
}

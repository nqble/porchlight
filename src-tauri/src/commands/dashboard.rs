//! The one command that returns everything the dashboard shows.

use crate::checks::internet::{merge_speed, online_view};
use crate::checks::router_network::{accepted_dhcp, kv_json};
use crate::checks::wifi::wifi_view;
use crate::model;
use crate::network::probe;
use crate::{now_ms, trace, AppState};
use model::Dashboard;
use std::sync::atomic::Ordering;
use tauri::{AppHandle, State};
use tauri_plugin_autostart::ManagerExt;

/// Everything the dashboard shows.
#[tauri::command]
pub async fn get_dashboard(app: AppHandle, state: State<'_, AppState>) -> Result<Dashboard, String> {
    trace("get_dashboard start");
    let settings = state.settings.lock().unwrap().clone();
    let d = Dashboard {
        status: state.store.status().await?,
        devices: state.store.devices().await?,
        scans: state.store.scans().await?,
        alerts: state.store.alerts(now_ms() - 30 * 24 * 3600 * 1000).await?,
        health: state.store.health(now_ms()).await?,
        daily: state.store.daily(180).await?,
        wifi: wifi_view(&state.store).await?,
        dns: {
            let router = state.store.status().await.map(|s| s.router).unwrap_or_default();
            state
                .store
                .get("dns")
                .await?
                .map(|d| {
                    d.split(',')
                        .filter(|x| !x.is_empty())
                        .map(|ip| probe::dns_name(ip, &router))
                        .collect()
                })
                .unwrap_or_default()
        },
        hosts_entries: state
            .store
            .get("hosts")
            .await?
            .map(|h| h.lines().filter(|l| !l.is_empty()).count() as u32)
            .unwrap_or(0),
        online: online_view(&state.store).await?,
        upnp: kv_json::<model::Upnp>(&state.store, "upnp")
            .await
            .unwrap_or_else(|| model::Upnp {
                state: "unchecked".into(),
                ..Default::default()
            }),
        dhcp: model::Dhcp {
            accepted: accepted_dhcp(&state.store).await?.into_iter().collect(),
            ..kv_json::<model::Dhcp>(&state.store, "dhcp")
                .await
                .unwrap_or_else(|| model::Dhcp {
                    state: "unchecked".into(),
                    ..Default::default()
                })
        },
        speed: merge_speed(
            state
                .store
                .get("speed-log")
                .await?
                .and_then(|j| serde_json::from_str(&j).ok())
                .unwrap_or_default(),
        ),
        slowest_scan_minutes: state.store.slowest_scans(now_ms(), settings.scan_minutes).await?,
        settings,
        version: app.package_info().version.to_string(),
        update: state.update.lock().unwrap().clone(),
        notes_due: state.notes_due.load(Ordering::Relaxed),
        autostart: app.autolaunch().is_enabled().unwrap_or(false),
        scanning: state.scanning.load(Ordering::Relaxed),
        speed_started: Some(state.speed_started.load(Ordering::Relaxed))
            .filter(|&t| t > 0)
            .map(|t| t as f64),
    };
    trace(&format!("get_dashboard done ({} scans)", d.scans.len()));
    Ok(d)
}

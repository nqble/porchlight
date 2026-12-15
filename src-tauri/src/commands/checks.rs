//! "Check now" buttons: a scan, the router's network checks, the online checks and the speed test.

use crate::checks::devices::run_scan;
use crate::checks::internet::{online_checks, speed_test};
use crate::checks::router_network::kv_json;
use crate::checks::router_network::router_network_now;
use crate::tray::update_tray;
use crate::AppState;
use crate::{debug, model};
use std::net::Ipv4Addr;
use tauri::{AppHandle, Emitter, Manager, State};

/// Scan right now (the "Scan now" button). Waits for a running scan instead of starting a second one.
#[tauri::command]
pub async fn scan_now(app: AppHandle) -> Result<(), String> {
    run_scan(&app).await
}

/// "Check now" on the router card: ports opened through the router, and who hands out addresses, right away.
#[tauri::command]
pub async fn check_router_network(app: AppHandle) -> Result<(), String> {
    let r = router_network_now(&app).await;
    update_tray(&app, &app.state::<AppState>().store.status().await.unwrap_or_default()).await;
    let _ = app.emit("dashboard-updated", ());
    r.map(|_| ())
}

/// "It's mine" on a device that hands out addresses (a Pi-hole, a NAS): it no longer alerts.
#[tauri::command]
pub async fn accept_dhcp_server(app: AppHandle, state: State<'_, AppState>, ip: String) -> Result<(), String> {
    let ip: Ipv4Addr = ip.parse().map_err(|_| "That isn't an address.".to_string())?;
    let s = &state.store;
    let mut ok: std::collections::BTreeSet<String> = s
        .get("dhcp-accepted")
        .await?
        .unwrap_or_default()
        .split(',')
        .filter(|x| !x.is_empty())
        .map(String::from)
        .collect();
    ok.insert(ip.to_string());
    s.set("dhcp-accepted", &ok.iter().cloned().collect::<Vec<_>>().join(","))
        .await?;
    s.dismiss_kind("dhcp-rogue").await?;
    let router = s.status().await.map(|st| st.router).unwrap_or_default();
    if let Some(mut v) = kv_json::<model::Dhcp>(s, "dhcp").await {
        if v.state == "rogue" && v.servers.iter().all(|x| ok.contains(x) || *x == router) {
            v.state = "ok".into();
        }
        s.set("dhcp", &serde_json::to_string(&v).map_err(|e| e.to_string())?)
            .await?;
    }
    debug::log(&app, &format!("address handout: {ip} accepted as yours"));
    update_tray(&app, &s.status().await.unwrap_or_default()).await;
    let _ = app.emit("dashboard-updated", ());
    Ok(())
}

/// "Check now" for the DNS and public-address checks.
#[tauri::command]
pub async fn run_online_checks(app: AppHandle) -> Result<(), String> {
    let ran = online_checks(&app).await;
    let _ = app.emit("dashboard-updated", ());
    if ran {
        Ok(())
    } else {
        Err("A speed test is running. Try again in a minute.".into())
    }
}

/// "Test now" for the speed test. Returns download and upload Mbps.
#[tauri::command]
pub async fn run_speed_test(app: AppHandle) -> Result<(f64, f64), String> {
    let r = speed_test(&app).await;
    let _ = app.emit("dashboard-updated", ());
    r
}

/// The pointer is on a button that opens the web browser: get ready, so the click doesn't wait.
#[tauri::command]
pub async fn prepare_browser() {
    crate::network::links::prepare();
}

/// Opens the page that explains an alert (docs/alerts/<topic>.md in the repository) in the web browser.
#[tauri::command]
pub async fn open_help(topic: String) -> Result<(), String> {
    crate::network::links::open_help(&topic)
}

/// Opens Porchlight's repository in the web browser.
#[tauri::command]
pub async fn open_repository() -> Result<(), String> {
    crate::network::links::open_repository()
}

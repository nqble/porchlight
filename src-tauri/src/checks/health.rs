//! The once-a-minute router and internet check (for the outage history), and the weekly summary file.

use crate::checks::internet::online_view;
use crate::checks::wifi::wifi_view;
use crate::network::probe;
use crate::notify::device_label;
use crate::{model, store};
use crate::{now_ms, AppState};
use model::SpeedPoint;
use std::net::Ipv4Addr;
use tauri::{AppHandle, Manager};

/// Router and internet check, once a minute.
pub(crate) async fn health_check(app: &AppHandle) {
    let state = app.state::<AppState>();
    let router: Option<Ipv4Addr> = state.store.status().await.ok().and_then(|s| s.router.parse().ok());
    if let Ok((r, i)) = tauri::async_runtime::spawn_blocking(move || probe::health(router)).await {
        let _ = state.store.record_health(now_ms(), r, i).await;
    }
}

/// Last 7 days in one file (wifi-week.json in the data folder), for scripts or reports of your own.
pub(crate) async fn write_week_summary(app: &AppHandle) -> Result<(), String> {
    use serde_json::json;
    let state = app.state::<AppState>();
    let now = now_ms();
    let week = now - 7 * 24 * 3600 * 1000;
    let iso = |t: f64| {
        chrono::DateTime::from_timestamp_millis(t as i64)
            .map(|d| d.with_timezone(&chrono::Local).format("%Y-%m-%dT%H:%M:%S").to_string())
    };
    let status = state.store.status().await?;
    let devices = state.store.devices().await?;
    let health = state.store.health(now).await?;
    let alerts = state.store.alerts(week).await?;
    let baseline = state.store.baseline_end().await?;
    let w = wifi_view(&state.store).await?;
    let sig: Vec<f64> = w.history.iter().filter_map(|p| p.signal).collect();
    let wifi_json = json!({ "state": w.state, "homeSsid": w.home_ssid, "nearby": w.nearby.len(),
        "avgSignal": (!sig.is_empty()).then(|| (sig.iter().sum::<f64>() / sig.len() as f64).round()) });
    let dns_names: Option<Vec<String>> = state.store.get("dns").await?.map(|d| {
        d.split(',')
            .filter(|x| !x.is_empty())
            .map(|ip| probe::dns_name(ip, &status.router))
            .collect()
    });
    let name = |mac: &Option<String>| {
        mac.as_ref()
            .and_then(|m| devices.iter().find(|d| &d.mac == m))
            .map(device_label)
    };
    let v = json!({
        "generated": iso(now as f64),
        "network": status.network,
        "router": status.router,
        "devicesTotal": devices.len(),
        "devicesThisWeek": devices.iter().filter(|d| d.last_seen as i64 >= week).count(),
        "newDevices": devices.iter().filter(|d| d.first_seen as i64 >= week.max(baseline) && d.mac != "THIS-PC")
            .map(|d| json!({ "name": device_label(d), "ip": d.ip, "firstSeen": iso(d.first_seen), "known": !d.is_new })).collect::<Vec<_>>(),
        "alerts": alerts.iter().filter(|a| a.kind != "arrival").map(|a| json!({
            "time": iso(a.t), "kind": a.kind, "device": name(&a.mac), "title": a.title, "body": a.body, "dismissed": a.dismissed,
            "security": store::SECURITY_KINDS.contains(&a.kind.as_str()) })).collect::<Vec<_>>(),
        "riskyDevices": devices.iter().filter(|d| d.ports.as_ref().is_some_and(|p| p.iter().any(|p| p.risky)))
            .map(|d| json!({ "name": device_label(d), "ip": d.ip,
                "services": d.ports.as_ref().map(|p| p.iter().filter(|p| p.risky).map(|p| format!("{} (port {})", p.service, p.port)).collect::<Vec<_>>()) })).collect::<Vec<_>>(),
        "checkedDevices": devices.iter().filter(|d| d.ports_checked.is_some()).count(),
        "wifi": wifi_json,
        "dns": dns_names,
        "dnsSkippedTo": online_view(&state.store).await?.dns_skipped_to,
        "provider": online_view(&state.store).await?.provider,
        "speedMbps": state.store.get("speed-log").await?.and_then(|j| serde_json::from_str::<Vec<SpeedPoint>>(&j).ok()).and_then(|l| l.last().map(|p| p.mbps)),
        "speedUpMbps": state.store.get("speed-log").await?.and_then(|j| serde_json::from_str::<Vec<SpeedPoint>>(&j).ok()).and_then(|l| l.last().and_then(|p| p.up)),
        "internetUptime": health.internet_uptime,
        "routerUptime": health.router_uptime,
        "internetTypicalMs": health.internet_typical_ms,
        "outages": health.outages.iter().map(|o| json!({ "start": iso(o.start), "end": iso(o.end),
            "minutes": ((o.end - o.start) / 60000.0).round(), "what": o.what, "ongoing": o.ongoing })).collect::<Vec<_>>(),
    });
    let tmp = state.data_dir.join("wifi-week.json.tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(&v).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, state.data_dir.join("wifi-week.json")).map_err(|e| e.to_string())
}

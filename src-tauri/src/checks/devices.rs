//! The scan every 15 minutes (or on "Scan now"): who is on the network, who joined, and the checks that follow
//! a scan. The sweep itself is `network/scan.rs`; alerts and notifications go through `store.rs` and `notify.rs`.

use crate::checks::dns::dns_check;
use crate::checks::health::write_week_summary;
use crate::checks::router_network::{dhcp_check, upnp_check};
use crate::checks::wifi::wifi_check;
use crate::network::{probe, scan};
use crate::notify::{device_label, notify, show_note};
use crate::tray::update_tray;
use crate::{debug, model, store};
use crate::{now_ms, trim_memory, AppState};
use model::{Device, OpenPort};
use std::net::Ipv4Addr;
use std::sync::atomic::Ordering;
use tauri::{AppHandle, Emitter, Manager};

pub(crate) async fn run_scan(app: &AppHandle) -> Result<(), String> {
    let state = app.state::<AppState>();
    let _guard = state.scan_lock.lock().await;
    state.scanning.store(true, Ordering::Relaxed);
    let _ = app.emit("dashboard-updated", ());
    let r = scan_once(app).await;
    // cleared on every path, including errors, so the header never stays on "Scanning…"
    state.scanning.store(false, Ordering::Relaxed);
    if let Err(e) = &r {
        debug::log(app, &format!("scan FAILED after the sweep: {e}"));
        // show it in the app and the tray, instead of an old "last scan" and a green verdict
        let mut status = state.store.status().await.unwrap_or_default();
        status.scan_error = Some(format!("The scan couldn't be saved: {e}"));
        let _ = state.store.save_status(&status).await;
        update_tray(app, &status).await;
    }
    let _ = app.emit("dashboard-updated", ());
    r
}

pub(crate) async fn scan_once(app: &AppHandle) -> Result<(), String> {
    let state = app.state::<AppState>();
    let started = now_ms();
    let vendor_file = state.vendor_file.clone();
    let result = tauri::async_runtime::spawn_blocking(
        move || -> Result<(scan::NetInfo, Vec<scan::Found>, Vec<String>), String> {
            let con = wmi::WMIConnection::new().map_err(|e| format!("Windows (WMI): {e}"))?;
            let info = scan::net_info(&con)?;
            let found = scan::sweep(&info, &vendor_file);
            let dns = probe::dns_servers(&con);
            Ok((info, found, dns))
        },
    )
    .await
    .map_err(|e| e.to_string())?;

    let t = now_ms();
    let mut status = state.store.status().await.unwrap_or_default();
    status.generated = t as f64;
    match &result {
        Ok((_, found, _)) => debug::log(
            app,
            &format!("scan: {} devices answered in {} ms", found.len(), t - started),
        ),
        Err(e) => debug::log(app, &format!("scan FAILED: {e}")),
    }
    match result {
        Ok((info, found, dns)) => {
            status.scan_error = None;
            status.network = info.network.clone();
            status.router = info.router.to_string();
            status.my_ip = info.my_ip.to_string();
            let gap = store::gap_ms(state.settings.lock().unwrap().scan_minutes);
            let res = state.store.record_scan(t, &found, gap).await?;
            for d in &res.new {
                let who = d
                    .name
                    .clone()
                    .or(d.vendor.clone().map(|v| format!("A {v} device")))
                    .unwrap_or_else(|| "An unknown device".into());
                if state.settings.lock().unwrap().notify_new {
                    show_note(
                        app,
                        "New device on your Wi-Fi",
                        &format!("{who} joined ({}). If you don't recognize it, open Porchlight.", d.ip),
                    );
                }
            }
            router_guard(app, t, info.router, &found).await;
            dns_check(app, t, &dns, &info.router.to_string()).await;
            upnp_check(app, t, info.my_ip, info.router, false).await;
            dhcp_check(app, t, &info, false).await;
            let network = tauri::async_runtime::spawn_blocking(probe::connected_network)
                .await
                .ok()
                .flatten();
            let _ = state
                .store
                .set("connected-network", network.as_deref().unwrap_or(""))
                .await;
            if state.settings.lock().unwrap().wifi_listen {
                wifi_check(app, t).await;
            }
            let devices = state.store.devices().await.unwrap_or_default();
            after_joins(app, t, &res.joined, &devices).await;
            // open-services check: new devices now, everything else once a week (a few per scan)
            let online: Vec<(String, String)> = found.iter().map(|f| (f.mac.clone(), f.ip.clone())).collect();
            for (mac, _) in state
                .store
                .due_port_checks(&online, &info.router.to_string(), t, 6)
                .await
                .unwrap_or_default()
            {
                if let Some(d) = devices.iter().find(|d| d.mac == mac) {
                    let _ = check_device_ports(app, d).await;
                }
            }
        }
        Err(err) => status.scan_error = Some(err),
    }
    state.store.save_status(&status).await?;
    let _ = state.store.update_daily(t).await;
    if let Err(err) = write_week_summary(app).await {
        eprintln!("weekly summary: {err}");
    }
    update_tray(app, &status).await;
    if !app
        .get_webview_window("main")
        .is_some_and(|w| w.is_visible().unwrap_or(false))
    {
        trim_memory();
    }
    Ok(())
}

/// Router impersonation check (ARP spoofing): another address answering with the router's hardware address,
/// or the router's hardware address changing.
pub(crate) async fn router_guard(app: &AppHandle, t: i64, router: Ipv4Addr, found: &[scan::Found]) {
    let state = app.state::<AppState>();
    let rip = router.to_string();
    let Some(rmac) = found.iter().find(|f| f.ip == rip).map(|f| f.mac.clone()) else {
        return;
    };
    for f in found
        .iter()
        .filter(|f| f.mac == rmac && f.ip != rip && f.mac != "THIS-PC")
    {
        let body = format!(
            "The device at {} answers with your router's hardware address ({rmac}). Someone on your Wi-Fi may be trying to \
             listen in on your traffic. Turn off devices you don't recognize and change the Wi-Fi password.",
            f.ip
        );
        if state
            .store
            .add_alert(
                t,
                "router-spoof",
                Some(&f.mac),
                "Something is pretending to be your router",
                &body,
            )
            .await
            .unwrap_or(false)
        {
            notify(app, "Something is pretending to be your router", &body);
        }
    }
    if let Some(body) = identity_change(&state.store, t, &rip, &rmac).await {
        notify(app, IDENTITY_TITLE, &body);
    }
}

const IDENTITY_TITLE: &str = "Your router's identity changed";

/// Compares the router with the one saved, and saves an alert when it has the same address but other hardware. Returns
/// the alert's text when there is a new one to notify. When the database can't be read or written, the saved router
/// stays, so the change is reported at the next scan.
async fn identity_change(store: &store::Store, t: i64, rip: &str, rmac: &str) -> Option<String> {
    let old = store.get("router-id").await.ok()?;
    let key = format!("{rip}|{rmac}");
    if old.as_ref() == Some(&key) {
        return None;
    }
    let mut new = None;
    let before = old.as_deref().and_then(|o| o.split_once('|'));
    if let Some((_, omac)) = before.filter(|(oip, _)| *oip == rip) {
        let body = format!(
            "Your router's hardware address changed from {omac} to {rmac}. That's expected if you got a new router \
             or your internet provider replaced it. If not, a device may be impersonating it."
        );
        let saved = store
            .add_alert(t, "router-changed", Some(rmac), IDENTITY_TITLE, &body)
            .await
            .ok()?;
        new = saved.then_some(body);
    }
    let _ = store.set("router-id", &key).await;
    new
}

/// Arrival alerts for watched devices, and the unusual-hour check, for devices that just came back.
pub(crate) async fn after_joins(app: &AppHandle, t: i64, joined: &[String], devices: &[Device]) {
    use chrono::Timelike;
    let state = app.state::<AppState>();
    let now = chrono::Local::now();
    let today_start = now
        .date_naive()
        .and_hms_opt(0, 0, 0)
        .and_then(|m| m.and_local_timezone(chrono::Local).earliest())
        .map_or(t, |m| m.timestamp_millis());
    for mac in joined {
        let Some(d) = devices.iter().find(|d| &d.mac == mac) else {
            continue;
        };
        let name = device_label(d);
        if d.watch {
            let body = format!("{name} joined your Wi-Fi at {}.", now.format("%-I:%M %p"));
            // every arrival is notified; the history keeps one per day
            let _ = state
                .store
                .add_alert(t, "arrival", Some(mac), &format!("{name} is on the Wi-Fi"), &body)
                .await;
            if state.settings.lock().unwrap().notify_watched {
                show_note(app, &format!("{name} is on the Wi-Fi"), &body);
            }
        }
        // night hours only (12-6 AM), and only for devices with at least 4 earlier days of history
        if now.hour() < 6 && mac != "THIS-PC" {
            if let Ok((days, seen)) = state.store.hour_history(mac, now.hour(), today_start).await {
                if days >= 4 && !seen {
                    let body = format!(
                        "{name} joined at {}, a time it hasn't been on the Wi-Fi in the past week. If nobody in the house is \
                         using it, check who has your Wi-Fi password.",
                        now.format("%-I:%M %p")
                    );
                    if state
                        .store
                        .add_alert(
                            t,
                            "unusual-time",
                            Some(mac),
                            &format!("{name} joined at an unusual time"),
                            &body,
                        )
                        .await
                        .unwrap_or(false)
                    {
                        notify(app, &format!("{name} joined at an unusual time"), &body);
                    }
                }
            }
        }
    }
}

/// Checks one device's open services, saves the result, and alerts on risky ones.
pub(crate) async fn check_device_ports(app: &AppHandle, d: &Device) -> Result<Vec<OpenPort>, String> {
    let state = app.state::<AppState>();
    let ip: Ipv4Addr = d.ip.parse().map_err(|_| "This device has no usable address")?;
    let ports = tauri::async_runtime::spawn_blocking(move || probe::open_ports(ip))
        .await
        .map_err(|e| e.to_string())?;
    let t = now_ms();
    state.store.set_ports(&d.mac, &ports, t).await?;
    let risky: Vec<&str> = ports.iter().filter(|p| p.risky).map(|p| p.service.as_str()).collect();
    if !risky.is_empty() {
        let name = device_label(d);
        let body = format!(
            "{name} ({}) has {} open. Attackers look for this on home networks.",
            d.ip,
            risky.join(" and ")
        );
        if state
            .store
            .add_alert(
                t,
                "risky-ports",
                Some(&d.mac),
                &format!("{name} has a risky service open"),
                &body,
            )
            .await
            .unwrap_or(false)
        {
            notify(app, &format!("{name} has a risky service open"), &body);
        }
        update_tray(app, &state.store.status().await.unwrap_or_default()).await;
    }
    Ok(ports)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The most serious alert there is: when the database is busy at that moment, it is raised at the next scan.
    #[test]
    fn a_router_change_that_could_not_be_saved_is_reported_later() {
        tauri::async_runtime::block_on(async {
            let s = store::temp_store("router-id").await;
            let router = "192.168.1.1";
            assert!(identity_change(&s, 1, router, "AA").await.is_none(), "learned");
            s.break_alerts(true).await;
            assert!(identity_change(&s, 2, router, "BB").await.is_none());
            s.break_alerts(false).await;
            assert!(identity_change(&s, 3, router, "BB").await.is_some(), "reported now");
            assert!(identity_change(&s, 4, router, "BB").await.is_none(), "once");
        });
    }
}

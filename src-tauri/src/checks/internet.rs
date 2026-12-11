//! The checks that go off the home network (both start off; Settings turns them on): which public address and
//! provider the internet sees, which DNS servers really answer (`network/online.rs`), and the speed test.

use crate::network::online;
use crate::notify::notify;
use crate::{debug, model, store};
use crate::{now_ms, AppState};
use model::{Online, PublicChange, SpeedPoint};
use std::sync::atomic::Ordering;
use tauri::{AppHandle, Emitter, Manager};

pub(crate) const MULLVAD_PREFIXES: [&str; 2] = ["194.242.2.", "2a07:e340:"];

/// Privacy check every 6 hours, speed test once a night. Runs after each scan when due.
pub(crate) async fn periodic_net(app: &AppHandle) {
    use chrono::Timelike;
    let state = app.state::<AppState>();
    let s = state.settings.lock().unwrap().clone();
    let now = now_ms();
    let last_online = state
        .store
        .get("online-checked")
        .await
        .ok()
        .flatten()
        .and_then(|v| v.parse::<i64>().ok())
        .unwrap_or(0);
    let last_speed = state
        .store
        .get("speed-checked")
        .await
        .ok()
        .flatten()
        .and_then(|v| v.parse::<i64>().ok())
        .unwrap_or(0);
    let last_try = state
        .store
        .get("speed-tried")
        .await
        .ok()
        .flatten()
        .and_then(|v| v.parse::<i64>().ok())
        .unwrap_or(0);
    // privacy check every 6 hours (two small requests); speed test once a night, 2-5 AM (under 1 GB per test,
    // and nobody is using the line then)
    if s.online_checks && now - last_online > 6 * 3600 * 1000 {
        online_checks(app).await;
    }
    let h = chrono::Local::now().hour();
    // a failed test (no internet for a moment) is tried again an hour later, still within the night
    if s.speed_test && (2..=5).contains(&h) && now - last_speed > 20 * 3600 * 1000 && now - last_try > 3600 * 1000 {
        let _ = speed_test(app).await;
    }
}

/// Returns false when it couldn't run because a speed test (or another check) is running.
pub(crate) async fn online_checks(app: &AppHandle) -> bool {
    let state = app.state::<AppState>();
    if state.net_busy.swap(true, Ordering::SeqCst) {
        return false;
    }
    let s = &state.store;
    let t = now_ms();
    let public = tauri::async_runtime::spawn_blocking(online::public_info)
        .await
        .map_err(|e| e.to_string())
        .and_then(|r| r);
    let dns = tauri::async_runtime::spawn_blocking(online::dns_check)
        .await
        .map_err(|e| e.to_string())
        .and_then(|r| r);
    let mut o: Online = s
        .get("online")
        .await
        .ok()
        .flatten()
        .and_then(|j| serde_json::from_str(&j).ok())
        .unwrap_or_default();
    o.checked = Some(t as f64);
    o.error = None;
    match public {
        Ok(p) => {
            let mut changes: Vec<PublicChange> = s
                .get("public-changes")
                .await
                .ok()
                .flatten()
                .and_then(|j| serde_json::from_str(&j).ok())
                .unwrap_or_default();
            let prev = changes.first().cloned();
            if prev.as_ref().is_none_or(|c| c.ip != p.ip || c.provider != p.provider) {
                if let Some(prev) = &prev {
                    if prev.provider != p.provider && !p.provider.is_empty() {
                        let body = format!(
                            "Your internet now reaches the world through {} instead of {}. Fine if you turned on a VPN or changed \
                             providers; if not, something may be rerouting your traffic. Ask someone who knows networks to take a look.", p.provider, prev.provider);
                        if s.add_alert(t, "isp-changed", None, "Your internet provider looks different", &body)
                            .await
                            .unwrap_or(false)
                        {
                            notify(app, "Your internet provider looks different", &body);
                        }
                    }
                }
                changes.insert(
                    0,
                    PublicChange {
                        t: t as f64,
                        ip: p.ip.clone(),
                        provider: p.provider.clone(),
                    },
                );
                changes.truncate(20);
                let _ = s
                    .set("public-changes", &serde_json::to_string(&changes).unwrap_or_default())
                    .await;
            }
            o.public_ip = Some(p.ip);
            o.provider = Some(p.provider);
            o.location = Some(p.location);
        }
        Err(e) => o.error = Some(format!("Couldn't reach am.i.mullvad.net ({e}).")),
    }
    match dns {
        Ok(list) if !list.is_empty() => {
            let all = list.iter().all(|d| d.mullvad);
            o.dns_mullvad = Some(all);
            let pc_uses_mullvad = s
                .get("dns")
                .await
                .ok()
                .flatten()
                .is_some_and(|d| MULLVAD_PREFIXES.iter().any(|m| d.contains(m)));
            if pc_uses_mullvad && !all {
                let who: Vec<String> = list
                    .iter()
                    .filter(|d| !d.mullvad)
                    .map(|d| {
                        if d.organization.is_empty() {
                            d.name.clone()
                        } else {
                            d.organization.clone()
                        }
                    })
                    .collect();
                let body = format!(
                    "This PC is set to look up websites through Mullvad, but some lookups were answered by {}. A VPN, browser \
                     setting or app may be going around it. Ask someone who knows networks to take a look.", who.join(", "));
                if s.add_alert(t, "dns-leak", None, "Your private DNS is being bypassed", &body)
                    .await
                    .unwrap_or(false)
                {
                    notify(app, "Your private DNS is being bypassed", &body);
                }
            }
            o.dns_servers = list;
        }
        Ok(_) => {}
        Err(e) => {
            if o.error.is_none() {
                o.error = Some(format!("The DNS check didn't answer ({e})."));
            }
        }
    }
    debug::log(
        app,
        &format!(
            "privacy check: provider {:?}, DNS via Mullvad {:?}{}",
            o.provider,
            o.dns_mullvad,
            o.error.as_ref().map(|e| format!(", error {e}")).unwrap_or_default()
        ),
    );
    let _ = s.set("online", &serde_json::to_string(&o).unwrap_or_default()).await;
    let _ = s.set("online-checked", &t.to_string()).await;
    state.net_busy.store(false, Ordering::SeqCst);
    true
}

pub(crate) async fn online_view(s: &store::Store) -> Result<Online, String> {
    let mut o: Online = s
        .get("online")
        .await?
        .and_then(|j| serde_json::from_str(&j).ok())
        .unwrap_or_default();
    o.changes = s
        .get("public-changes")
        .await?
        .and_then(|j| serde_json::from_str(&j).ok())
        .unwrap_or_default();
    Ok(o)
}

pub(crate) async fn speed_test(app: &AppHandle) -> Result<(f64, f64), String> {
    let state = app.state::<AppState>();
    if state.net_busy.swap(true, Ordering::SeqCst) {
        return Err("Another check is running; try again in a minute.".into());
    }
    let exe = state.data_dir.join("ookla").join("speedtest.exe");
    let server = state
        .store
        .get("speed-server")
        .await
        .ok()
        .flatten()
        .and_then(|v| v.parse::<i64>().ok());
    state.speed_started.store(now_ms(), Ordering::Relaxed);
    let _ = app.emit("dashboard-updated", ());
    let r = tauri::async_runtime::spawn_blocking(move || online::speed_test(&exe, server))
        .await
        .map_err(|e| e.to_string())
        .and_then(|r| r);
    state.speed_started.store(0, Ordering::Relaxed);
    state.net_busy.store(false, Ordering::SeqCst);
    let t = now_ms();
    // "checked" only when it worked; "tried" every time (so a failure is retried later, not 20 hours later)
    let _ = state.store.set("speed-tried", &t.to_string()).await;
    if r.is_ok() {
        let _ = state.store.set("speed-checked", &t.to_string()).await;
    }
    match &r {
        Ok(x) => debug::log(
            app,
            &format!(
                "speed test (Ookla): {} down, {} up, ping {:?} ms, server {:?}",
                x.down, x.up, x.ping, x.server
            ),
        ),
        Err(e) => debug::log(app, &format!("speed test FAILED: {e}")),
    }
    if r.is_err() {
        let _ = app.emit("dashboard-updated", ());
    }
    let x = r?;
    let (down, up) = (x.down, x.up);
    let mut log: Vec<SpeedPoint> = state
        .store
        .get("speed-log")
        .await
        .ok()
        .flatten()
        .and_then(|j| serde_json::from_str(&j).ok())
        .unwrap_or_default();
    // remember a server that measures (near) the fastest seen, and use it from now on
    let best = log.iter().map(|p| p.mbps).fold(0.0, f64::max);
    if let Some(id) = x.server_id {
        if down >= best * 0.9 {
            let _ = state.store.set("speed-server", &id.to_string()).await;
        }
    }
    log.push(SpeedPoint {
        t: t as f64,
        mbps: down,
        up: Some(up),
        ping: x.ping,
        jitter: x.jitter,
        server: x.server,
        url: x.url,
    });
    let mut log = merge_speed(log);
    let skip = log.len().saturating_sub(60);
    log.drain(..skip);
    state
        .store
        .set("speed-log", &serde_json::to_string(&log).unwrap_or_default())
        .await?;
    let _ = app.emit("dashboard-updated", ());
    Ok((down, up))
}

/// Tests run within 30 minutes of each other count as one, so pressing "Test now" a few times doesn't fill
/// the chart with repeats. The fastest one is kept: a slower repeat usually means something else was using the
/// line (a big download) or a weaker server, not that the internet got slower. Impossible values are dropped.
pub(crate) fn merge_speed(log: Vec<SpeedPoint>) -> Vec<SpeedPoint> {
    let mut out: Vec<SpeedPoint> = Vec::new();
    let sane = |m: f64| m.is_finite() && m > 0.0 && m < 100_000.0;
    for p in log.into_iter().filter(|p| sane(p.mbps) && p.up.is_none_or(sane)) {
        match out.last_mut() {
            Some(last) if p.t - last.t < 30.0 * 60_000.0 => {
                if p.mbps > last.mbps {
                    *last = p
                }
            }
            _ => out.push(p),
        }
    }
    out
}

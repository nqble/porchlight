//! The checks that go off the home network (both start off; Settings turns them on): which public address and
//! provider the internet sees, which DNS servers really answer (`network/online.rs`), and the speed test.

use crate::checks::dns;
use crate::network::{online, probe};
use crate::notify::{notify, report_change};
use crate::store::Change;
use crate::{debug, model, store};
use crate::{now_ms, AppState};
use model::{Online, PublicChange, SpeedPoint};
use std::sync::atomic::Ordering;
use tauri::{AppHandle, Emitter, Manager};

/// Hours after the chosen start hour in which a missed speed test is still run (the PC asleep or offline then).
const SPEED_WINDOW_HOURS: u32 = 3;

/// Whether the speed test is due: within the window that starts at `start_hour`, `days` since the last test (less the
/// window, so the test doesn't drift later each time), and not tried in the last hour (a failure is retried hourly).
pub(crate) fn speed_due(hour_now: u32, start_hour: u32, days: u32, since_last_ms: i64, since_try_ms: i64) -> bool {
    const HOUR: i64 = 3600 * 1000;
    let in_window = (hour_now + 24 - start_hour) % 24 <= SPEED_WINDOW_HOURS;
    let gap = (i64::from(days.max(1)) * 24 - i64::from(SPEED_WINDOW_HOURS) - 1) * HOUR;
    in_window && since_last_ms > gap && since_try_ms > HOUR
}

const ONLINE_EVERY_MS: i64 = 6 * 3600 * 1000;
/// After a failed privacy check (no internet at that moment) the next one comes this soon.
const ONLINE_RETRY_MS: i64 = 3600 * 1000;

fn online_due(now: i64, counts_from: i64) -> bool {
    now - counts_from > ONLINE_EVERY_MS
}

/// The time the wait for the next privacy check counts from, for one that ran at `t`.
fn online_counts_from(t: i64, worked: bool) -> i64 {
    if worked {
        t
    } else {
        t - ONLINE_EVERY_MS + ONLINE_RETRY_MS
    }
}

/// Privacy check every 6 hours (an hour after a failed one); speed test on the schedule in Settings. Runs after each
/// scan when due.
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
    // privacy check every 6 hours (two small requests)
    if s.online_checks && (online_due(now, last_online) || dns_changed_since_check(&state.store).await) {
        online_checks(app).await;
    }
    let h = chrono::Local::now().hour();
    if s.speed_test && speed_due(h, s.speed_hour, s.speed_days, now - last_speed, now - last_try) {
        let _ = speed_test(app).await;
    }
}

/// Whether this PC's DNS changed after the last privacy check, so its answer about who does the lookups is out of date.
async fn dns_changed_since_check(s: &store::Store) -> bool {
    let set = s.get("dns").await.ok().flatten().unwrap_or_default();
    !set.is_empty() && online_view(s).await.is_ok_and(|o| o.dns_set != set)
}

/// The DNS addresses this PC is set to right now (the saved ones are up to two scans old).
fn dns_set_now() -> Vec<String> {
    wmi::WMIConnection::new()
        .map(|con| probe::dns_servers(&con))
        .unwrap_or_default()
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
    let (dns_set, dns) = tauri::async_runtime::spawn_blocking(|| (dns_set_now(), online::dns_check()))
        .await
        .unwrap_or_else(|e| (vec![], Err(e.to_string())));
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
                let mut reported = true;
                // the last provider with a name: some answers come without one
                if let Some(prev) = changes.iter().find(|c| !c.provider.is_empty()) {
                    if prev.provider != p.provider && !p.provider.is_empty() {
                        let body = format!(
                            "Your internet now reaches the world through {} instead of {}. Fine if you turned on a VPN or changed \
                             providers; if not, something may be rerouting your traffic.", p.provider, prev.provider);
                        let change = Change {
                            old: &prev.provider,
                            new: &p.provider,
                        };
                        reported = report_change(
                            app,
                            t,
                            "isp-changed",
                            change,
                            "Your internet provider looks different",
                            &body,
                        )
                        .await;
                    }
                }
                // an alert that couldn't be saved is tried again at the next check
                if reported {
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
            }
            o.public_ip = Some(p.ip);
            o.provider = Some(p.provider);
            o.location = Some(p.location);
        }
        Err(e) => o.error = Some(format!("Couldn't reach am.i.mullvad.net ({e}).")),
    }
    o.dns_set = dns_set.join(",");
    // an old answer must not stand next to new DNS settings: a failed check leaves "not checked"
    o.dns_servers = match dns {
        Ok(list) => list,
        Err(e) => {
            if o.error.is_none() {
                o.error = Some(format!("The DNS check didn't answer ({e})."));
            }
            vec![]
        }
    };
    (o.dns_expected, o.dns_skipped_to) = dns::compare(&dns_set, &o.dns_servers);
    if let (Some(expected), false) = (&o.dns_expected, o.dns_skipped_to.is_empty()) {
        let title = format!("Some website lookups skip {expected}");
        let body = format!(
            "This PC is set to look up websites through {expected}, but {} answered some lookups. If you use a VPN or a \
             filtering app, that is normal; if not, check the DNS settings in Windows.",
            o.dns_skipped_to.join(", ")
        );
        if s.add_alert(t, "dns-leak", None, &title, &body).await.unwrap_or(false) {
            notify(app, &title, &body);
        }
    }
    debug::log(
        app,
        &format!(
            "privacy check: provider {:?}, {}{}",
            o.provider,
            dns_summary(&o),
            o.error.as_ref().map(|e| format!(", error {e}")).unwrap_or_default()
        ),
    );
    let _ = s.set("online", &serde_json::to_string(&o).unwrap_or_default()).await;
    let counts_from = online_counts_from(t, o.error.is_none());
    let _ = s.set("online-checked", &counts_from.to_string()).await;
    state.net_busy.store(false, Ordering::SeqCst);
    true
}

/// One line for the log: who answers the lookups, and whether that is the DNS this PC is set to.
pub(crate) fn dns_summary(o: &Online) -> String {
    let answered: Vec<&str> = o.dns_servers.iter().map(|d| d.organization.as_str()).collect();
    format!(
        "DNS answered by {answered:?}, expected {:?}, skipped to {:?}",
        o.dns_expected, o.dns_skipped_to
    )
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
    state.speed_started.store(now_ms(), Ordering::Relaxed);
    let _ = app.emit("dashboard-updated", ());
    let r = tauri::async_runtime::spawn_blocking(crate::network::speedtest::speed_test)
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
                "speed test: {} down, {} up, ping {:?} ms, {:?}",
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
    log.push(SpeedPoint {
        t: t as f64,
        mbps: down,
        up: Some(up),
        ping: x.ping,
        jitter: x.jitter,
        server: x.server,
        url: None,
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

#[cfg(test)]
mod tests {
    use super::{online_counts_from, online_due, speed_due};
    const H: i64 = 3600 * 1000;

    #[test]
    fn runs_in_the_chosen_window() {
        assert!(speed_due(2, 2, 1, 30 * H, 2 * H));
        assert!(speed_due(5, 2, 1, 30 * H, 2 * H), "the PC woke up late");
        assert!(!speed_due(6, 2, 1, 30 * H, 2 * H), "past the window");
        assert!(!speed_due(1, 2, 1, 30 * H, 2 * H));
        assert!(speed_due(1, 23, 1, 30 * H, 2 * H), "a window across midnight");
        assert!(!speed_due(3, 23, 1, 30 * H, 2 * H));
    }

    #[test]
    fn waits_the_chosen_days() {
        assert!(!speed_due(2, 2, 1, 10 * H, 2 * H), "already tested today");
        assert!(
            speed_due(2, 2, 1, 21 * H, 2 * H),
            "yesterday's test ran late in its window"
        );
        assert!(!speed_due(2, 2, 3, 48 * H, 2 * H));
        assert!(speed_due(2, 2, 3, 71 * H, 2 * H));
        assert!(!speed_due(2, 2, 7, 6 * 24 * H, 2 * H));
        assert!(speed_due(2, 2, 7, 7 * 24 * H - 3 * H, 2 * H));
    }

    #[test]
    fn privacy_check_is_retried_an_hour_after_a_failure() {
        let ok = online_counts_from(100 * H, true);
        assert!(!online_due(105 * H, ok) && online_due(107 * H, ok));
        let failed = online_counts_from(100 * H, false);
        assert!(!online_due(100 * H + H / 2, failed) && online_due(102 * H, failed));
    }

    #[test]
    fn retries_a_failure_an_hour_later() {
        assert!(!speed_due(3, 2, 1, 30 * H, H / 2));
        assert!(speed_due(3, 2, 1, 30 * H, H + 1));
    }
}

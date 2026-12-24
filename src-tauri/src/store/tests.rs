//! Tests of the database rules (scans.rs, alerts.rs, history.rs), each on its own temporary file.

use super::*;
use chrono::TimeZone;

const M: i64 = 60 * 1000;
const DAY: i64 = 24 * 60 * M;
/// Any fixed moment, for tests where the time of day doesn't matter.
const T0: i64 = 1_800_000_000_000;

pub(crate) async fn temp_store(name: &str) -> Store {
    let p = std::env::temp_dir().join(format!("porchlight-test-{name}-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&p);
    Store::open(&p).await.unwrap()
}

impl Store {
    /// Makes saving an alert fail, as when another program holds the file.
    pub(crate) async fn break_alerts(&self, on: bool) {
        let sql = if on {
            "CREATE TRIGGER no_alerts BEFORE INSERT ON alerts BEGIN SELECT RAISE(ABORT, 'busy'); END;"
        } else {
            "DROP TRIGGER no_alerts;"
        };
        self.conn.execute_batch(sql).await.unwrap();
    }
}

fn dev(mac: &str, ip: &str) -> Found {
    Found {
        mac: mac.into(),
        ip: ip.into(),
        name: None,
        vendor: None,
    }
}

/// One scan every 15 minutes' settings, with these devices (hardware address, address) answering.
async fn scan(s: &Store, t: i64, found: &[(&str, &str)]) -> ScanResult {
    let found: Vec<Found> = found.iter().map(|(mac, ip)| dev(mac, ip)).collect();
    s.record_scan(t, &found, gap_ms(15)).await.unwrap()
}

/// A local time in December 2026.
fn december(day: u32, hour: u32) -> i64 {
    let t = chrono::Local.with_ymd_and_hms(2026, 12, day, hour, 0, 0);
    t.unwrap().timestamp_millis()
}

const PHONE: (&str, &str) = ("AA:00:00:00:00:01", "192.168.1.10");
const TV: (&str, &str) = ("AA:00:00:00:00:02", "192.168.1.11");
const PC: (&str, &str) = ("THIS-PC", "192.168.1.20");

// ---------- scans ----------

/// With "scan every hour" in Settings, scans are 60 minutes apart. A device away for two scans and back
/// on the third has joined (that drives "tell me when it joins").
#[test]
fn joins_are_seen_with_hourly_scans() {
    tauri::async_runtime::block_on(async {
        let s = temp_store("hourly").await;
        for (m, found) in [(0, vec![PHONE, TV]), (60, vec![PHONE]), (120, vec![PHONE])] {
            let found: Vec<Found> = found.iter().map(|(mac, ip)| dev(mac, ip)).collect();
            s.record_scan(T0 + m * M, &found, gap_ms(60)).await.unwrap();
        }
        let back = [dev(PHONE.0, PHONE.1), dev(TV.0, TV.1)];
        let r = s.record_scan(T0 + 180 * M, &back, gap_ms(60)).await.unwrap();
        assert_eq!(
            r.joined,
            vec![TV.0.to_string()],
            "device back after two missed hourly scans should count as joined"
        );
    });
}

/// "Scan now" pressed a few times, or scans every 5 minutes: a phone that missed two of them hasn't left and
/// come back.
#[test]
fn a_short_nap_is_not_an_arrival() {
    tauri::async_runtime::block_on(async {
        let s = temp_store("nap").await;
        scan(&s, T0, &[PHONE, PC]).await;
        scan(&s, T0 + M, &[PC]).await;
        scan(&s, T0 + 2 * M, &[PC]).await;
        let r = scan(&s, T0 + 3 * M, &[PHONE, PC]).await;
        assert_eq!(r.joined, Vec::<String>::new());
    });
}

/// One device answering on two addresses (a router with a guest network) is one arrival, and keeps the address it
/// already had, whichever answer came last.
#[test]
fn a_device_with_two_addresses_keeps_its_own() {
    tauri::async_runtime::block_on(async {
        let s = temp_store("two-ips").await;
        for m in [0, 15, 30] {
            scan(&s, T0 + m * M, &[PC]).await;
        }
        let (one, two) = (("BB", "192.168.1.1"), ("BB", "192.168.1.200"));
        let r = scan(&s, T0 + 45 * M, &[PC, one, two]).await;
        assert_eq!((r.new.len(), r.joined.len()), (1, 0));
        for (m, order) in [(60, [PC, two, one]), (75, [PC, one, two])] {
            scan(&s, T0 + m * M, &order).await;
            let devices = s.devices().await.unwrap();
            assert_eq!(devices.iter().find(|d| d.mac == "BB").unwrap().ip, "192.168.1.1");
        }
        // it really moved: the old address no longer answers
        scan(&s, T0 + 90 * M, &[PC, two]).await;
        let devices = s.devices().await.unwrap();
        assert_eq!(devices.iter().find(|d| d.mac == "BB").unwrap().ip, "192.168.1.200");
    });
}

/// A failure in the middle of saving a scan must not leave the database stuck in an unfinished
/// transaction, or every later scan fails until the app restarts.
#[test]
fn a_failed_scan_does_not_block_later_scans() {
    tauri::async_runtime::block_on(async {
        let s = temp_store("rollback").await;
        s.conn.execute_batch("CREATE TRIGGER boom BEFORE INSERT ON ip_history WHEN NEW.ip = '6.6.6.6' BEGIN SELECT RAISE(ABORT, 'boom'); END;").await.unwrap();
        assert!(s.record_scan(T0, &[dev(PHONE.0, "6.6.6.6")], gap_ms(15)).await.is_err());
        s.record_scan(T0 + 15 * M, &[dev(PHONE.0, PHONE.1)], gap_ms(15))
            .await
            .expect("the next scan should still save");
    });
}

#[test]
fn gap_follows_the_scan_interval() {
    assert_eq!([5, 15, 30, 60].map(|m| gap_ms(m) / M), [40, 40, 55, 100]);
}

/// The charts show a week of scans: one with hourly scans stays whole after a shorter interval is picked.
#[test]
fn a_slower_interval_counts_for_the_week_after_it() {
    tauri::async_runtime::block_on(async {
        let s = temp_store("interval").await;
        assert_eq!(s.slowest_scans(T0, 60).await.unwrap(), 60);
        s.note_scan_interval(T0, 60, 30).await.unwrap();
        s.note_scan_interval(T0 + DAY, 30, 15).await.unwrap();
        assert_eq!(s.slowest_scans(T0 + 6 * DAY, 15).await.unwrap(), 60);
        assert_eq!(s.slowest_scans(T0 + 8 * DAY, 15).await.unwrap(), 15);
        s.note_scan_interval(T0 + 8 * DAY, 15, 30).await.unwrap();
        assert_eq!(s.slowest_scans(T0 + 8 * DAY, 30).await.unwrap(), 30);
    });
}

// ---------- unusual times ----------

async fn sighting(s: &Store, t: i64, mac: &str) {
    s.conn
        .execute("INSERT INTO sightings (t, mac) VALUES (?1, ?2)", params![t, mac])
        .await
        .unwrap();
}

/// Seen every night at 11 PM: joining at 12:20 AM is within an hour of usual, not "unusual".
#[test]
fn usual_hour_wraps_around_midnight() {
    tauri::async_runtime::block_on(async {
        let s = temp_store("midnight").await;
        for d in 6..=9 {
            sighting(&s, december(d, 23), "AA").await;
        }
        let (days, seen) = s.hour_history("AA", 0, december(10, 0)).await.unwrap();
        assert_eq!(days, 4);
        assert!(seen, "11 PM is within an hour of 12 AM");
    });
}

/// Days on which the PC was asleep at that hour say nothing about whether the device is usually on then.
#[test]
fn hours_without_scans_are_not_counted() {
    tauri::async_runtime::block_on(async {
        let s = temp_store("slept").await;
        for d in 5..=9 {
            sighting(&s, december(d, 18), "AA").await;
        }
        assert_eq!(s.hour_history("AA", 4, december(10, 0)).await.unwrap(), (0, false));
        // the PC was on at 4 AM on four of those days, and the device wasn't there
        for d in 6..=9 {
            sighting(&s, december(d, 4), "THIS-PC").await;
        }
        assert_eq!(s.hour_history("AA", 4, december(10, 0)).await.unwrap(), (4, false));
    });
}

// ---------- alerts ----------

/// Two different new ports from one device on the same day are both reported; the same one twice isn't.
#[test]
fn distinct_alerts_are_not_swallowed() {
    tauri::async_runtime::block_on(async {
        let s = temp_store("distinct").await;
        let mut saved = Vec::new();
        for (m, port) in [(0, "UDP 3074"), (1, "TCP 3389"), (2, "TCP 3389")] {
            saved.push(
                s.add_alert_distinct(T0 + m * M, "port-opened", Some("AA"), "X opened a port", port)
                    .await
                    .unwrap(),
            );
        }
        assert_eq!(saved, [true, true, false]);
    });
}

/// Alerts are kept 90 days, whichever way the newer one was added.
#[test]
fn old_alerts_are_removed() {
    tauri::async_runtime::block_on(async {
        let s = temp_store("prune").await;
        s.add_alert(T0, "port-opened", None, "old", "old").await.unwrap();
        s.add_alert_distinct(T0 + 91 * DAY, "port-opened", None, "new", "new")
            .await
            .unwrap();
        assert_eq!(s.alerts(0).await.unwrap().len(), 1);
    });
}

/// Something watched (the DNS, the provider) that changes twice in a day is reported twice, as the second change could be
/// the bad one. Only undoing the last change (a VPN turned off again) stays quiet.
#[test]
fn every_change_is_reported_but_undoing_it_is_not() {
    tauri::async_runtime::block_on(async {
        let s = temp_store("changes").await;
        let mut reported = Vec::new();
        for (hour, old, new) in [
            (0, "Quad9", "VPN"),
            (2, "VPN", "Quad9"),
            (3, "Quad9", "VPN"),
            (4, "VPN", "Stranger"),
            (40, "Stranger", "VPN"),
        ] {
            let change = Change { old, new };
            let body = format!("{new} instead of {old}");
            reported.push(
                s.add_change_alert(T0 + hour * 60 * M, "dns-changed", change, "DNS changed", &body)
                    .await
                    .unwrap(),
            );
        }
        assert_eq!(
            reported,
            [
                true,  // new
                false, // undone
                false, // the same alert again within a day
                true,  // a different one
                true,  // going back, but not the same day
            ]
        );
    });
}

/// A VPN turned on and off twice in one day: turning it off is undoing a change, the second time too.
#[test]
fn undoing_a_repeated_change_stays_quiet() {
    tauri::async_runtime::block_on(async {
        let s = temp_store("vpn-twice").await;
        let mut reported = Vec::new();
        for (hour, old, new) in [
            (0, "Quad9", "VPN"),
            (1, "VPN", "Quad9"),
            (2, "Quad9", "VPN"),
            (3, "VPN", "Quad9"),
        ] {
            let body = format!("{new} instead of {old}");
            let change = Change { old, new };
            reported.push(
                s.add_change_alert(T0 + hour * 60 * M, "dns-changed", change, "DNS changed", &body)
                    .await
                    .unwrap(),
            );
        }
        assert_eq!(reported, [true, false, false, false]);
    });
}

/// "… is mine" answers for that device only: another one handing out addresses is still a warning.
#[test]
fn accepting_one_device_leaves_the_others_open() {
    tauri::async_runtime::block_on(async {
        let s = temp_store("accept-one").await;
        for mac in ["NAS", "STRANGER"] {
            s.add_alert(T0, "dhcp-rogue", Some(mac), "x", "x").await.unwrap();
        }
        s.dismiss_about("dhcp-rogue", "NAS").await.unwrap();
        assert_eq!(s.open_security_alerts(T0).await.unwrap(), 1);
    });
}

// ---------- long history ----------

/// Sightings are kept 7 days but daily summaries for good: a day's row must not shrink once its details go.
#[test]
fn older_days_keep_their_summary() {
    tauri::async_runtime::block_on(async {
        let s = temp_store("daily").await;
        for d in 1..=12 {
            let noon = december(d, 12);
            s.record_health(noon, Some(1.0), Some(9.0)).await.unwrap();
            scan(&s, december(d, 9), &[PHONE, TV]).await;
            scan(&s, noon, &[PHONE]).await;
            s.update_daily(noon).await.unwrap();
        }
        let days = s.daily(400).await.unwrap();
        assert_eq!(days.len(), 12);
        for d in &days {
            assert_eq!((d.devices, d.peak), (2, 2), "{}", d.day);
        }
    });
}

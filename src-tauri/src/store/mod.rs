//! Local database (libSQL, a file in %LOCALAPPDATA%\io.github.nqble.porchlight). Nothing leaves this PC.
//! devices:   every device ever seen
//! sightings: one row per device per scan, kept 7 days
//! kv:        small settings and the last scan's status (JSON)
//! health:    router and internet response, one row a minute, kept 30 days
//! alerts:    security and arrival alerts, kept 90 days
//! ip_history: every address each device has had
//! daily:     one summary row per day, kept for good
//! The queries are grouped by table: scans.rs, devices.rs, alerts.rs, history.rs. This file opens the database
//! and keeps the small key-value settings.

mod alerts;
mod devices;
mod history;
mod scans;

use crate::model::Status;
use crate::network::scan::Found;
use libsql::{params, Connection};

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS devices (
  mac TEXT PRIMARY KEY, ip TEXT NOT NULL, name TEXT, vendor TEXT, nickname TEXT,
  first_seen INTEGER NOT NULL, last_seen INTEGER NOT NULL,
  seen_count INTEGER NOT NULL DEFAULT 0, is_new INTEGER NOT NULL DEFAULT 0);
CREATE TABLE IF NOT EXISTS sightings (t INTEGER NOT NULL, mac TEXT NOT NULL, PRIMARY KEY (t, mac));
CREATE INDEX IF NOT EXISTS sightings_t ON sightings (t);
CREATE TABLE IF NOT EXISTS kv (key TEXT PRIMARY KEY, value TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS health (t INTEGER PRIMARY KEY, router_ms REAL, internet_ms REAL);
CREATE TABLE IF NOT EXISTS alerts (
  id INTEGER PRIMARY KEY AUTOINCREMENT, t INTEGER NOT NULL, kind TEXT NOT NULL, mac TEXT,
  title TEXT NOT NULL, body TEXT NOT NULL, dismissed INTEGER NOT NULL DEFAULT 0);
CREATE TABLE IF NOT EXISTS ip_history (mac TEXT NOT NULL, ip TEXT NOT NULL, first INTEGER NOT NULL, last INTEGER NOT NULL, PRIMARY KEY (mac, ip));
CREATE TABLE IF NOT EXISTS wifi_log (t INTEGER PRIMARY KEY, signal INTEGER);
CREATE TABLE IF NOT EXISTS daily (
  day TEXT PRIMARY KEY, devices INTEGER NOT NULL, new_devices INTEGER NOT NULL, peak INTEGER NOT NULL,
  internet_down_min INTEGER NOT NULL, internet_ms REAL);
";
/// Columns added after the first version (ignored if already there).
const ADD_COLUMNS: &[&str] = &[
    "ALTER TABLE devices ADD COLUMN watch INTEGER NOT NULL DEFAULT 0",
    "ALTER TABLE devices ADD COLUMN ports TEXT",
    "ALTER TABLE devices ADD COLUMN ports_checked INTEGER",
];
/// Joins and leaves are only judged across scans this close together (longer = the PC was off or asleep).
/// It follows the scan interval in Settings: 40 minutes for scans every 5 or 15 minutes, 55 for every 30,
/// 100 for every hour. (The screen uses the same rule: gapFor() in ui/src/lib.ts.)
pub fn gap_ms(scan_minutes: u32) -> i64 {
    (i64::from(scan_minutes) * 3 / 2 + 10).max(40) * 60 * 1000
}
const MIN_MS: i64 = 60 * 1000;
pub const SECURITY_KINDS: &[&str] = &[
    "router-changed",
    "router-spoof",
    "risky-ports",
    "unusual-time",
    "rogue-wifi",
    "dns-changed",
    "hosts-changed",
    "dns-leak",
    "isp-changed",
    "port-opened",
    "dhcp-rogue",
    "router-dns-changed",
];

/// What one scan changed.
pub struct ScanResult {
    /// Seen for the very first time.
    pub new: Vec<Found>,
    /// Known devices that came back after being away at least 30 minutes.
    pub joined: Vec<String>,
}

const WEEK_MS: i64 = 7 * 24 * 3600 * 1000;

pub struct Store {
    conn: Connection,
}

type R<T> = Result<T, String>;
fn e(err: impl std::fmt::Display) -> String {
    format!("database: {err}")
}

impl Store {
    pub async fn open(path: &std::path::Path) -> R<Self> {
        let db = libsql::Builder::new_local(path).build().await.map_err(e)?;
        let conn = db.connect().map_err(e)?;
        conn.execute_batch(SCHEMA).await.map_err(e)?;
        for sql in ADD_COLUMNS {
            let _ = conn.execute(sql, ()).await; // "duplicate column" once added
        }
        Ok(Self { conn })
    }

    pub async fn device_count(&self) -> R<i64> {
        let mut rows = self.conn.query("SELECT COUNT(*) FROM devices", ()).await.map_err(e)?;
        Ok(match rows.next().await.map_err(e)? {
            Some(r) => r.get::<i64>(0).map_err(e)?,
            None => 0,
        })
    }

    /// Developer tools: every stored setting and check state (key, first 200 characters).
    pub async fn kv_dump(&self) -> R<Vec<(String, String)>> {
        let mut rows = self
            .conn
            .query("SELECT key, substr(value, 1, 200) FROM kv ORDER BY key", ())
            .await
            .map_err(e)?;
        let mut out = Vec::new();
        while let Some(r) = rows.next().await.map_err(e)? {
            out.push((
                r.get::<String>(0).map_err(e)?,
                r.get::<Option<String>>(1).map_err(e)?.unwrap_or_default(),
            ));
        }
        Ok(out)
    }

    // ---------- alerts ----------

    // ---------- router and internet health ----------

    // ---------- long history ----------

    pub async fn get(&self, key: &str) -> R<Option<String>> {
        let mut rows = self
            .conn
            .query("SELECT value FROM kv WHERE key = ?1", params![key])
            .await
            .map_err(e)?;
        match rows.next().await.map_err(e)? {
            Some(r) => Ok(Some(r.get(0).map_err(e)?)),
            None => Ok(None),
        }
    }

    /// Forgets a stored value (the next check learns it again).
    pub async fn remove(&self, key: &str) -> R<()> {
        self.conn
            .execute("DELETE FROM kv WHERE key = ?1", params![key])
            .await
            .map_err(e)?;
        Ok(())
    }

    pub async fn set(&self, key: &str, value: &str) -> R<()> {
        self.conn
            .execute(
                "INSERT INTO kv (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = ?2",
                params![key, value],
            )
            .await
            .map_err(e)?;
        Ok(())
    }

    pub async fn status(&self) -> R<Status> {
        Ok(self
            .get("status")
            .await?
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default())
    }

    pub async fn save_status(&self, s: &Status) -> R<()> {
        self.set("status", &serde_json::to_string(s).map_err(e)?).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const M: i64 = 60 * 1000;

    async fn temp_store(name: &str) -> Store {
        let p = std::env::temp_dir().join(format!("porchlight-test-{name}-{}.db", std::process::id()));
        let _ = std::fs::remove_file(&p);
        Store::open(&p).await.unwrap()
    }

    fn dev(mac: &str, ip: &str) -> Found {
        Found {
            mac: mac.into(),
            ip: ip.into(),
            name: None,
            vendor: None,
        }
    }

    /// With "scan every hour" in Settings, scans are 60 minutes apart. A device away for two scans and back
    /// on the third has joined (that drives "tell me when it joins").
    #[test]
    fn joins_are_seen_with_hourly_scans() {
        tauri::async_runtime::block_on(async {
            let s = temp_store("hourly").await;
            let t0 = 1_800_000_000_000;
            let a = dev("AA:00:00:00:00:01", "192.168.1.10");
            let b = dev("AA:00:00:00:00:02", "192.168.1.11");
            s.record_scan(t0, &[a.clone_f(), b.clone_f()], gap_ms(60))
                .await
                .unwrap();
            s.record_scan(t0 + 60 * M, &[a.clone_f()], gap_ms(60)).await.unwrap();
            s.record_scan(t0 + 120 * M, &[a.clone_f()], gap_ms(60)).await.unwrap();
            let r = s
                .record_scan(t0 + 180 * M, &[a.clone_f(), b.clone_f()], gap_ms(60))
                .await
                .unwrap();
            assert_eq!(
                r.joined,
                vec![b.mac.clone()],
                "device back after two missed hourly scans should count as joined"
            );
        });
    }

    /// A failure in the middle of saving a scan must not leave the database stuck in an unfinished
    /// transaction, or every later scan fails until the app restarts.
    /// Two different new ports from one device on the same day are both reported; the same one twice isn't.
    #[test]
    fn distinct_alerts_are_not_swallowed() {
        tauri::async_runtime::block_on(async {
            let s = temp_store("distinct").await;
            let t = 1_000 * 24 * 60 * M;
            assert!(s
                .add_alert_distinct(t, "port-opened", Some("AA"), "X opened a port", "UDP 3074")
                .await
                .unwrap());
            assert!(s
                .add_alert_distinct(t + M, "port-opened", Some("AA"), "X opened a port", "TCP 3389")
                .await
                .unwrap());
            assert!(!s
                .add_alert_distinct(t + 2 * M, "port-opened", Some("AA"), "X opened a port", "TCP 3389")
                .await
                .unwrap());
        });
    }

    #[test]
    fn a_failed_scan_does_not_block_later_scans() {
        tauri::async_runtime::block_on(async {
            let s = temp_store("rollback").await;
            s.conn.execute_batch("CREATE TRIGGER boom BEFORE INSERT ON ip_history WHEN NEW.ip = '6.6.6.6' BEGIN SELECT RAISE(ABORT, 'boom'); END;").await.unwrap();
            let t0 = 1_800_000_000_000;
            assert!(s
                .record_scan(t0, &[dev("AA:00:00:00:00:01", "6.6.6.6")], gap_ms(15))
                .await
                .is_err());
            s.record_scan(t0 + 15 * M, &[dev("AA:00:00:00:00:01", "192.168.1.10")], gap_ms(15))
                .await
                .expect("the next scan should still save");
        });
    }

    /// Seen every night at 11:30 PM: joining at 12:20 AM is within an hour of usual, not "unusual".
    #[test]
    fn usual_hour_wraps_around_midnight() {
        use chrono::TimeZone;
        tauri::async_runtime::block_on(async {
            let s = temp_store("midnight").await;
            let today = chrono::Local
                .with_ymd_and_hms(2026, 12, 10, 0, 0, 0)
                .unwrap()
                .timestamp_millis();
            for d in 1..=4 {
                let t = today - d * 24 * 60 * M + (23 * 60 + 30) * M;
                s.conn
                    .execute("INSERT INTO sightings (t, mac) VALUES (?1, 'AA')", params![t])
                    .await
                    .unwrap();
            }
            let (days, seen) = s.hour_history("AA", 0, today).await.unwrap();
            assert_eq!(days, 4);
            assert!(seen, "11:30 PM is within an hour of 12 AM");
        });
    }

    #[test]
    fn gap_follows_the_scan_interval() {
        assert_eq!([5, 15, 30, 60].map(|m| gap_ms(m) / M), [40, 40, 55, 100]);
    }

    impl Found {
        fn clone_f(&self) -> Found {
            Found {
                mac: self.mac.clone(),
                ip: self.ip.clone(),
                name: self.name.clone(),
                vendor: self.vendor.clone(),
            }
        }
    }
}

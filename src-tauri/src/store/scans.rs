//! Scans: recording each sweep (who joined, who is new), the 7-day sightings, address history and the
//! home Wi-Fi's signal history.

use super::{e, Store, R};
use super::{ScanResult, MIN_MS, WEEK_MS};
use crate::model::{IpSpan, Scan, WifiPoint};
use crate::network::scan::Found;
use libsql::params;
use std::collections::{HashMap, HashSet};

/// A known device counts as "joined" after at least this long away; phones nap for less.
const AWAY_MS: i64 = 30 * MIN_MS;

/// A known device before the scan being saved.
struct Known {
    ip: String,
    last_seen: i64,
}

impl Store {
    /// Saves one scan. Returns the devices seen for the very first time (none on the first scan ever:
    /// that one is the starting point).
    pub async fn record_scan(&self, t: i64, found: &[Found], gap: i64) -> R<ScanResult> {
        let known = self.known().await?;
        let mut new = Vec::new();
        // the two scans before this one: a device absent from both, for 30+ minutes, and here now has joined
        let mut prev_t = Vec::new();
        let mut rows = self
            .conn
            .query(
                "SELECT DISTINCT t FROM sightings WHERE t < ?1 ORDER BY t DESC LIMIT 2",
                params![t],
            )
            .await
            .map_err(e)?;
        while let Some(r) = rows.next().await.map_err(e)? {
            prev_t.push(r.get::<i64>(0).map_err(e)?);
        }
        let chain = prev_t.len() == 2 && t - prev_t[0] < gap && prev_t[0] - prev_t[1] < gap;
        let mut before = HashSet::new();
        if chain {
            let mut rows = self
                .conn
                .query(
                    "SELECT mac FROM sightings WHERE t IN (?1, ?2)",
                    params![prev_t[0], prev_t[1]],
                )
                .await
                .map_err(e)?;
            while let Some(r) = rows.next().await.map_err(e)? {
                before.insert(r.get::<String>(0).map_err(e)?);
            }
        }
        let mut joined = Vec::new();
        self.conn.execute_batch("BEGIN").await.map_err(e)?;
        // on any error, roll back: an unfinished transaction would make every later scan fail
        let written = self
            .write_scan(t, found, &known, chain, &before, &mut new, &mut joined)
            .await;
        if let Err(err) = written {
            let _ = self.conn.execute_batch("ROLLBACK").await;
            return Err(err);
        }
        if let Err(err) = self.conn.execute_batch("COMMIT").await {
            // a failed commit (the file busy in another program) leaves the transaction open: end it
            let _ = self.conn.execute_batch("ROLLBACK").await;
            return Err(e(err));
        }
        Ok(ScanResult { new, joined })
    }

    async fn known(&self) -> R<HashMap<String, Known>> {
        let mut rows = self
            .conn
            .query("SELECT mac, ip, last_seen FROM devices", ())
            .await
            .map_err(e)?;
        let mut out = HashMap::new();
        while let Some(r) = rows.next().await.map_err(e)? {
            let device = Known {
                ip: r.get(1).map_err(e)?,
                last_seen: r.get(2).map_err(e)?,
            };
            out.insert(r.get(0).map_err(e)?, device);
        }
        Ok(out)
    }

    #[allow(clippy::too_many_arguments)]
    async fn write_scan(
        &self,
        t: i64,
        found: &[Found],
        known: &HashMap<String, Known>,
        chain: bool,
        before: &HashSet<String>,
        new: &mut Vec<Found>,
        joined: &mut Vec<String>,
    ) -> R<()> {
        let mut saved = HashSet::new();
        for f in found {
            self.conn
                .execute(
                    "INSERT INTO ip_history (mac, ip, first, last) VALUES (?1, ?2, ?3, ?3)
                     ON CONFLICT(mac, ip) DO UPDATE SET last = ?3",
                    params![f.mac.clone(), f.ip.clone(), t],
                )
                .await
                .map_err(e)?;
            // one device can answer on several addresses: it is saved once, at the address it already had
            let old = known.get(&f.mac);
            let elsewhere = |old: &Known| f.ip != old.ip && found.iter().any(|x| x.mac == f.mac && x.ip == old.ip);
            if old.is_some_and(elsewhere) || !saved.insert(&f.mac) {
                continue;
            }
            let changed = self
                .conn
                .execute(
                    "UPDATE devices SET ip = ?1, name = COALESCE(?2, name), vendor = COALESCE(?3, vendor),
                     last_seen = ?4, seen_count = seen_count + 1 WHERE mac = ?5",
                    params![f.ip.clone(), f.name.clone(), f.vendor.clone(), t, f.mac.clone()],
                )
                .await
                .map_err(e)?;
            if changed == 0 {
                self.conn
                    .execute(
                        "INSERT INTO devices (mac, ip, name, vendor, first_seen, last_seen, seen_count, is_new)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?5, 1, ?6)",
                        params![
                            f.mac.clone(),
                            f.ip.clone(),
                            f.name.clone(),
                            f.vendor.clone(),
                            t,
                            i64::from(!known.is_empty())
                        ],
                    )
                    .await
                    .map_err(e)?;
                if !known.is_empty() {
                    new.push(Found {
                        mac: f.mac.clone(),
                        ip: f.ip.clone(),
                        name: f.name.clone(),
                        vendor: f.vendor.clone(),
                    });
                }
            } else if chain && !before.contains(&f.mac) && old.is_some_and(|o| t - o.last_seen >= AWAY_MS) {
                joined.push(f.mac.clone());
            }
            self.conn
                .execute(
                    "INSERT OR IGNORE INTO sightings (t, mac) VALUES (?1, ?2)",
                    params![t, f.mac.clone()],
                )
                .await
                .map_err(e)?;
        }
        self.conn
            .execute("DELETE FROM sightings WHERE t < ?1", params![t - WEEK_MS])
            .await
            .map_err(e)?;
        self.conn
            .execute(
                "UPDATE devices SET is_new = 0 WHERE is_new = 1 AND first_seen < ?1",
                params![t - WEEK_MS],
            )
            .await
            .map_err(e)?;
        Ok(())
    }

    /// When history began plus 30 minutes: devices first seen before this were already there, not new.
    pub async fn baseline_end(&self) -> R<i64> {
        let mut rows = self
            .conn
            .query("SELECT COALESCE(MIN(first_seen), 0) FROM devices", ())
            .await
            .map_err(e)?;
        Ok(match rows.next().await.map_err(e)? {
            Some(r) => r.get::<i64>(0).map_err(e)? + 30 * MIN_MS,
            None => 0,
        })
    }

    pub async fn scans(&self) -> R<Vec<Scan>> {
        let mut rows = self
            .conn
            .query("SELECT t, mac FROM sightings ORDER BY t", ())
            .await
            .map_err(e)?;
        let mut out: Vec<Scan> = Vec::new();
        while let Some(r) = rows.next().await.map_err(e)? {
            let t = r.get::<i64>(0).map_err(e)? as f64;
            let mac: String = r.get(1).map_err(e)?;
            match out.last_mut() {
                Some(s) if s.t == t => s.macs.push(mac),
                _ => out.push(Scan { t, macs: vec![mac] }),
            }
        }
        Ok(out)
    }

    /// The scan interval was changed in Settings. The week of scans before it keeps its own, longer spacing, which must not
    /// read as "the PC was off" (`slowest_scans`).
    pub async fn note_scan_interval(&self, now: i64, before: u32, after: u32) -> R<()> {
        let slowest = self.slowest_scans(now, before).await?;
        if before > after && before >= slowest {
            self.set("slower-scans", &format!("{before}|{}", now + WEEK_MS)).await?;
        }
        Ok(())
    }

    /// The longest scan interval in use in the last 7 days, in minutes. `current` is the one in Settings.
    pub async fn slowest_scans(&self, now: i64, current: u32) -> R<u32> {
        let noted = self.get("slower-scans").await?.unwrap_or_default();
        let slower = noted.split_once('|').and_then(|(minutes, until)| {
            let until: i64 = until.parse().ok()?;
            (now < until).then(|| minutes.parse::<u32>().ok())?
        });
        Ok(slower.unwrap_or(0).max(current))
    }

    pub async fn record_wifi(&self, t: i64, signal: Option<u32>) -> R<()> {
        self.conn
            .execute(
                "INSERT OR REPLACE INTO wifi_log (t, signal) VALUES (?1, ?2)",
                params![t, signal.map(i64::from)],
            )
            .await
            .map_err(e)?;
        self.conn
            .execute("DELETE FROM wifi_log WHERE t < ?1", params![t - 30 * 24 * 60 * MIN_MS])
            .await
            .map_err(e)?;
        Ok(())
    }

    pub async fn wifi_history(&self, since: i64) -> R<Vec<WifiPoint>> {
        let mut rows = self
            .conn
            .query(
                "SELECT t, signal FROM wifi_log WHERE t >= ?1 ORDER BY t",
                params![since],
            )
            .await
            .map_err(e)?;
        let mut out = Vec::new();
        while let Some(r) = rows.next().await.map_err(e)? {
            out.push(WifiPoint {
                t: r.get::<i64>(0).map_err(e)? as f64,
                signal: r.get::<Option<i64>>(1).map_err(e)?.map(|v| v as f64),
            });
        }
        Ok(out)
    }

    /// For the "unusual time" check, from the last week before today: on how many of the days with a scan within an hour
    /// of `hour` the device was seen at all, and whether it was ever seen within an hour of `hour` (11 PM counts as
    /// next to 12 AM). Days the PC slept through that hour can't tell, so they don't count.
    pub async fn hour_history(&self, mac: &str, hour: u32, today_start: i64) -> R<(i64, bool)> {
        let day = "date(t/1000, 'unixepoch', 'localtime')";
        let apart = "abs(CAST(strftime('%H', t/1000, 'unixepoch', 'localtime') AS INTEGER) - ?1)";
        let near = format!("MIN({apart}, 24 - {apart}) <= 1");
        let mut rows = self
            .conn
            .query(
                &format!(
                    "SELECT (SELECT COUNT(DISTINCT {day}) FROM sightings WHERE mac = ?2 AND t < ?3
                               AND {day} IN (SELECT {day} FROM sightings WHERE t < ?3 AND {near})),
                            EXISTS (SELECT 1 FROM sightings WHERE mac = ?2 AND t < ?3 AND {near})"
                ),
                params![i64::from(hour), mac, today_start],
            )
            .await
            .map_err(e)?;
        match rows.next().await.map_err(e)? {
            Some(r) => Ok((r.get::<i64>(0).map_err(e)?, r.get::<i64>(1).map_err(e)? > 0)),
            None => Ok((0, false)),
        }
    }

    pub async fn ip_history(&self, mac: &str) -> R<Vec<IpSpan>> {
        let mut rows = self
            .conn
            .query(
                "SELECT ip, first, last FROM ip_history WHERE mac = ?1 ORDER BY last DESC",
                params![mac],
            )
            .await
            .map_err(e)?;
        let mut out = Vec::new();
        while let Some(r) = rows.next().await.map_err(e)? {
            out.push(IpSpan {
                ip: r.get(0).map_err(e)?,
                first: r.get::<i64>(1).map_err(e)? as f64,
                last: r.get::<i64>(2).map_err(e)? as f64,
            });
        }
        Ok(out)
    }
}

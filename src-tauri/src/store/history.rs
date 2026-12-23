//! Router and internet response once a minute (outages, typical response) and the one-row-a-day summary.

use super::{e, Store, R};
use super::{MIN_MS, WEEK_MS};
use crate::model::{DayStat, Health, HealthPoint, Outage};
use libsql::params;

impl Store {
    pub async fn record_health(&self, t: i64, router_ms: Option<f64>, internet_ms: Option<f64>) -> R<()> {
        self.conn
            .execute(
                "INSERT OR REPLACE INTO health (t, router_ms, internet_ms) VALUES (?1, ?2, ?3)",
                params![t, router_ms, internet_ms],
            )
            .await
            .map_err(e)?;
        self.conn
            .execute("DELETE FROM health WHERE t < ?1", params![t - 30 * 24 * 60 * MIN_MS])
            .await
            .map_err(e)?;
        Ok(())
    }

    async fn health_rows(&self, since: i64) -> R<Vec<(i64, Option<f64>, Option<f64>)>> {
        let mut rows = self
            .conn
            .query(
                "SELECT t, router_ms, internet_ms FROM health WHERE t >= ?1 ORDER BY t",
                params![since],
            )
            .await
            .map_err(e)?;
        let mut out = Vec::new();
        while let Some(r) = rows.next().await.map_err(e)? {
            out.push((
                r.get::<i64>(0).map_err(e)?,
                r.get::<Option<f64>>(1).map_err(e)?,
                r.get::<Option<f64>>(2).map_err(e)?,
            ));
        }
        Ok(out)
    }

    pub async fn health(&self, now: i64) -> R<Health> {
        let rows = self.health_rows(now - WEEK_MS).await?;
        if rows.is_empty() {
            return Ok(Health::default());
        }
        let pct = |ok: usize| (ok as f64 * 1000.0 / rows.len() as f64).round() / 10.0;
        let internet_uptime = Some(pct(rows.iter().filter(|r| r.2.is_some()).count()));
        let router_uptime = Some(pct(rows.iter().filter(|r| r.1.is_some()).count()));
        let day: Vec<_> = rows.iter().filter(|r| r.0 >= now - 24 * 60 * MIN_MS).collect();
        let median = |mut v: Vec<f64>| -> Option<f64> {
            if v.is_empty() {
                return None;
            }
            v.sort_by(|a, b| a.total_cmp(b));
            Some(v[v.len() / 2])
        };
        let internet_typical_ms = median(day.iter().filter_map(|r| r.2).collect());
        let router_typical_ms = median(day.iter().filter_map(|r| r.1).collect());

        // 5-minute averages for the last 24 hours
        let mut points: Vec<HealthPoint> = Vec::new();
        let mut bucket: Option<(i64, Vec<f64>, Vec<f64>, usize)> = None;
        let flush = |b: (i64, Vec<f64>, Vec<f64>, usize), out: &mut Vec<HealthPoint>| {
            let avg =
                |v: &Vec<f64>| (!v.is_empty()).then(|| (v.iter().sum::<f64>() / v.len() as f64 * 10.0).round() / 10.0);
            out.push(HealthPoint {
                t: b.0 as f64,
                router_ms: avg(&b.1),
                internet_ms: avg(&b.2),
            });
        };
        for r in &day {
            let k = r.0 / (5 * MIN_MS) * (5 * MIN_MS);
            if bucket.as_ref().is_some_and(|b| b.0 != k) {
                flush(bucket.take().unwrap(), &mut points);
            }
            let b = bucket.get_or_insert((k, Vec::new(), Vec::new(), 0));
            if let Some(v) = r.1 {
                b.1.push(v);
            }
            if let Some(v) = r.2 {
                b.2.push(v);
            }
            b.3 += 1;
        }
        if let Some(b) = bucket {
            flush(b, &mut points);
        }

        // outages: 2+ failed checks in a row, not across gaps (PC asleep or off)
        let mut outages = Vec::new();
        let mut run: Vec<&(i64, Option<f64>, Option<f64>)> = Vec::new();
        let mut close = |run: &mut Vec<&(i64, Option<f64>, Option<f64>)>, ongoing: bool| {
            if run.len() >= 2 {
                let router_down = run.iter().filter(|r| r.1.is_none()).count() * 2 > run.len();
                outages.push(Outage {
                    start: run[0].0 as f64,
                    end: (run[run.len() - 1].0 + MIN_MS) as f64,
                    what: if router_down { "router" } else { "internet" }.into(),
                    ongoing,
                });
            }
            run.clear();
        };
        let mut last_t = 0;
        for r in &rows {
            if !run.is_empty() && r.0 - last_t > 3 * MIN_MS {
                close(&mut run, false);
            }
            if r.2.is_none() {
                run.push(r);
            } else {
                close(&mut run, false);
            }
            last_t = r.0;
        }
        let ongoing = now - last_t < 3 * MIN_MS;
        close(&mut run, ongoing);
        outages.reverse();
        Ok(Health {
            points,
            outages,
            internet_uptime,
            router_uptime,
            internet_typical_ms,
            router_typical_ms,
            last_check: Some(last_t as f64),
        })
    }

    /// Recomputes the daily summaries of today and the 6 days before from the detailed data. Not further back: sightings
    /// go after 7 days, so an older day would be overwritten with what little is left of it.
    pub async fn update_daily(&self, now: i64) -> R<()> {
        use std::collections::BTreeMap;
        let since = now - WEEK_MS;
        let today = chrono::DateTime::from_timestamp_millis(now)
            .unwrap_or_default()
            .with_timezone(&chrono::Local)
            .date_naive();
        let first_whole_day = (today - chrono::Days::new(6)).to_string();
        let mut days: BTreeMap<String, DayStat> = BTreeMap::new();
        let blank = |d: &str| DayStat {
            day: d.to_string(),
            devices: 0,
            new_devices: 0,
            peak: 0,
            internet_down_min: 0,
            internet_ms: None,
        };
        let lt = "date(t/1000, 'unixepoch', 'localtime')";
        let mut rows = self
            .conn
            .query(
                &format!("SELECT {lt} d, COUNT(DISTINCT mac) FROM sightings WHERE t >= ?1 GROUP BY d"),
                params![since],
            )
            .await
            .map_err(e)?;
        while let Some(r) = rows.next().await.map_err(e)? {
            let d: String = r.get(0).map_err(e)?;
            days.entry(d.clone()).or_insert_with(|| blank(&d)).devices = r.get::<i64>(1).map_err(e)? as u32;
        }
        let mut rows = self
            .conn
            .query(&format!("SELECT d, MAX(c) FROM (SELECT {lt} d, COUNT(*) c FROM sightings WHERE t >= ?1 GROUP BY t) GROUP BY d"), params![since])
            .await
            .map_err(e)?;
        while let Some(r) = rows.next().await.map_err(e)? {
            let d: String = r.get(0).map_err(e)?;
            days.entry(d.clone()).or_insert_with(|| blank(&d)).peak = r.get::<i64>(1).map_err(e)? as u32;
        }
        // devices that joined for the first time (not counting the first half hour of history, which found everything)
        let mut rows = self
            .conn
            .query(
                "SELECT date(first_seen/1000, 'unixepoch', 'localtime') d, COUNT(*) FROM devices
                 WHERE first_seen >= ?1 AND mac != 'THIS-PC' AND first_seen > (SELECT MIN(first_seen) FROM devices) + 1800000 GROUP BY d",
                params![since],
            )
            .await
            .map_err(e)?;
        while let Some(r) = rows.next().await.map_err(e)? {
            let d: String = r.get(0).map_err(e)?;
            days.entry(d.clone()).or_insert_with(|| blank(&d)).new_devices = r.get::<i64>(1).map_err(e)? as u32;
        }
        let mut rows = self
            .conn
            .query(
                &format!(
                    "SELECT {lt} d, SUM(internet_ms IS NULL), AVG(internet_ms) FROM health WHERE t >= ?1 GROUP BY d"
                ),
                params![since],
            )
            .await
            .map_err(e)?;
        while let Some(r) = rows.next().await.map_err(e)? {
            let d: String = r.get(0).map_err(e)?;
            let s = days.entry(d.clone()).or_insert_with(|| blank(&d));
            s.internet_down_min = r.get::<i64>(1).map_err(e)? as u32;
            s.internet_ms = r.get::<Option<f64>>(2).map_err(e)?.map(|v| (v * 10.0).round() / 10.0);
        }
        for s in days.range(first_whole_day..).map(|(_, s)| s) {
            self.conn
                .execute(
                    "INSERT OR REPLACE INTO daily (day, devices, new_devices, peak, internet_down_min, internet_ms) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    params![s.day.clone(), s.devices, s.new_devices, s.peak, s.internet_down_min, s.internet_ms],
                )
                .await
                .map_err(e)?;
        }
        Ok(())
    }

    pub async fn daily(&self, days: i64) -> R<Vec<DayStat>> {
        let mut rows = self
            .conn
            .query("SELECT day, devices, new_devices, peak, internet_down_min, internet_ms FROM daily ORDER BY day DESC LIMIT ?1", params![days])
            .await
            .map_err(e)?;
        let mut out = Vec::new();
        while let Some(r) = rows.next().await.map_err(e)? {
            out.push(DayStat {
                day: r.get(0).map_err(e)?,
                devices: r.get::<i64>(1).map_err(e)? as u32,
                new_devices: r.get::<i64>(2).map_err(e)? as u32,
                peak: r.get::<i64>(3).map_err(e)? as u32,
                internet_down_min: r.get::<i64>(4).map_err(e)? as u32,
                internet_ms: r.get(5).map_err(e)?,
            });
        }
        out.reverse();
        Ok(out)
    }
}

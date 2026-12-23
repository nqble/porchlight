//! The device list: every device ever seen, with names, watching, open services and forgetting.

use super::MIN_MS;
use super::{e, Store, R};
use crate::model::{Device, OpenPort};
use libsql::params;

impl Store {
    pub async fn devices(&self) -> R<Vec<Device>> {
        let mut rows = self
            .conn
            .query("SELECT mac, ip, name, vendor, nickname, first_seen, last_seen, seen_count, is_new, watch, ports, ports_checked FROM devices", ())
            .await
            .map_err(e)?;
        let mut out = Vec::new();
        while let Some(r) = rows.next().await.map_err(e)? {
            out.push(Device {
                mac: r.get(0).map_err(e)?,
                ip: r.get(1).map_err(e)?,
                name: r.get(2).map_err(e)?,
                vendor: r.get(3).map_err(e)?,
                nickname: r.get(4).map_err(e)?,
                first_seen: r.get::<i64>(5).map_err(e)? as f64,
                last_seen: r.get::<i64>(6).map_err(e)? as f64,
                seen_count: r.get::<i64>(7).map_err(e)? as u32,
                is_new: r.get::<i64>(8).map_err(e)? != 0,
                watch: r.get::<i64>(9).map_err(e)? != 0,
                ports: r
                    .get::<Option<String>>(10)
                    .map_err(e)?
                    .and_then(|j| serde_json::from_str(&j).ok()),
                ports_checked: r.get::<Option<i64>>(11).map_err(e)?.map(|t| t as f64),
            });
        }
        Ok(out)
    }

    pub async fn set_nickname(&self, mac: &str, name: Option<String>) -> R<()> {
        let name = name.map(|n| n.trim().to_string()).filter(|n| !n.is_empty());
        self.conn
            .execute("UPDATE devices SET nickname = ?1 WHERE mac = ?2", params![name, mac])
            .await
            .map_err(e)?;
        Ok(())
    }

    pub async fn mark_known(&self, mac: &str) -> R<()> {
        self.conn
            .execute("UPDATE devices SET is_new = 0 WHERE mac = ?1", params![mac])
            .await
            .map_err(e)?;
        Ok(())
    }

    /// Removes a device and its history (alerts stay). If it comes back it shows as new.
    pub async fn forget(&self, mac: &str) -> R<()> {
        for sql in [
            "DELETE FROM devices WHERE mac = ?1",
            "DELETE FROM sightings WHERE mac = ?1",
            "DELETE FROM ip_history WHERE mac = ?1",
        ] {
            self.conn.execute(sql, params![mac]).await.map_err(e)?;
        }
        Ok(())
    }

    pub async fn set_watch(&self, mac: &str, on: bool) -> R<()> {
        self.conn
            .execute(
                "UPDATE devices SET watch = ?1 WHERE mac = ?2",
                params![i64::from(on), mac],
            )
            .await
            .map_err(e)?;
        Ok(())
    }

    pub async fn set_ports(&self, mac: &str, ports: &[OpenPort], t: i64) -> R<()> {
        let j = serde_json::to_string(ports).map_err(e)?;
        self.conn
            .execute(
                "UPDATE devices SET ports = ?1, ports_checked = ?2 WHERE mac = ?3",
                params![j, t, mac],
            )
            .await
            .map_err(e)?;
        Ok(())
    }

    /// Devices among `online` whose open services are due a check, at most `limit`, never-checked ones first: the router
    /// every day, other devices every week.
    pub async fn due_port_checks(
        &self,
        online: &[(String, String)],
        router: &str,
        now: i64,
        limit: usize,
    ) -> R<Vec<(String, String)>> {
        let mut due = Vec::new();
        for (mac, ip) in online {
            if mac == "THIS-PC" {
                continue;
            }
            let mut rows = self
                .conn
                .query("SELECT ports_checked FROM devices WHERE mac = ?1", params![mac.clone()])
                .await
                .map_err(e)?;
            let checked = match rows.next().await.map_err(e)? {
                Some(r) => r.get::<Option<i64>>(0).map_err(e)?,
                None => None,
            };
            let every = if ip == router {
                24 * 60 * MIN_MS
            } else {
                7 * 24 * 60 * MIN_MS
            };
            if checked.is_none_or(|c| now - c > every) {
                due.push((checked.unwrap_or(0), mac.clone(), ip.clone()));
            }
        }
        due.sort();
        due.dedup_by(|a, b| a.1 == b.1); // a device that answers on two addresses
        Ok(due.into_iter().take(limit).map(|(_, m, i)| (m, i)).collect())
    }
}

//! Alerts: security alerts (kinds in SECURITY_KINDS, in mod.rs) and arrival notes, de-duplicated so one problem
//! raises one alert a day, kept 90 days.

use super::{e, Store, R};
use super::{MIN_MS, SECURITY_KINDS, WEEK_MS};
use crate::model::Alert;
use libsql::params;

impl Store {
    /// Saves an alert unless the same kind for the same device was raised in the last 24 hours.
    /// Returns whether it was saved (and so should be notified).
    pub async fn add_alert(&self, t: i64, kind: &str, mac: Option<&str>, title: &str, body: &str) -> R<bool> {
        let mut rows = self
            .conn
            .query(
                "SELECT 1 FROM alerts WHERE kind = ?1 AND COALESCE(mac, '') = ?2 AND t > ?3",
                params![kind, mac.unwrap_or(""), t - 24 * 60 * MIN_MS],
            )
            .await
            .map_err(e)?;
        if rows.next().await.map_err(e)?.is_some() {
            return Ok(false);
        }
        self.conn
            .execute(
                "INSERT INTO alerts (t, kind, mac, title, body) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![t, kind, mac, title, body],
            )
            .await
            .map_err(e)?;
        self.conn
            .execute("DELETE FROM alerts WHERE t < ?1", params![t - 90 * 24 * 60 * MIN_MS])
            .await
            .map_err(e)?;
        Ok(true)
    }

    pub async fn alerts(&self, since: i64) -> R<Vec<Alert>> {
        let mut rows = self
            .conn
            .query(
                "SELECT id, t, kind, mac, title, body, dismissed FROM alerts WHERE t >= ?1 ORDER BY t DESC",
                params![since],
            )
            .await
            .map_err(e)?;
        let mut out = Vec::new();
        while let Some(r) = rows.next().await.map_err(e)? {
            out.push(Alert {
                id: r.get::<i64>(0).map_err(e)? as u32,
                t: r.get::<i64>(1).map_err(e)? as f64,
                kind: r.get(2).map_err(e)?,
                mac: r.get(3).map_err(e)?,
                title: r.get(4).map_err(e)?,
                body: r.get(5).map_err(e)?,
                dismissed: r.get::<i64>(6).map_err(e)? != 0,
            });
        }
        Ok(out)
    }

    /// Like add_alert, but only an identical alert (same text) in the last 24 hours counts as a repeat: for
    /// alerts where each event is different (a new port, a new DNS) and none may be swallowed.
    pub async fn add_alert_distinct(&self, t: i64, kind: &str, mac: Option<&str>, title: &str, body: &str) -> R<bool> {
        let mut rows = self
            .conn
            .query(
                "SELECT 1 FROM alerts WHERE kind = ?1 AND COALESCE(mac, '') = ?2 AND body = ?3 AND t > ?4",
                params![kind, mac.unwrap_or(""), body, t - 24 * 60 * MIN_MS],
            )
            .await
            .map_err(e)?;
        if rows.next().await.map_err(e)?.is_some() {
            return Ok(false);
        }
        self.conn
            .execute(
                "INSERT INTO alerts (t, kind, mac, title, body) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![t, kind, mac, title, body],
            )
            .await
            .map_err(e)?;
        Ok(true)
    }

    /// Dismisses every open alert of one kind.
    pub async fn dismiss_kind(&self, kind: &str) -> R<()> {
        self.conn
            .execute("UPDATE alerts SET dismissed = 1 WHERE kind = ?1", params![kind])
            .await
            .map_err(e)?;
        Ok(())
    }

    pub async fn dismiss_alert(&self, id: u32) -> R<()> {
        self.conn
            .execute("UPDATE alerts SET dismissed = 1 WHERE id = ?1", params![i64::from(id)])
            .await
            .map_err(e)?;
        Ok(())
    }

    /// Security alerts from the last 7 days that haven't been dismissed.
    pub async fn open_security_alerts(&self, now: i64) -> R<usize> {
        Ok(self
            .alerts(now - WEEK_MS)
            .await?
            .iter()
            .filter(|a| !a.dismissed && SECURITY_KINDS.contains(&a.kind.as_str()))
            .count())
    }

    /// Developer tools: removes the alerts made by "Simulate an alert".
    pub async fn clear_test_alerts(&self) -> R<u64> {
        self.conn
            .execute("DELETE FROM alerts WHERE title LIKE '[Test]%'", ())
            .await
            .map_err(e)
    }
}

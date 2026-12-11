//! Watches this PC's DNS servers and the Windows hosts file, and alerts when either changes.

use crate::network::probe;
use crate::notify::notify;
use crate::AppState;
use tauri::{AppHandle, Manager};

/// DNS servers and the hosts file: alert when they change (malware changes them to redirect websites).
/// A DNS change must last two scans in a row, so a VPN connecting briefly doesn't alert.
pub(crate) async fn dns_check(app: &AppHandle, t: i64, dns: &[String], router: &str) {
    let state = app.state::<AppState>();
    let s = &state.store;
    let now = dns.join(",");
    match s.get("dns").await.ok().flatten() {
        None => {
            let _ = s.set("dns", &now).await;
        }
        Some(old) if old != now && !dns.is_empty() => {
            if s.get("dns-pending").await.ok().flatten().as_deref() == Some(now.as_str()) {
                let names = |v: &str| {
                    v.split(',')
                        .filter(|x| !x.is_empty())
                        .map(|ip| probe::dns_name(ip, router))
                        .collect::<Vec<_>>()
                        .join(", ")
                };
                let body = format!(
                    "This PC now looks up websites through {} instead of {}. Fine if you changed it or installed a VPN; \
                     if not, something may be redirecting your browsing. Ask someone who knows networks to take a look.",
                    names(&now), names(&old)
                );
                if s.add_alert(t, "dns-changed", None, "This PC's DNS settings changed", &body)
                    .await
                    .unwrap_or(false)
                {
                    notify(app, "This PC's DNS settings changed", &body);
                }
                let _ = s.set("dns", &now).await;
                let _ = s.set("dns-pending", "").await;
            } else {
                let _ = s.set("dns-pending", &now).await;
            }
        }
        _ => {
            let _ = s.set("dns-pending", "").await;
        }
    }
    // couldn't read it this time (locked for a moment): skip, rather than report every line as removed
    let Some(hosts) = probe::hosts_entries().map(|h| h.join("\n")) else {
        return;
    };
    match s.get("hosts").await.ok().flatten() {
        None => {
            let _ = s.set("hosts", &hosts).await;
        }
        Some(old) if old != hosts => {
            let added: Vec<&str> = hosts
                .lines()
                .filter(|l| !old.lines().any(|o| o == *l))
                .take(5)
                .collect();
            let body = if added.is_empty() {
                "Lines were removed from the Windows hosts file (the list that can send website names to fixed addresses). Usually harmless.".to_string()
            } else {
                format!(
                    "New lines in the Windows hosts file, which sends website names to fixed addresses: {}. Some apps add these on purpose; \
                     malware does it to redirect websites. If you don't recognize them, ask someone who knows networks to take a look.",
                    added.join("; ")
                )
            };
            if s.add_alert(t, "hosts-changed", None, "The Windows hosts file changed", &body)
                .await
                .unwrap_or(false)
            {
                notify(app, "The Windows hosts file changed", &body);
            }
            let _ = s.set("hosts", &hosts).await;
        }
        _ => {}
    }
}

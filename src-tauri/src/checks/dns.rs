//! Watches this PC's DNS servers and the Windows hosts file, and alerts when either changes. Also decides whether the
//! DNS service this PC is set to is the one that really answers (`compare`, used by the privacy check).

use crate::model::DnsServer;
use crate::network::probe;
use crate::notify::notify;
use crate::AppState;
use tauri::{AppHandle, Manager};

/// DNS services whose answers are recognizable, with the organization names they answer under. A service that answers
/// through rented servers under other names (AdGuard, NextDNS...) must stay out: it would look bypassed when it isn't.
const RECOGNIZABLE: [(&str, &[&str]); 4] = [
    ("Quad9", &["quad9", "woodynet"]),
    ("Cloudflare", &["cloudflare"]),
    ("Google", &["google"]),
    ("OpenDNS", &["opendns"]),
];

/// The DNS service this PC is set to, and who answered instead of it. `(None, [])` when it can't tell: any address in
/// `set` that isn't a recognizable service (the router, a provider, a VPN) could rightly answer under any name.
pub(crate) fn compare(set: &[String], answered: &[DnsServer]) -> (Option<String>, Vec<String>) {
    let mut expected: Vec<&(&str, &[&str])> = Vec::new();
    for ip in set {
        let provider = probe::dns_provider(ip);
        let Some(known) = RECOGNIZABLE.iter().find(|(name, _)| Some(*name) == provider) else {
            return (None, vec![]);
        };
        if !expected.iter().any(|e| e.0 == known.0) {
            expected.push(known);
        }
    }
    if expected.is_empty() || answered.is_empty() {
        return (None, vec![]);
    }
    let mut others: Vec<String> = answered
        .iter()
        .filter(|d| {
            let org = d.organization.to_lowercase();
            !expected.iter().any(|(_, orgs)| orgs.iter().any(|o| org.contains(o)))
        })
        .map(|d| [&d.organization, &d.name].into_iter().find(|n| !n.is_empty()).cloned())
        .map(|n| n.unwrap_or_else(|| "an unknown server".into()))
        .collect();
    others.sort();
    others.dedup();
    let names: Vec<&str> = expected.iter().map(|e| e.0).collect();
    (Some(names.join(" and ")), others)
}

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
                     if not, something may be redirecting your browsing.",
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
                "Lines were removed from the Windows hosts file. Usually harmless.".to_string()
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

#[cfg(test)]
mod tests {
    use super::*;

    fn run(set: &[&str], orgs: &[&str]) -> (Option<String>, Vec<String>) {
        let set: Vec<String> = set.iter().map(|s| s.to_string()).collect();
        let answered: Vec<DnsServer> = orgs
            .iter()
            .map(|o| DnsServer {
                name: String::new(),
                organization: o.to_string(),
                country: String::new(),
            })
            .collect();
        compare(&set, &answered)
    }

    /// The real check on this PC: `cargo test real_dns_answer -- --ignored --nocapture`.
    #[test]
    #[ignore = "uses the internet"]
    fn real_dns_answer() {
        let set = probe::dns_servers(&wmi::WMIConnection::new().unwrap());
        let answered = crate::network::online::dns_check().unwrap();
        println!("set to {set:?}; result {:?}", compare(&set, &answered));
    }

    #[test]
    fn the_set_dns_answers() {
        assert_eq!(
            run(&["9.9.9.9", "149.112.112.112"], &["Quad9"]),
            (Some("Quad9".into()), vec![])
        );
        assert_eq!(
            run(&["1.1.1.1"], &["Cloudflare, Inc."]),
            (Some("Cloudflare".into()), vec![])
        );
        assert_eq!(
            run(&["1.1.1.1", "9.9.9.9"], &["Quad9"]),
            (Some("Cloudflare and Quad9".into()), vec![])
        );
    }

    #[test]
    fn someone_else_answers() {
        assert_eq!(
            run(&["9.9.9.9"], &["Quad9", "Example Fiber", "Example Fiber"]),
            (Some("Quad9".into()), vec!["Example Fiber".into()])
        );
    }

    #[test]
    fn says_nothing_when_it_cannot_tell() {
        let quiet = (None, vec![]);
        assert_eq!(
            run(&["192.168.1.1"], &["Example Fiber"]),
            quiet,
            "the router passes lookups on"
        );
        assert_eq!(
            run(&["94.140.14.14"], &["Some Hosting"]),
            quiet,
            "a service it doesn't know"
        );
        assert_eq!(run(&["10.2.0.1", "9.9.9.9"], &["Some Hosting"]), quiet, "a VPN is on");
        assert_eq!(run(&["194.242.2.4"], &["Some Hosting"]), quiet);
        assert_eq!(run(&[], &["Quad9"]), quiet);
        assert_eq!(run(&["9.9.9.9"], &[]), quiet);
    }
}

//! Watches this PC's DNS servers and the Windows hosts file, and alerts when either changes. Also decides whether the
//! DNS service this PC is set to is the one that really answers (`compare`, used by the privacy check).

use crate::model::DnsServer;
use crate::network::probe;
use crate::notify::report_change;
use crate::store::Change;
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

/// What one scan's DNS servers mean, compared with the saved ones.
#[derive(Debug, PartialEq)]
enum Step {
    /// Nothing changed, or Windows gave no DNS this time.
    Same,
    /// The first DNS seen: this is what's normal here.
    Learn,
    /// Different for the first time: wait for the next scan, so a VPN connecting briefly doesn't alert.
    Wait,
    Changed,
}

fn step(saved: Option<&str>, pending: Option<&str>, now: &str) -> Step {
    match saved.unwrap_or_default() {
        old if now.is_empty() || old == now => Step::Same,
        "" => Step::Learn,
        _ if pending == Some(now) => Step::Changed,
        _ => Step::Wait,
    }
}

/// DNS servers and the hosts file: alert when they change (malware changes them to redirect websites).
pub(crate) async fn dns_check(app: &AppHandle, t: i64, dns: &[String], router: &str) {
    dns_servers_check(app, t, &dns.join(","), router).await;
    hosts_check(app, t).await;
}

async fn dns_servers_check(app: &AppHandle, t: i64, now: &str, router: &str) {
    let state = app.state::<AppState>();
    let s = &state.store;
    // couldn't read the saved ones: compare next time
    let (Ok(old), Ok(pending)) = (s.get("dns").await, s.get("dns-pending").await) else {
        return;
    };
    let next = step(old.as_deref(), pending.as_deref(), now);
    if next == Step::Changed {
        let old = old.unwrap_or_default();
        let names = |v: &str| {
            let names: Vec<String> = v.split(',').map(|ip| probe::dns_name(ip, router)).collect();
            names.join(", ")
        };
        let body = format!(
            "This PC now looks up websites through {} instead of {}. Fine if you changed it or installed a VPN; \
             if not, something may be redirecting your browsing.",
            names(now),
            names(&old)
        );
        if !report_change(
            app,
            t,
            "dns-changed",
            Change { old: &old, new: now },
            "This PC's DNS settings changed",
            &body,
        )
        .await
        {
            return;
        }
    }
    if matches!(next, Step::Learn | Step::Changed) {
        let _ = s.set("dns", now).await;
    }
    let _ = s.set("dns-pending", if next == Step::Wait { now } else { "" }).await;
}

async fn hosts_check(app: &AppHandle, t: i64) {
    let state = app.state::<AppState>();
    let s = &state.store;
    // couldn't read it this time (locked for a moment): skip, rather than report every line as removed
    let Some(hosts) = probe::hosts_entries().map(|h| h.join("\n")) else {
        return;
    };
    match s.get("hosts").await {
        Err(_) => {} // couldn't read the last one: compare next time
        Ok(None) => {
            let _ = s.set("hosts", &hosts).await;
        }
        Ok(Some(old)) if old != hosts => {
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
            let change = Change { old: &old, new: &hosts };
            if report_change(app, t, "hosts-changed", change, "The Windows hosts file changed", &body).await {
                let _ = s.set("hosts", &hosts).await;
            }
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

    #[test]
    fn learns_first_then_alerts_after_two_scans() {
        assert_eq!(step(None, None, "9.9.9.9"), Step::Learn);
        assert_eq!(step(Some("9.9.9.9"), None, "9.9.9.9"), Step::Same);
        assert_eq!(step(Some("9.9.9.9"), None, "10.2.0.1"), Step::Wait);
        assert_eq!(step(Some("9.9.9.9"), Some("10.2.0.1"), "10.2.0.1"), Step::Changed);
        assert_eq!(step(Some("9.9.9.9"), Some("10.2.0.1"), "10.3.0.1"), Step::Wait);
    }

    /// Windows sometimes gives no DNS (offline, just woken up). That is neither what's normal here nor a change.
    #[test]
    fn no_answer_is_never_the_normal_dns() {
        assert_eq!(step(None, None, ""), Step::Same);
        assert_eq!(step(Some("9.9.9.9"), Some(""), ""), Step::Same);
        assert_eq!(
            step(Some(""), Some("9.9.9.9"), "9.9.9.9"),
            Step::Learn,
            "saved by an older version"
        );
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

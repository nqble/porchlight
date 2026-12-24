//! The router's own network services: port openings devices asked for (UPnP, `network/upnp.rs`) and who hands
//! out addresses (DHCP, `network/dhcp.rs`). Each has a learned baseline; a change raises an alert.

use crate::network::{dhcp, probe, scan, upnp};
use crate::notify::{device_label, notify};
use crate::{debug, model, store};
use crate::{now_ms, AppState};
use model::{Device, PortMap};
use std::collections::BTreeSet;
use std::net::Ipv4Addr;
use std::time::Duration;
use tauri::{AppHandle, Manager};

pub(crate) async fn router_network_now(app: &AppHandle) -> Result<(model::Upnp, model::Dhcp), String> {
    // one check at a time: wait for a running scan (which does the same checks) to finish
    let state = app.state::<AppState>();
    let _guard = state.scan_lock.lock().await;
    let info = tauri::async_runtime::spawn_blocking(|| {
        let con = wmi::WMIConnection::new().map_err(|e| format!("Windows (WMI): {e}"))?;
        scan::net_info(&con)
    })
    .await
    .map_err(|e| e.to_string())??;
    let u = upnp_check(app, now_ms(), info.my_ip, info.router, true).await;
    let d = dhcp_check(app, now_ms(), &info, true).await;
    match (&u.error, &d.error) {
        (None, None) => Ok((u, d)),
        (a, b) => Err([
            a.as_ref().map(|e| format!("open ports: {e}")),
            b.as_ref().map(|e| format!("address handout: {e}")),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join("; ")),
    }
}

pub(crate) async fn kv_json<T: serde::de::DeserializeOwned>(s: &store::Store, key: &str) -> Option<T> {
    s.get(key)
        .await
        .ok()
        .flatten()
        .and_then(|j| serde_json::from_str(&j).ok())
}

/// The device at a home address: its hardware address (for alerts) and the name the dashboard shows.
pub(crate) fn who_at(devices: &[Device], ip: &str) -> (String, String) {
    // old devices keep the last address they had: the one seen most recently is the one there now
    match devices
        .iter()
        .filter(|d| d.ip == ip)
        .max_by(|a, b| a.last_seen.total_cmp(&b.last_seen))
    {
        Some(d) => (d.mac.clone(), device_label(d)),
        None => (ip.to_string(), format!("The device at {ip}")),
    }
}

/// Port-forward watch (UPnP), after every scan: which ports devices asked the router to open to the internet.
/// The first answer is learned as normal; later, a device opening something new alerts. The router's UPnP
/// address is remembered; when the router doesn't offer UPnP it is looked for again at most once an hour.
pub(crate) async fn upnp_check(app: &AppHandle, t: i64, my_ip: Ipv4Addr, router: Ipv4Addr, force: bool) -> model::Upnp {
    let s = &app.state::<AppState>().store;
    let prev: model::Upnp = kv_json(s, "upnp").await.unwrap_or_default();
    // the remembered services ("address|service" lines), only if they are on this router
    let cached: Vec<(String, String)> = s
        .get("upnp-url")
        .await
        .ok()
        .flatten()
        .unwrap_or_default()
        .lines()
        .filter_map(|l| l.split_once('|'))
        .filter(|(u, _)| upnp::host_is(u, router))
        .map(|(u, v)| (u.to_string(), v.to_string()))
        .collect();
    // no answer, or no usable answer: ask again at most once an hour
    if !force
        && cached.is_empty()
        && matches!(prev.state.as_str(), "off" | "error")
        && prev.checked.is_some_and(|c| t - (c as i64) < 55 * 60_000)
    {
        return prev;
    }
    let r = tauri::async_runtime::spawn_blocking(move || -> Result<Option<(String, Vec<PortMap>)>, String> {
        let deadline = std::time::Instant::now() + upnp::LIST_TIME;
        let join = |v: &[(String, String)]| v.iter().map(|(u, s)| format!("{u}|{s}")).collect::<Vec<_>>().join("\n");
        let mut cached_err = None;
        if !cached.is_empty() {
            match upnp::all_mappings(&cached, deadline) {
                Ok(m) => return Ok(Some((join(&cached), m))),
                Err(e) => cached_err = Some(e),
            }
        }
        let Some(loc) = upnp::discover(my_ip, router, Duration::from_secs(3))? else {
            // the router answered before: one missed answer (a restart, a Wi-Fi hiccup) isn't "UPnP is off"
            return match cached_err {
                Some(e) => Err(e),
                None => Ok(None),
            };
        };
        let services = upnp::describe(&loc, router)?;
        let m = upnp::all_mappings(&services, deadline)?;
        Ok(Some((join(&services), m)))
    })
    .await
    .unwrap_or_else(|e| Err(e.to_string()));
    let mut v = model::Upnp {
        checked: Some(t as f64),
        ..Default::default()
    };
    match r {
        Ok(Some((key, maps))) => {
            let _ = s.set("upnp-url", &key).await;
            v.state = "ok".into();
            v.maps = maps;
        }
        Ok(None) => {
            let _ = s.set("upnp-url", "").await;
            v.state = "off".into();
        }
        Err(e) => {
            v.state = "error".into();
            v.error = Some(e);
            v.maps = prev.maps.clone();
        }
    }
    if force || v.state != prev.state || v.maps.len() != prev.maps.len() {
        debug::log(
            app,
            &format!(
                "port-forward watch: {} ({} open){}",
                v.state,
                v.maps.len(),
                v.error.as_ref().map(|e| format!(": {e}")).unwrap_or_default()
            ),
        );
    }
    if v.state == "ok" {
        let devices = s.devices().await.unwrap_or_default();
        let found: Vec<(String, &PortMap)> = v.maps.iter().map(|m| (upnp::key(m), m)).collect();
        // "upnp-seen" replaces the older "upnp-known", whose keys didn't include the outside port
        let Ok(known) = s.get("upnp-seen").await else {
            let _ = s.set("upnp", &serde_json::to_string(&v).unwrap_or_default()).await;
            return v; // couldn't read what was seen before: compare next time instead of learning blindly
        };
        let mut all: BTreeSet<String> = known
            .as_deref()
            .unwrap_or("")
            .lines()
            .filter(|l| !l.is_empty())
            .map(String::from)
            .collect();
        let mut failed: Vec<String> = vec![];
        if known.is_some() {
            for (k, m) in found.iter().filter(|(k, _)| !all.contains(k)) {
                let (mac, name) = who_at(&devices, &m.internal_client);
                let called = if m.description.is_empty() {
                    String::new()
                } else {
                    format!(" (it called it \"{}\")", m.description)
                };
                let body = format!(
                    "{name} ({}) asked your router to open {} port {} to the internet{called}. Game consoles, video calls and \
                     some apps do this on purpose. Turning off UPnP in the router's \
                     settings stops all of these.",
                    m.internal_client, m.protocol, m.external_port
                );
                let title = format!("{name} opened a port on your router");
                debug::log(app, &format!("port-forward watch: new {k}"));
                match s.add_alert_distinct(t, "port-opened", Some(&mac), &title, &body).await {
                    Ok(true) => notify(app, &title, &body),
                    Ok(false) => {}
                    Err(_) => failed.push(k.clone()), // not saved: try again next check
                }
            }
        }
        // the first answer is the baseline (no alerts); afterwards everything reported joins it
        all.extend(found.into_iter().map(|(k, _)| k).filter(|k| !failed.contains(k)));
        let _ = s
            .set("upnp-seen", &all.into_iter().collect::<Vec<_>>().join("\n"))
            .await;
    }
    let _ = s.set("upnp", &serde_json::to_string(&v).unwrap_or_default()).await;
    v
}

/// The addresses of devices you said hand out addresses on purpose.
pub(crate) async fn accepted_dhcp(s: &store::Store) -> Result<BTreeSet<String>, String> {
    let list = s.get("dhcp-accepted").await?.unwrap_or_default();
    Ok(list.split(',').filter(|x| !x.is_empty()).map(String::from).collect())
}

/// Address handout (DHCP): this PC's own address source after every scan, and a request on the network at most
/// once an hour (only the router should answer). Also watches the DNS servers the router hands out, which an
/// attacker who gets into a router changes to redirect websites.
pub(crate) async fn dhcp_check(app: &AppHandle, t: i64, info: &scan::NetInfo, force: bool) -> model::Dhcp {
    let s = &app.state::<AppState>().store;
    let prev: model::Dhcp = kv_json(s, "dhcp").await.unwrap_or_default();
    let devices = s.devices().await.unwrap_or_default();
    let (router, rs) = (info.router, info.router.to_string());
    let mut v = prev.clone();
    // devices you said hand out addresses on purpose (a Pi-hole, a NAS)
    let Ok(accepted) = accepted_dhcp(s).await else {
        return prev;
    };
    let mine = |a: Ipv4Addr| a == router || accepted.contains(&a.to_string());
    // Windows reports 255.255.255.255 when the address didn't come from a server (a fallback setting)
    let real = |a: &Ipv4Addr| !a.is_broadcast() && !a.is_unspecified();
    v.pc_server = info.dhcp_server.filter(real).map(|a| a.to_string());
    if let Some(ps) = info.dhcp_server.filter(real).filter(|a| !mine(*a)) {
        let (mac, name) = who_at(&devices, &ps.to_string());
        let body = format!(
            "This PC got its network address from {name} ({ps}), not from your router ({rs}). That device can redirect \
             this PC's traffic and website lookups. Unplug devices you don't recognize."
        );
        if s.add_alert(
            t,
            "dhcp-rogue",
            Some(&mac),
            "Another device is handing out network addresses",
            &body,
        )
        .await
        .unwrap_or(false)
        {
            notify(app, "Another device is handing out network addresses", &body);
        }
    }
    if force || prev.checked.is_none_or(|c| t - (c as i64) >= 55 * 60_000) {
        let Ok(saved) = s.get("dhcp-seed").await else {
            return prev;
        };
        let seed = match saved.and_then(|v| v.parse::<u64>().ok()) {
            Some(x) => x,
            None => {
                let x =
                    (chrono::Utc::now().timestamp_nanos_opt().unwrap_or(t) as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                let _ = s.set("dhcp-seed", &x.to_string()).await;
                x
            }
        };
        let (my_ip, mac) = (info.my_ip, dhcp::fake_mac(seed));
        let r = tauri::async_runtime::spawn_blocking(move || dhcp::probe(my_ip, mac, Duration::from_secs(3)))
            .await
            .unwrap_or_else(|e| Err(e.to_string()));
        v.checked = Some(t as f64);
        v.error = None;
        match r {
            Err(e) => {
                v.state = "error".into();
                v.error = Some(e);
            }
            Ok(offers) if offers.is_empty() => {
                v.state = "unavailable".into();
                v.servers.clear();
                v.dns.clear();
            }
            Ok(offers) => {
                // who really answered (the sender), not who it claims to be: anyone can claim to be the router
                v.servers = offers.iter().map(|o| o.from.to_string()).fold(vec![], |mut a, x| {
                    if !a.contains(&x) {
                        a.push(x);
                    }
                    a
                });
                let is_router = |o: &dhcp::Offer| o.from == router && o.server == router;
                let rogue: Vec<&dhcp::Offer> = offers.iter().filter(|o| !is_router(o) && !mine(o.from)).collect();
                v.state = if rogue.is_empty() { "ok" } else { "rogue" }.into();
                v.dns.clear();
                for o in rogue {
                    let (mac, name) = who_at(&devices, &o.from.to_string());
                    let sends = o
                        .gateway
                        .filter(|g| *g != router)
                        .map(|g| format!(" and tells devices to send their traffic to {g}"))
                        .unwrap_or_default();
                    let body = format!(
                        "{name} ({}) answered a request for a network address, as only your router ({rs}) should. It offered {}{sends}. \
                         Devices that take an address from it can have their traffic and website lookups redirected. Unplug devices \
                         you don't recognize.",
                        o.from, o.offered
                    );
                    if s.add_alert(
                        t,
                        "dhcp-rogue",
                        Some(&mac),
                        "Another device is handing out network addresses",
                        &body,
                    )
                    .await
                    .unwrap_or(false)
                    {
                        notify(app, "Another device is handing out network addresses", &body);
                    }
                }
                if let Some(ro) = offers.iter().find(|o| is_router(o)) {
                    v.dns = ro.dns.iter().map(|d| probe::dns_name(&d.to_string(), &rs)).collect();
                    // in a fixed order: the same servers handed out in another order aren't a change
                    let mut sorted: Vec<String> = ro.dns.iter().map(|d| d.to_string()).collect();
                    sorted.sort();
                    let now_dns = sorted.join(",");
                    let same = |old: &str| {
                        let mut o: Vec<&str> = old.split(',').collect();
                        o.sort();
                        o.join(",") == now_dns
                    };
                    match s.get("dhcp-dns").await {
                        Err(_) => {} // couldn't read the last one: compare next time
                        Ok(Some(old)) if !same(&old) && !now_dns.is_empty() => {
                            let body = format!(
                                "Your router now tells devices to look up websites through {} instead of {}. If you didn't change this in \
                                 the router's settings, someone else may have: sign in to the router ({rs}), check its DNS setting and change \
                                 its admin password.",
                                now_dns.replace(',', ", "), old.replace(',', ", ")
                            );
                            // if it couldn't be saved, keep the old one so it's reported next time
                            if let Ok(saved) = s
                                .add_alert_distinct(
                                    t,
                                    "router-dns-changed",
                                    None,
                                    "Your router changed the DNS it gives devices",
                                    &body,
                                )
                                .await
                            {
                                if saved {
                                    notify(app, "Your router changed the DNS it gives devices", &body);
                                }
                                let _ = s.set("dhcp-dns", &now_dns).await;
                            }
                        }
                        Ok(None) if !now_dns.is_empty() => {
                            let _ = s.set("dhcp-dns", &now_dns).await;
                        }
                        _ => {}
                    }
                }
            }
        }
        debug::log(
            app,
            &format!(
                "address handout: {} (answered: {}; router DNS: {}){}",
                v.state,
                v.servers.join(", "),
                v.dns.join(", "),
                v.error.as_ref().map(|e| format!(": {e}")).unwrap_or_default()
            ),
        );
    }
    if v.state.is_empty() {
        v.state = "unchecked".into();
    }
    let _ = s.set("dhcp", &serde_json::to_string(&v).unwrap_or_default()).await;
    v
}

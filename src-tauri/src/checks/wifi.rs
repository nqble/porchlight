//! Nearby Wi-Fi networks: listens (never connects) for copies of the home Wi-Fi's name that don't belong to
//! the home router. The radio scan itself is `network/probe.rs` (`wifi_scan`).

use crate::network::probe;
use crate::notify::notify;
use crate::{model, store};
use crate::{now_ms, AppState};
use model::{Nearby, Wifi};
use tauri::{AppHandle, Manager};

/// Bytes 2-4 of a hardware address, ignoring the "locally administered" bit: routers give their extra Wi-Fi
/// networks addresses that differ only there.
pub(crate) fn mac_core(mac: &str) -> String {
    let p: Vec<&str> = mac.split(':').collect();
    if p.len() < 4 {
        return mac.to_string();
    }
    let first = u8::from_str_radix(p[0], 16).unwrap_or(0) & !0x02;
    format!("{first:02X}:{}:{}", p[1], p[2])
}

/// Listens for nearby Wi-Fi networks: your Wi-Fi's signal at this PC, and fake copies of it (same name, but an
/// access point that doesn't belong to your router, or an open one when yours has a password).
pub(crate) async fn wifi_check(app: &AppHandle, t: i64) {
    let state = app.state::<AppState>();
    let s = &state.store;
    let Ok(Ok(list)) = tauri::async_runtime::spawn_blocking(probe::wifi_scan).await else {
        let _ = s.set("wifi-state", "off").await;
        let _ = s.set("wifi-checked", &t.to_string()).await;
        return;
    };
    // which network is home: chosen in the app, or the one broadcast by the router itself
    let mut home = s.get("home-ssid").await.ok().flatten().filter(|h| !h.is_empty());
    if home.is_none() {
        let rmac = s
            .get("router-id")
            .await
            .ok()
            .flatten()
            .and_then(|r| r.split_once('|').map(|(_, m)| m.to_string()));
        if let Some(rmac) = rmac {
            let rp: String = rmac.split(':').skip(1).take(3).collect::<Vec<_>>().join(":");
            home = list
                .iter()
                .find(|b| b.bssid.split(':').skip(1).take(3).collect::<Vec<_>>().join(":") == rp && !b.ssid.is_empty())
                .map(|b| b.ssid.clone());
            if let Some(h) = &home {
                let _ = s.set("home-ssid", h).await;
            }
        }
    }
    let mut known: Vec<String> = s
        .get("known-bssids")
        .await
        .ok()
        .flatten()
        .map(|k| k.split(',').filter(|x| !x.is_empty()).map(String::from).collect())
        .unwrap_or_default();
    let learning = s
        .get("wifi-learn")
        .await
        .ok()
        .flatten()
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(0)
        < 2;
    let mut nearby: Vec<Nearby> = Vec::new();
    let mut alerts: Vec<(String, String)> = Vec::new();
    let home_secure = home.as_ref().is_some_and(|h| {
        list.iter()
            .any(|b| &b.ssid == h && b.auth != "Open" && known.contains(&b.bssid))
    }) || home
        .as_ref()
        .is_some_and(|h| list.iter().filter(|b| &b.ssid == h).all(|b| b.auth != "Open"));
    for b in &list {
        let is_home_name = home.as_ref() == Some(&b.ssid);
        let mut suspicious = false;
        if is_home_name && !known.contains(&b.bssid) {
            let same_maker = known.iter().any(|k| mac_core(k) == mac_core(&b.bssid));
            if learning || same_maker {
                known.push(b.bssid.clone());
            } else {
                suspicious = true;
                alerts.push((b.bssid.clone(), format!(
                    "A Wi-Fi network named \"{}\" (like yours) is being broadcast by a device that isn't your router ({}, signal {}%). \
                     It could be a new extender you added, or a fake copy set up to catch your devices. If you didn't add one, ask someone who knows networks to take a look.",
                    b.ssid, b.bssid, b.signal)));
            }
        }
        if is_home_name && b.auth == "Open" && home_secure {
            suspicious = true;
            alerts.push((b.bssid.clone(), format!(
                "An open network (no password) named \"{}\", like yours, is nearby ({}). Phones may join it by mistake. \
                 This is a classic fake Wi-Fi trick; ask someone who knows networks to take a look.", b.ssid, b.bssid)));
        }
        nearby.push(Nearby {
            ssid: b.ssid.clone(),
            bssid: b.bssid.clone(),
            auth: b.auth.clone(),
            signal: b.signal,
            band: b.band.clone(),
            channel: b.channel,
            home: is_home_name && !suspicious,
            suspicious,
        });
    }
    for (bssid, body) in alerts {
        if s.add_alert(t, "rogue-wifi", Some(&bssid), "A copy of your Wi-Fi is nearby", &body)
            .await
            .unwrap_or(false)
        {
            notify(app, "A copy of your Wi-Fi is nearby", &body);
        }
    }
    if home.is_some() {
        let n = s
            .get("wifi-learn")
            .await
            .ok()
            .flatten()
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(0);
        let _ = s.set("wifi-learn", &(n + 1).min(99).to_string()).await;
        let _ = s.set("known-bssids", &known.join(",")).await;
    }
    let signal = nearby.iter().filter(|n| n.home).map(|n| n.signal).max();
    let _ = s.record_wifi(t, if home.is_some() { signal } else { None }).await;
    nearby.sort_by(|a, b| {
        b.home
            .cmp(&a.home)
            .then(b.suspicious.cmp(&a.suspicious))
            .then(b.signal.cmp(&a.signal))
    });
    let _ = s
        .set("wifi-nearby", &serde_json::to_string(&nearby).unwrap_or_default())
        .await;
    let _ = s.set("wifi-state", if home.is_some() { "ok" } else { "pick" }).await;
    let _ = s.set("wifi-checked", &t.to_string()).await;
}

/// The "Listen for nearby Wi-Fi" switch in Settings was saved.
pub(crate) async fn set_listening(s: &store::Store, on: bool) -> Result<(), String> {
    if !on {
        return s.set("wifi-state", "disabled").await;
    }
    if s.get("wifi-state").await?.as_deref() == Some("disabled") {
        s.remove("wifi-state").await?; // not checked yet: the next scan listens
    }
    Ok(())
}

pub(crate) async fn wifi_view(s: &store::Store) -> Result<Wifi, String> {
    Ok(Wifi {
        state: s.get("wifi-state").await?.unwrap_or_else(|| "unknown".into()),
        home_ssid: s.get("home-ssid").await?.filter(|h| !h.is_empty()),
        connected_network: s.get("connected-network").await?.filter(|h| !h.is_empty()),
        nearby: s
            .get("wifi-nearby")
            .await?
            .and_then(|j| serde_json::from_str(&j).ok())
            .unwrap_or_default(),
        history: s.wifi_history(now_ms() - 7 * 24 * 3600 * 1000).await?,
        checked: s.get("wifi-checked").await?.and_then(|v| v.parse::<f64>().ok()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turning_listening_on_again_no_longer_says_it_is_off() {
        tauri::async_runtime::block_on(async {
            let s = store::temp_store("listen").await;
            set_listening(&s, false).await.unwrap();
            assert_eq!(wifi_view(&s).await.unwrap().state, "disabled");
            set_listening(&s, true).await.unwrap();
            assert_eq!(wifi_view(&s).await.unwrap().state, "unknown", "until the next scan");
            // any other setting saved later leaves the last result alone
            s.set("wifi-state", "ok").await.unwrap();
            set_listening(&s, true).await.unwrap();
            assert_eq!(wifi_view(&s).await.unwrap().state, "ok");
        });
    }
}

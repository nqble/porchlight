//! The privacy check, which leaves the home network (off at first; Settings turns it on). The speed test is
//! `speedtest.rs`.
//! - public_info(): am.i.mullvad.net tells which address and provider the internet sees.
//! - dns_check(): a made-up name under dnsleak.am.i.mullvad.net; Mullvad answers with the DNS servers that
//!   looked it up, so it shows whether lookups really go to Mullvad.
use crate::model::DnsServer;
use std::time::Duration;

fn agent(timeout_s: u64) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(timeout_s)))
        .user_agent("porchlight")
        .build()
        .into()
}

pub struct Public {
    pub ip: String,
    pub provider: String,
    pub location: String,
}

pub fn public_info() -> Result<Public, String> {
    let v: serde_json::Value = agent(15)
        .get("https://am.i.mullvad.net/json")
        .call()
        .map_err(|e| e.to_string())?
        .body_mut()
        .read_json()
        .map_err(|e| e.to_string())?;
    let s = |k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
    let location = [s("city"), s("country")]
        .into_iter()
        .filter(|x| !x.is_empty())
        .collect::<Vec<_>>()
        .join(", ");
    Ok(Public {
        ip: s("ip"),
        provider: s("organization"),
        location,
    })
}

pub fn dns_check() -> Result<Vec<DnsServer>, String> {
    let id: String = format!(
        "{:x}{:x}",
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
    );
    let url = format!("https://{}.dnsleak.am.i.mullvad.net/", &id[..id.len().min(30)]);
    let v: serde_json::Value = agent(20)
        .get(&url)
        .header("Accept", "application/json")
        .call()
        .map_err(|e| e.to_string())?
        .body_mut()
        .read_json()
        .map_err(|e| e.to_string())?;
    let list = v.as_array().ok_or("unexpected answer")?;
    Ok(list
        .iter()
        .map(|x| {
            let s = |k: &str| x.get(k).and_then(|y| y.as_str()).unwrap_or("").to_string();
            DnsServer {
                name: s("hostname"),
                organization: s("organization"),
                country: s("country"),
                mullvad: x.get("mullvad_dns").and_then(|y| y.as_bool()).unwrap_or(false),
            }
        })
        .collect())
}

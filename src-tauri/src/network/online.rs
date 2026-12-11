//! The only checks that leave the home network (both start off; Settings turns them on):
//! - public_info(): am.i.mullvad.net tells which address and provider the internet sees.
//! - dns_check(): a made-up name under dnsleak.am.i.mullvad.net; Mullvad answers with the DNS servers that
//!   looked it up, so it shows whether lookups really go to Mullvad.
//! - speed_test(): runs Ookla's Speedtest CLI (speedtest.net's official command-line test).
use crate::model::DnsServer;
use std::time::{Duration, Instant};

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

/// One Ookla Speedtest result.
pub struct Speed {
    pub down: f64,
    pub up: f64,
    pub ping: Option<f64>,
    pub jitter: Option<f64>,
    pub server: Option<String>,
    pub url: Option<String>,
    /// Ookla's id for the server, to ask for the same one next time.
    pub server_id: Option<i64>,
}

/// Runs Ookla's official Speedtest CLI (`speedtest.exe`), which you download yourself from speedtest.net and put in
/// the app's data folder (`ookla\speedtest.exe`); putting it there means you accept Ookla's license and privacy terms. It picks a nearby server and tests download and upload with
/// several connections, about 20 seconds. Results are also sent to Ookla, as with speedtest.net.
/// `server`: the server to test against (the one that measured fastest before), or None to let Ookla pick the
/// nearest. Some nearby servers can only do about 1 Gbps, which would make a 2 Gbps line look slow.
pub fn speed_test(exe: &std::path::Path, server: Option<i64>) -> Result<Speed, String> {
    match (server, run_ookla(exe, server)) {
        // the remembered server is gone or busy: let Ookla choose
        (Some(_), Err(_)) => run_ookla(exe, None),
        (_, r) => r,
    }
}

fn run_ookla(exe: &std::path::Path, server: Option<i64>) -> Result<Speed, String> {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    if !exe.exists() {
        return Err(format!("The speed test needs Ookla's free Speedtest CLI. Download it from speedtest.net/apps/cli and put speedtest.exe here: {}", exe.display()));
    }
    let mut cmd = Command::new(exe);
    cmd.args(["--accept-license", "--accept-gdpr", "--format=json", "--progress=no"]);
    if let Some(id) = server {
        cmd.arg(format!("--server-id={id}"));
    }
    let mut child = cmd
        .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Couldn't start speedtest.exe: {e}"))?;
    // give up after 2 minutes (a normal test takes about 20 seconds)
    let deadline = Instant::now() + Duration::from_secs(120);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(250)),
            _ => {
                let _ = child.kill();
                return Err("The speed test took too long and was stopped.".into());
            }
        }
    }
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&out.stdout);
    let err = String::from_utf8_lossy(&out.stderr);
    // the JSON result is the line with "type":"result"; other lines are log messages
    let v: serde_json::Value = text
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .find(|v| v.get("type").and_then(|t| t.as_str()) == Some("result"))
        .ok_or_else(|| {
            let msg = format!("{text} {err}");
            if msg.to_lowercase().contains("socket")
                || msg.to_lowercase().contains("network")
                || msg.to_lowercase().contains("configuration")
            {
                "Couldn't reach Ookla. If a firewall blocks speedtest.exe, allow it and try again.".to_string()
            } else {
                format!(
                    "Ookla's test didn't give a result: {}",
                    msg.trim().chars().take(200).collect::<String>()
                )
            }
        })?;
    // Ookla's "bandwidth" (bytes/s) sometimes comes back as a huge negative number (an overflow in the CLI,
    // seen 2026-12-10). Then work it out from the bytes moved and the time taken; reject anything impossible.
    let mbps = |k: &str| {
        let x = v.get(k)?;
        let ok = |m: f64| (m.is_finite() && m > 0.0 && m < 100_000.0).then_some(m);
        let from_bw = x
            .get("bandwidth")
            .and_then(|b| b.as_f64())
            .map(|b| b * 8.0 / 1e6)
            .and_then(ok);
        let from_bytes = || {
            let bytes = x.get("bytes")?.as_f64()?;
            let ms = x.get("elapsed")?.as_f64()?;
            ok(bytes * 8.0 / 1e3 / ms)
        };
        from_bw.or_else(from_bytes).map(|m| (m * 10.0).round() / 10.0)
    };
    let num = |a: &str, b: &str| {
        v.get(a)
            .and_then(|x| x.get(b))
            .and_then(|y| y.as_f64())
            .map(|f| (f * 10.0).round() / 10.0)
    };
    let server = v.get("server").map(|s| {
        let g = |k: &str| s.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
        [g("name"), g("location")]
            .into_iter()
            .filter(|x| !x.is_empty())
            .collect::<Vec<_>>()
            .join(", ")
    });
    Ok(Speed {
        down: mbps("download").ok_or("Ookla's download result didn't make sense; try again.")?,
        up: mbps("upload").ok_or("Ookla's upload result didn't make sense; try again.")?,
        ping: num("ping", "latency"),
        jitter: num("ping", "jitter"),
        server,
        url: v
            .get("result")
            .and_then(|r| r.get("url"))
            .and_then(|u| u.as_str())
            .map(String::from),
        server_id: v
            .get("server")
            .and_then(|s| s.get("id"))
            .and_then(|i| i.as_i64().or_else(|| i.as_str()?.parse().ok())),
    })
}

//! Developer tools. None of this changes what the app protects; it only makes checks run on demand and
//! shows what happened.
//! - A log, `debug.log` in the data folder (kept under 1 MB): scans, checks, alerts and errors with times.
//! - Command-line triggers for the running app: `porchlight.exe --run <action>` hands the action to the
//!   app already in the tray (the firewall allows it, not a test program) and logs the result.
//! - The same actions from the hidden Developer section in Settings.
use crate::{now_ms, AppState};
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use tauri::{AppHandle, Emitter, Manager};

const MAX_LOG: u64 = 1_000_000;

pub fn log_path(app: &AppHandle) -> PathBuf {
    app.state::<AppState>().data_dir.join("debug.log")
}

/// One line in debug.log. When the file passes 1 MB the older half is dropped.
pub fn log(app: &AppHandle, msg: &str) {
    let p = log_path(app);
    if std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0) > MAX_LOG {
        if let Ok(old) = std::fs::read_to_string(&p) {
            let mut keep = old.len() / 2;
            while !old.is_char_boundary(keep) {
                keep += 1;
            }
            let cut = old[keep..].find('\n').map_or(keep, |i| keep + i + 1);
            let _ = std::fs::write(&p, &old[cut..]);
        }
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&p) {
        let _ = writeln!(f, "{} {msg}", chrono::Local::now().format("%Y-%m-%d %H:%M:%S"));
    }
}

pub fn log_tail(app: &AppHandle, lines: usize) -> String {
    let text = std::fs::read_to_string(log_path(app)).unwrap_or_default();
    let all: Vec<&str> = text.lines().collect();
    all[all.len().saturating_sub(lines)..].join("\n")
}

/// The actions (Settings > Developer and `--run`). Returns a one-line result for the log and the screen.
pub const ACTIONS: &[(&str, &str)] = &[
    ("scan", "Scan for devices now"),
    ("online-check", "Privacy check (DNS and public address)"),
    ("speed-test", "Speed test"),
    ("wifi-check", "Listen for nearby Wi-Fi"),
    ("router-check", "Check the router's open services"),
    (
        "router-network",
        "Ports opened through the router, and who hands out addresses",
    ),
    ("summary", "Write the weekly summary file (wifi-week.json)"),
    ("update-check", "Check for a newer version now"),
    ("simulate-new-device", "Simulate: a new device joined"),
    ("simulate-rogue-wifi", "Simulate: a copy of your Wi-Fi"),
    ("simulate-dns-leak", "Simulate: DNS bypassed"),
    ("simulate-risky", "Simulate: a risky service open"),
    ("simulate-port-opened", "Simulate: a device opened a port on the router"),
    ("simulate-rogue-dhcp", "Simulate: another device hands out addresses"),
    ("clear-test-alerts", "Remove simulated alerts"),
    (
        "reset-dns",
        "Forget the DNS and hosts-file baseline (relearned next scan)",
    ),
    (
        "reset-wifi",
        "Forget your Wi-Fi's known access points (relearned in 2 scans)",
    ),
    ("reset-online", "Make the privacy check due now"),
    ("dump", "Save everything the app knows to dump.json"),
];

pub async fn run(app: &AppHandle, action: &str) -> Result<String, String> {
    let state = app.state::<AppState>();
    let s = &state.store;
    let started = std::time::Instant::now();
    log(app, &format!("action {action}: start"));
    let r: Result<String, String> = match action {
        "scan" => crate::checks::devices::run_scan(app).await.map(|_| "scan finished".into()),
        "online-check" => {
            if !crate::checks::internet::online_checks(app).await { return Err("a speed test is running".into()); }
            let o = crate::checks::internet::online_view(s).await?;
            Ok(format!("public {} ({}), {}{}", o.public_ip.clone().unwrap_or_default(), o.provider.clone().unwrap_or_default(), crate::checks::internet::dns_summary(&o),
                o.error.map(|e| format!(", error: {e}")).unwrap_or_default()))
        }
        "speed-test" => crate::checks::internet::speed_test(app).await.map(|(d, u)| format!("download {d} Mbps, upload {u} Mbps")),
        "wifi-check" => {
            crate::checks::wifi::wifi_check(app, now_ms()).await;
            let w = crate::checks::wifi::wifi_view(s).await?;
            Ok(format!("state {}, home {:?}, {} access points heard", w.state, w.home_ssid, w.nearby.len()))
        }
        "router-check" => {
            let st = s.status().await?;
            let dev = s.devices().await?.into_iter().filter(|d| d.ip == st.router).max_by(|a, b| a.last_seen.total_cmp(&b.last_seen)).ok_or("router not in the device list yet")?;
            let ports = crate::checks::devices::check_device_ports(app, &dev).await?;
            Ok(format!("router {}: {}", st.router, if ports.is_empty() { "nothing open".into() } else { ports.iter().map(|p| format!("{} {}", p.port, p.service)).collect::<Vec<_>>().join(", ") }))
        }
        "router-network" => crate::checks::router_network::router_network_now(app).await.map(|(u, d)| format!(
            "port-forward watch {} ({} open: {}); address handout {} (answered: {}; router DNS: {}; this PC from {})",
            u.state, u.maps.len(), u.maps.iter().map(|m| format!("{} {} -> {}:{} {:?}", m.protocol, m.external_port, m.internal_client, m.internal_port, m.description)).collect::<Vec<_>>().join(", "),
            d.state, d.servers.join(", "), d.dns.join(", "), d.pc_server.unwrap_or_else(|| "a fixed setting".into())
        )),
        "summary" => crate::checks::health::write_week_summary(app).await.map(|_| "wifi-week.json written".into()),
        "update-check" => crate::checks::updates::check_now(app).await.map(|u| match u {
            Some(u) => format!("version {} is available", u.version),
            None => "up to date".into(),
        }),
        a if a.starts_with("simulate-") => {
            let (kind, title, body) = match a {
                "simulate-new-device" => ("arrival", "[Test] New device on your Wi-Fi", "A simulated device joined. This is a test from Developer tools."),
                "simulate-rogue-wifi" => ("rogue-wifi", "[Test] A copy of your Wi-Fi is nearby", "A simulated fake copy of your Wi-Fi. This is a test from Developer tools."),
                "simulate-dns-leak" => ("dns-leak", "[Test] Some website lookups skip your DNS", "A simulated DNS bypass. This is a test from Developer tools."),
                "simulate-risky" => ("risky-ports", "[Test] A device has a risky service open", "A simulated risky service. This is a test from Developer tools."),
                "simulate-port-opened" => ("port-opened", "[Test] A device opened a port on your router", "A simulated port opening. This is a test from Developer tools."),
                "simulate-rogue-dhcp" => ("dhcp-rogue", "[Test] Another device is handing out network addresses", "A simulated second address handout. This is a test from Developer tools."),
                _ => return Err(format!("unknown action {a}")),
            };
            // a unique device id, so the 24-hour de-duplication of alerts doesn't hide repeated tests
            let id = format!("TEST-{}", now_ms());
            s.add_alert(now_ms(), kind, Some(&id), title, body).await?;
            crate::notify::show_note(app, title, body);
            crate::tray::update_tray(app, &s.status().await.unwrap_or_default()).await;
            Ok(format!("{title} added and notified"))
        }
        "clear-test-alerts" => {
            let n = s.clear_test_alerts().await?;
            crate::tray::update_tray(app, &s.status().await.unwrap_or_default()).await;
            Ok(format!("{n} test alerts removed"))
        }
        "reset-dns" => { for k in ["dns", "dns-pending", "hosts"] { s.remove(k).await?; } Ok("DNS and hosts baseline cleared".into()) }
        "reset-wifi" => { for k in ["known-bssids", "wifi-learn"] { s.set(k, "").await?; } Ok("known access points cleared".into()) }
        "reset-online" => { s.set("online-checked", "0").await?; Ok("privacy check is due".into()) }
        "dump" => {
            let kv = s.kv_dump().await?;
            let devices = s.devices().await?;
            let alerts = s.alerts(now_ms() - 30 * 24 * 3600 * 1000).await?;
            let v = serde_json::json!({ "generated": chrono::Local::now().to_rfc3339(), "settings": &*state.settings.lock().unwrap(),
                "kv": kv.into_iter().collect::<std::collections::BTreeMap<_, _>>(), "devices": devices, "alerts": alerts });
            let p = state.data_dir.join("dump.json");
            std::fs::write(&p, serde_json::to_string_pretty(&v).unwrap_or_default()).map_err(|e| e.to_string())?;
            Ok(format!("saved {}", p.display()))
        }
        other => Err(format!("unknown action {other}; known: {}", ACTIONS.iter().map(|a| a.0).collect::<Vec<_>>().join(", "))),
    };
    let ms = started.elapsed().as_millis();
    match &r {
        Ok(m) => log(app, &format!("action {action}: ok in {ms} ms: {m}")),
        Err(e) => log(app, &format!("action {action}: FAILED in {ms} ms: {e}")),
    }
    let _ = app.emit("dashboard-updated", ());
    r
}

/// `--run a,b` from the command line (several actions run one after another).
pub fn from_args(app: &AppHandle, args: &[String]) -> bool {
    let Some(i) = args.iter().position(|a| a == "--run") else {
        return false;
    };
    let list: Vec<String> = args
        .get(i + 1)
        .map(|v| v.split(',').map(|x| x.trim().to_string()).collect())
        .unwrap_or_default();
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        for a in list {
            let _ = run(&app, &a).await;
        }
    });
    true
}

/// What the Developer section shows.
#[derive(serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct DebugInfo {
    pub data_dir: String,
    pub db_mb: f64,
    pub memory_mb: f64,
    pub running_minutes: f64,
    pub scanning: bool,
    pub actions: Vec<(String, String)>,
    pub log: String,
    pub kv: Vec<(String, String)>,
}

pub async fn info(app: &AppHandle) -> Result<DebugInfo, String> {
    let state = app.state::<AppState>();
    let db = std::fs::metadata(state.data_dir.join("porchlight.db"))
        .map(|m| m.len())
        .unwrap_or(0);
    Ok(DebugInfo {
        data_dir: state.data_dir.display().to_string(),
        db_mb: (db as f64 / 1e5).round() / 10.0,
        memory_mb: memory_mb(),
        running_minutes: ((now_ms() - state.started) as f64 / 60_000.0).round(),
        scanning: state.scanning.load(Ordering::Relaxed),
        actions: ACTIONS.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect(),
        log: log_tail(app, 200),
        kv: state.store.kv_dump().await?,
    })
}

/// Private memory of the app itself (not counting the window's web view, which is a separate process).
fn memory_mb() -> f64 {
    use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
    use windows::Win32::System::Threading::GetCurrentProcess;
    let mut c = PROCESS_MEMORY_COUNTERS {
        cb: std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
        ..Default::default()
    };
    // SAFETY: fills a correctly sized struct for this process.
    let ok = unsafe { GetProcessMemoryInfo(GetCurrentProcess(), &mut c, c.cb) }.is_ok();
    if ok {
        (c.WorkingSetSize as f64 / 1e5).round() / 10.0
    } else {
        0.0
    }
}

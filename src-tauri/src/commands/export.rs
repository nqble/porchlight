//! Saves the device list and the daily history as spreadsheet files (CSV) in Downloads.

use crate::notify::device_label;
use crate::AppState;
use tauri::{AppHandle, Manager, State};

/// Saves the device list and the daily history as spreadsheet files (CSV) in Downloads and shows them.
#[tauri::command]
pub async fn export_data(app: AppHandle, state: State<'_, AppState>) -> Result<String, String> {
    let dir = app.path().download_dir().map_err(|e| e.to_string())?;
    let day = chrono::Local::now().format("%Y-%m-%d");
    let q = csv_cell;
    let when = |t: f64| {
        chrono::DateTime::from_timestamp_millis(t as i64)
            .map(|d| d.with_timezone(&chrono::Local).format("%Y-%m-%d %H:%M").to_string())
            .unwrap_or_default()
    };
    let mut dev = String::from(
        "Name,Device name,Maker,Address,Hardware address,First seen,Last seen,Times seen,Open services\r\n",
    );
    for d in state.store.devices().await? {
        let ports = d
            .ports
            .as_ref()
            .map(|p| {
                p.iter()
                    .map(|o| format!("{} ({})", o.service, o.port))
                    .collect::<Vec<_>>()
                    .join("; ")
            })
            .unwrap_or_default();
        dev += &format!(
            "{},{},{},{},{},{},{},{},{}\r\n",
            q(&device_label(&d)),
            q(d.name.as_deref().unwrap_or("")),
            q(d.vendor.as_deref().unwrap_or("")),
            d.ip,
            if d.mac == "THIS-PC" { "" } else { &d.mac },
            when(d.first_seen),
            when(d.last_seen),
            d.seen_count,
            q(&ports)
        );
    }
    let mut hist =
        String::from("Day,Devices,New devices,Most at once,Internet down (minutes),Internet response (ms)\r\n");
    for d in state.store.daily(3650).await? {
        hist += &format!(
            "{},{},{},{},{},{}\r\n",
            d.day,
            d.devices,
            d.new_devices,
            d.peak,
            d.internet_down_min,
            d.internet_ms.map(|m| format!("{m:.0}")).unwrap_or_default()
        );
    }
    let f1 = dir.join(format!("Porchlight devices {day}.csv"));
    let f2 = dir.join(format!("Porchlight daily history {day}.csv"));
    // with a byte-order mark so Excel reads names with accents correctly
    std::fs::write(&f1, format!("\u{feff}{dev}")).map_err(|e| e.to_string())?;
    std::fs::write(&f2, format!("\u{feff}{hist}")).map_err(|e| e.to_string())?;
    let _ = std::process::Command::new("explorer")
        .arg(format!("/select,{}", f1.display()))
        .spawn();
    Ok(f1.display().to_string())
}

/// One quoted spreadsheet cell. Text starting with = + - @ (or a tab or line break before one) gets a leading
/// apostrophe, so Excel shows it instead of running it as a formula (device names come from the network).
pub(crate) fn csv_cell(v: &str) -> String {
    let guard = if v.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        "'"
    } else {
        ""
    };
    format!("\"{guard}{}\"", v.replace('"', "\"\""))
}

#[cfg(test)]
mod tests {
    /// Device names come from the network, so a device can call itself "=HYPERLINK(...)". Excel must show
    /// that as text, not run it as a formula.
    #[test]
    fn names_never_become_formulas() {
        for evil in ["=HYPERLINK(\"http://x\")", "+1+1", "-2+3", "@SUM(1)", "\t=1", "\r=1"] {
            let c = super::csv_cell(evil);
            assert!(c.starts_with("\"'"), "{evil:?} became {c:?}");
        }
        assert_eq!(super::csv_cell("iPad \"Jo\""), "\"iPad \"\"Jo\"\"\"");
    }
}

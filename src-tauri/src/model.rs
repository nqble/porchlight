//! About the home network only: devices, the router and the internet line (no checks of the PC itself).
//! Shapes shared with the interface. tauri-specta turns these into TypeScript types (ui/src/data/bindings.ts).
//! Times are milliseconds since 1970 as f64, so they arrive in TypeScript as plain numbers.
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Serialize, Deserialize, Type, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    /// Hardware address, upper case with colons. This PC is stored as "THIS-PC".
    pub mac: String,
    pub ip: String,
    /// The name the device gives the router (for example "Sams-iPad").
    pub name: Option<String>,
    /// Maker, from the first half of the hardware address.
    pub vendor: Option<String>,
    /// A name you chose in the app.
    pub nickname: Option<String>,
    pub first_seen: f64,
    pub last_seen: f64,
    pub seen_count: u32,
    /// Joined for the first time within the last 7 days and not marked as known.
    pub is_new: bool,
    /// Notify when this device joins the Wi-Fi.
    pub watch: bool,
    /// Services found open on the device at the last check (None = not checked yet).
    pub ports: Option<Vec<OpenPort>>,
    pub ports_checked: Option<f64>,
}

/// A network service a device answers on (found by the weekly open-services check).
#[derive(Serialize, Deserialize, Type, Clone, Debug)]
pub struct OpenPort {
    pub port: u16,
    pub service: String,
    /// A service that is a known way in for attackers (Telnet, FTP, Android debugging).
    pub risky: bool,
    pub note: String,
}

#[derive(Serialize, Deserialize, Type, Clone, Debug)]
pub struct Scan {
    pub t: f64,
    pub macs: Vec<String>,
}

/// Something worth telling you about. Security kinds: "router-changed", "router-spoof", "risky-ports",
/// "unusual-time". Informational: "arrival".
#[derive(Serialize, Deserialize, Type, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Alert {
    pub id: u32,
    pub t: f64,
    pub kind: String,
    pub mac: Option<String>,
    pub title: String,
    pub body: String,
    pub dismissed: bool,
}

/// Router and internet response, averaged over 5 minutes. None = no answer at all in that time.
#[derive(Serialize, Deserialize, Type, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct HealthPoint {
    pub t: f64,
    pub router_ms: Option<f64>,
    pub internet_ms: Option<f64>,
}

/// A stretch when the internet (or the router itself) did not answer for 2 minutes or more.
#[derive(Serialize, Deserialize, Type, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Outage {
    pub start: f64,
    pub end: f64,
    /// "internet" (router fine, internet not) or "router" (the router didn't answer either).
    pub what: String,
    pub ongoing: bool,
}

#[derive(Serialize, Deserialize, Type, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Health {
    /// Last 24 hours.
    pub points: Vec<HealthPoint>,
    /// Last 7 days, newest first.
    pub outages: Vec<Outage>,
    /// Share of checks in the last 7 days that reached the internet (0-100). None until there are checks.
    pub internet_uptime: Option<f64>,
    pub router_uptime: Option<f64>,
    /// Typical (median) internet response time in the last 24 hours.
    pub internet_typical_ms: Option<f64>,
    pub router_typical_ms: Option<f64>,
    /// When the last check ran.
    pub last_check: Option<f64>,
}

/// One day of history, kept for good (the detailed scans are kept 7 days).
#[derive(Serialize, Deserialize, Type, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct DayStat {
    /// Local date, YYYY-MM-DD.
    pub day: String,
    pub devices: u32,
    pub new_devices: u32,
    pub peak: u32,
    pub internet_down_min: u32,
    pub internet_ms: Option<f64>,
}

/// Where a device has been on the network.
#[derive(Serialize, Deserialize, Type, Clone, Debug)]
pub struct IpSpan {
    pub ip: String,
    pub first: f64,
    pub last: f64,
}

/// A Wi-Fi network this PC can hear (its radio only listens; the PC stays on its cable).
#[derive(Serialize, Deserialize, Type, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Nearby {
    pub ssid: String,
    pub bssid: String,
    pub auth: String,
    /// Signal strength as Windows shows it, 0-100%.
    pub signal: u32,
    pub band: String,
    pub channel: u32,
    /// One of your own Wi-Fi's access points.
    pub home: bool,
    /// Uses your Wi-Fi's name but doesn't look like your router (possible fake copy).
    pub suspicious: bool,
}

#[derive(Serialize, Deserialize, Type, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct WifiPoint {
    pub t: f64,
    /// Strongest signal of your Wi-Fi at this PC, 0-100%. None = not heard.
    pub signal: Option<f64>,
}

#[derive(Serialize, Deserialize, Type, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Wifi {
    /// "ok", "off" (radio off or no adapter), "pick" (can't tell which network is yours), "unknown" (not checked yet).
    pub state: String,
    pub home_ssid: Option<String>,
    /// Windows' name for the network this PC was on at the last scan (the Wi-Fi's name on Wi-Fi).
    pub connected_network: Option<String>,
    pub nearby: Vec<Nearby>,
    /// Last 7 days, one point per scan.
    pub history: Vec<WifiPoint>,
    pub checked: Option<f64>,
}

/// Result of the last scan, saved in the database between runs.
#[derive(Serialize, Deserialize, Type, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub generated: f64,
    pub network: String,
    pub router: String,
    pub my_ip: String,
    pub scan_error: Option<String>,
}

/// Everything the dashboard shows.
#[derive(Serialize, Type, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Dashboard {
    pub status: Status,
    pub devices: Vec<Device>,
    /// Last 7 days of scans: which devices answered each time.
    pub scans: Vec<Scan>,
    /// Last 30 days, newest first.
    pub alerts: Vec<Alert>,
    pub health: Health,
    /// Up to the last 180 days, oldest first.
    pub daily: Vec<DayStat>,
    pub wifi: Wifi,
    /// DNS servers this PC uses, with names ("9.9.9.9 (Quad9)").
    pub dns: Vec<String>,
    /// Active lines in the Windows hosts file (normally 0).
    pub hosts_entries: u32,
    pub online: Online,
    pub upnp: Upnp,
    pub dhcp: Dhcp,
    /// Speed tests, oldest first (up to a year).
    pub speed: Vec<SpeedPoint>,
    /// When the running speed test started (ms), if one is running now.
    pub speed_started: Option<f64>,
    pub settings: Settings,
    /// The longest scan interval in use in the last 7 days (minutes): scans this far apart are not a gap.
    pub slowest_scan_minutes: u32,
    pub version: String,
    /// A newer version found by the last update check, until it is installed.
    pub update: Option<UpdateInfo>,
    /// Porchlight was just updated: the window opens with the release notes.
    pub notes_due: bool,
    pub autostart: bool,
    pub scanning: bool,
}

/// Your choices in Settings (saved in the database).
#[derive(Serialize, Deserialize, Type, Clone, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// Minutes between scans: 5, 15, 30 or 60.
    pub scan_minutes: u32,
    /// Listen for nearby Wi-Fi networks (fake-copy check, signal).
    pub wifi_listen: bool,
    pub notify_new: bool,
    pub notify_security: bool,
    pub notify_watched: bool,
    /// Every 6 hours: who answers your DNS lookups, and your public address and provider (asks am.i.mullvad.net).
    pub online_checks: bool,
    /// The built-in speed test (download, upload, ping; network/speedtest.rs), on the schedule below.
    pub speed_test: bool,
    /// The hour the speed test starts, 0-23 (local time). If the PC is asleep or offline then, it tries in the next
    /// few hours (checks/internet.rs).
    pub speed_hour: u32,
    /// Days between speed tests: 1, 3 or 7.
    pub speed_days: u32,
    /// Once a day: ask GitHub whether a newer Porchlight is out (checks/updates.rs). Installing always waits for a click.
    pub update_check: bool,
}

/// A newer version of Porchlight, found by the update check.
#[derive(Serialize, Deserialize, Type, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub version: String,
    /// What changed, from the release (may be empty).
    pub notes: ReleaseNotes,
}

/// A version's release notes (release_notes.rs, docs/RELEASING.md).
#[derive(Serialize, Deserialize, Type, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseNotes {
    pub title: String,
    pub intro: Vec<String>,
    pub sections: Vec<NoteSection>,
}

#[derive(Serialize, Deserialize, Type, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct NoteSection {
    /// "new", "improved", "fixed", "performance" or "hood".
    pub kind: String,
    /// What follows the section's name, such as "v1.1.0 vs v1.0.0" (usually empty).
    pub note: String,
    /// One line each, with **bold** and `code`.
    pub items: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            scan_minutes: 15,
            wifi_listen: true,
            notify_new: true,
            notify_security: true,
            notify_watched: true,
            // both reach outside the home network, so they start off (PRIVACY.md, decision 0003)
            online_checks: false,
            speed_test: false,
            // a quiet hour: one test can move gigabytes on a fast line
            speed_hour: 2,
            speed_days: 1,
            // only asks GitHub for a public file, and security fixes should reach people (decision 0007)
            update_check: true,
        }
    }
}

#[derive(Serialize, Deserialize, Type, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct DnsServer {
    pub name: String,
    pub organization: String,
    pub country: String,
}

#[derive(Serialize, Deserialize, Type, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct PublicChange {
    pub t: f64,
    pub ip: String,
    pub provider: String,
}

/// One port a device asked the router to open to the internet (UPnP).
#[derive(Serialize, Deserialize, Type, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct PortMap {
    pub external_port: u16,
    pub protocol: String,
    /// The device's address on the home network.
    pub internal_client: String,
    pub internal_port: u16,
    /// What the device called it ("Xbox", "uTorrent (TCP)").
    pub description: String,
    pub enabled: bool,
    /// 0 = until removed.
    pub lease_seconds: u32,
}

/// Ports devices opened on the router. state: "ok", "off" (the router doesn't offer UPnP, so nothing can open
/// ports this way), "error" (couldn't ask), "unchecked".
#[derive(Serialize, Deserialize, Type, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Upnp {
    pub state: String,
    pub checked: Option<f64>,
    pub error: Option<String>,
    pub maps: Vec<PortMap>,
}

/// Who hands out addresses on the network. state: "ok" (only the router), "rogue" (another device answered),
/// "unavailable" (no answer reached this PC, so it couldn't tell), "error", "unchecked".
#[derive(Serialize, Deserialize, Type, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Dhcp {
    pub state: String,
    pub checked: Option<f64>,
    pub error: Option<String>,
    /// Everyone that answered.
    pub servers: Vec<String>,
    /// The DNS servers the router tells devices to use.
    pub dns: Vec<String>,
    /// Where this PC itself got its address.
    pub pc_server: Option<String>,
    /// Devices you said hand out addresses on purpose ("… is mine"). Filled in for the window.
    pub accepted: Vec<String>,
}

/// What the internet sees: your public address, provider, and which DNS servers really answer your lookups.
#[derive(Serialize, Deserialize, Type, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Online {
    pub checked: Option<f64>,
    pub error: Option<String>,
    pub public_ip: Option<String>,
    pub provider: Option<String>,
    pub location: Option<String>,
    /// Newest first: each time the address or provider changed.
    pub changes: Vec<PublicChange>,
    /// Who really answered this PC's lookups; empty when that wasn't checked.
    pub dns_servers: Vec<DnsServer>,
    /// The DNS service this PC was set to at that check ("Quad9"). None when the check can't tell whose answers to
    /// expect: the router, a provider, a VPN or a service it doesn't know.
    #[serde(default)]
    pub dns_expected: Option<String>,
    /// Who answered instead of `dns_expected`; empty when all is as set, or it can't tell.
    #[serde(default)]
    pub dns_skipped_to: Vec<String>,
    /// The DNS addresses this PC was set to at that check, so a change is checked again soon.
    #[serde(default)]
    pub dns_set: String,
}

#[derive(Serialize, Deserialize, Type, Clone, Debug)]
pub struct SpeedPoint {
    pub t: f64,
    /// Download, Mbps.
    pub mbps: f64,
    /// Upload, Mbps (None for tests from before upload was measured).
    #[serde(default)]
    pub up: Option<f64>,
    /// Delay to the test server and how much it varied, in ms; the server; a link to the result (older Ookla tests only).
    #[serde(default)]
    pub ping: Option<f64>,
    #[serde(default)]
    pub jitter: Option<f64>,
    #[serde(default)]
    pub server: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
}

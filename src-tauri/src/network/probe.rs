//! Small network checks, all on the home network except one ping to the internet:
//! - ping(): one ICMP echo (Windows' IcmpSendEcho, no admin rights needed).
//! - open_ports(): which well-known services a device answers on (a TCP connection attempt per port,
//!   closed straight away), plus a look at the first web page to see whether it asks for a password.
use crate::model::OpenPort;
use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::time::Duration;

/// Round-trip time in ms, or None when there is no answer within `timeout_ms`.
pub fn ping(ip: Ipv4Addr, timeout_ms: u32) -> Option<f64> {
    use windows::Win32::NetworkManagement::IpHelper::{IcmpCloseHandle, IcmpCreateFile, IcmpSendEcho};
    let data = *b"porchlight";
    let mut reply = [0u8; 128];
    // SAFETY: the handle is closed below; the reply buffer is larger than one ICMP_ECHO_REPLY plus the data.
    unsafe {
        let h = IcmpCreateFile().ok()?;
        let n = IcmpSendEcho(
            h,
            u32::from_ne_bytes(ip.octets()),
            data.as_ptr().cast(),
            data.len() as u16,
            None,
            reply.as_mut_ptr().cast(),
            reply.len() as u32,
            timeout_ms,
        );
        let _ = IcmpCloseHandle(h);
        if n == 0 {
            return None;
        }
    }
    // ICMP_ECHO_REPLY starts with Address (u32), Status (u32), RoundTripTime (u32)
    let status = u32::from_ne_bytes(reply[4..8].try_into().ok()?);
    let rtt = u32::from_ne_bytes(reply[8..12].try_into().ok()?);
    (status == 0).then_some(f64::from(rtt.max(1)))
}

/// Router: two tries (Wi-Fi power saving sometimes drops one). Internet: Cloudflare, then Google.
pub fn health(router: Option<Ipv4Addr>) -> (Option<f64>, Option<f64>) {
    let router_ms = router.and_then(|r| ping(r, 1000).or_else(|| ping(r, 1000)));
    let internet_ms = ping(Ipv4Addr::new(1, 1, 1, 1), 1500).or_else(|| ping(Ipv4Addr::new(8, 8, 8, 8), 1500));
    (router_ms, internet_ms)
}

/// (port, service, risky, what it means)
const PORTS: &[(u16, &str, bool, &str)] = &[
    (21, "FTP file sharing", true, "Old file sharing that sends passwords unencrypted; often left with a default login."),
    (22, "SSH remote login", false, "Remote control for computers and some routers. Fine if it has a strong password."),
    (23, "Telnet remote login", true, "Old, unencrypted remote control. The usual way malware breaks into cheap gadgets."),
    (53, "Name lookups (DNS)", false, "Answers website-name lookups. Normal for a router."),
    (80, "Web page", false, ""),
    (443, "Secure web page", false, ""),
    (445, "Windows file sharing", false, "Shares files on your network."),
    (554, "Video stream (RTSP)", false, "A camera or media device streams video here. Make sure it has a password."),
    (1883, "Smart-home messaging (MQTT)", false, "Smart-home gadgets use this to talk to each other."),
    (2323, "Telnet remote login", true, "Old, unencrypted remote control. The usual way malware breaks into cheap gadgets."),
    (3389, "Remote Desktop", false, "Lets someone control this computer remotely. Needs a strong password."),
    (5555, "Android debugging (ADB)", true, "Lets anyone on your Wi-Fi install apps on and control the device. Usually a TV box or Android device left in developer mode."),
    (7547, "Internet provider management", false, "Your internet provider uses this to manage the router."),
    (8080, "Web page", false, ""),
    (49152, "Automatic port opening (UPnP)", false, "Lets apps on your network open doors in the router. Common, but turn UPnP off in the router if nothing needs it (consoles and video calls sometimes do)."),
    (8443, "Secure web page", false, ""),
];

/// Checks one device. Takes about a second.
pub fn open_ports(ip: Ipv4Addr) -> Vec<OpenPort> {
    let open: Vec<&(u16, &str, bool, &str)> = std::thread::scope(|s| {
        let hs: Vec<_> = PORTS
            .iter()
            .map(|p| {
                s.spawn(move || {
                    TcpStream::connect_timeout(&SocketAddr::from((ip, p.0)), Duration::from_millis(700))
                        .is_ok()
                        .then_some(p)
                })
            })
            .collect();
        hs.into_iter().filter_map(|h| h.join().ok().flatten()).collect()
    });
    open.into_iter()
        .map(|&(port, service, risky, note)| OpenPort {
            port,
            service: service.into(),
            risky,
            note: if port == 80 || port == 8080 {
                web_note(ip, port)
            } else if port == 443 || port == 8443 {
                "A settings page, usually behind a login.".into()
            } else {
                note.into()
            },
        })
        .collect()
}

/// Looks at the first web page: does it ask for a password?
fn web_note(ip: Ipv4Addr, port: u16) -> String {
    let get = || -> Option<String> {
        let mut s = TcpStream::connect_timeout(&SocketAddr::from((ip, port)), Duration::from_millis(1000)).ok()?;
        s.set_read_timeout(Some(Duration::from_millis(1500))).ok()?;
        write!(s, "GET / HTTP/1.0\r\nHost: {ip}\r\nUser-Agent: porchlight\r\n\r\n").ok()?;
        let mut buf = vec![0u8; 16384];
        let mut n = 0;
        while n < buf.len() {
            match s.read(&mut buf[n..]) {
                Ok(0) | Err(_) => break,
                Ok(k) => n += k,
            }
        }
        Some(String::from_utf8_lossy(&buf[..n]).to_lowercase())
    };
    let Some(page) = get() else {
        return "A web page (it didn't answer when asked for it).".into();
    };
    let status = page.split_whitespace().nth(1).unwrap_or("");
    if status == "401" || page.contains("www-authenticate") {
        "A settings page that asks for a password.".into()
    } else if status.starts_with('3') {
        "A web page that sends you elsewhere, usually to a login page.".into()
    } else if page.contains("password") || page.contains("type=\"password") || page.contains("login") {
        "A settings page with a login.".into()
    } else {
        "A web page; its first page didn't ask for a password. Open it to see what it shows.".into()
    }
}

// ---------- Wi-Fi radio: nearby networks (listen only; this PC stays on its cable) ----------

/// One access point Windows can hear.
pub struct Bss {
    pub ssid: String,
    pub bssid: String,
    pub auth: String,
    pub signal: u32,
    pub band: String,
    pub channel: u32,
}

fn hidden(cmd: &mut std::process::Command) -> &mut std::process::Command {
    use std::os::windows::process::CommandExt;
    cmd.creation_flags(0x0800_0000) // CREATE_NO_WINDOW
}

/// Nearby networks from Windows' own list (`netsh wlan show networks mode=bssid`). Err when the Wi-Fi radio
/// is off or there is no Wi-Fi adapter.
pub fn wifi_scan() -> Result<Vec<Bss>, String> {
    let out = hidden(std::process::Command::new("netsh").args(["wlan", "show", "networks", "mode=bssid"]))
        .output()
        .map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&out.stdout);
    if !out.status.success() || text.contains("powered down") || text.contains("no wireless interface") {
        return Err("off".into());
    }
    Ok(parse_networks(&text))
}

/// The name Windows gives the network this PC reaches the internet through (its network profile, as in Settings →
/// Network): the Wi-Fi's name on Wi-Fi, and on a cable usually the router's network name. None when offline.
pub fn connected_network() -> Option<String> {
    use wmi::Variant;
    // IPv4Connectivity 4 = Internet: skips VPN and other adapters that only reach a private network
    let con = wmi::WMIConnection::with_namespace_path("ROOT\\StandardCimv2").ok()?;
    let rows: Vec<std::collections::HashMap<String, Variant>> = con
        .raw_query("SELECT Name FROM MSFT_NetConnectionProfile WHERE IPv4Connectivity = 4")
        .ok()?;
    rows.iter()
        .find_map(|r| match r.get("Name") {
            Some(Variant::String(n)) => Some(n.trim().to_string()),
            _ => None,
        })
        .filter(|n| !n.is_empty())
}

/// Reads `netsh wlan show networks mode=bssid` output (English Windows).
pub fn parse_networks(text: &str) -> Vec<Bss> {
    let val = |l: &str| l.split_once(':').map(|(_, v)| v.trim().to_string()).unwrap_or_default();
    let mut list: Vec<Bss> = Vec::new();
    let (mut ssid, mut auth) = (String::new(), String::new());
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with("SSID ") {
            ssid = val(t);
        } else if t.starts_with("Authentication") {
            auth = val(t);
        } else if t.starts_with("BSSID ") {
            // "BSSID 1 : aa:bb:..." -> value after the first " : "
            let b = t
                .split_once(" : ")
                .map(|(_, v)| v.trim().to_uppercase())
                .unwrap_or_default();
            list.push(Bss {
                ssid: ssid.clone(),
                bssid: b,
                auth: auth.clone(),
                signal: 0,
                band: String::new(),
                channel: 0,
            });
        } else if let Some(last) = list.last_mut() {
            if t.starts_with("Signal") {
                last.signal = val(t).trim_end_matches('%').parse().unwrap_or(0);
            } else if t.starts_with("Band") {
                last.band = val(t);
            } else if t.starts_with("Channel") && !t.starts_with("Channel Utilization") {
                last.channel = val(t).parse().unwrap_or(0);
            }
        }
    }
    list
}

// ---------- DNS: which servers this PC asks, and the hosts file ----------

/// DNS servers of every connection that has a router, for example "Ethernet: 194.242.2.4".
pub fn dns_servers(con: &wmi::WMIConnection) -> Vec<String> {
    use wmi::Variant;
    let rows: Vec<std::collections::HashMap<String, Variant>> = con
        .raw_query("SELECT Description, DNSServerSearchOrder, DefaultIPGateway FROM Win32_NetworkAdapterConfiguration WHERE IPEnabled = TRUE")
        .unwrap_or_default();
    let list = |v: Option<&Variant>| -> Vec<String> {
        match v {
            Some(Variant::Array(a)) => a
                .iter()
                .filter_map(|x| {
                    if let Variant::String(s) = x {
                        Some(s.clone())
                    } else {
                        None
                    }
                })
                .collect(),
            _ => vec![],
        }
    };
    let mut out: Vec<String> = rows
        .iter()
        .filter(|r| !list(r.get("DefaultIPGateway")).is_empty())
        .flat_map(|r| list(r.get("DNSServerSearchOrder")))
        .collect();
    out.sort();
    out.dedup();
    out
}

/// Text in any of the encodings Notepad saves: UTF-16 (with its marker), UTF-8, or older one-byte encodings
/// (an odd byte becomes a placeholder instead of making the whole file unreadable).
pub fn decode_text(b: &[u8]) -> String {
    let utf16 = |le: bool| {
        let units: Vec<u16> = b[2..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| {
                if le {
                    u16::from_le_bytes([c[0], c[1]])
                } else {
                    u16::from_be_bytes([c[0], c[1]])
                }
            })
            .collect();
        String::from_utf16_lossy(&units)
    };
    match b {
        [0xFF, 0xFE, ..] => utf16(true),
        [0xFE, 0xFF, ..] => utf16(false),
        [0xEF, 0xBB, 0xBF, rest @ ..] => String::from_utf8_lossy(rest).into_owned(),
        _ => String::from_utf8_lossy(b).into_owned(),
    }
}

/// The hosts file's active lines (comments and blank lines dropped). Malware edits it to send websites elsewhere.
/// None only when another program has it open right now. A missing or unreadable file counts as empty, so a
/// file locked against this app shows up as a change instead of going quiet.
pub fn hosts_entries() -> Option<Vec<String>> {
    let path = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into()) + r"\System32\drivers\etc\hosts";
    let text = match std::fs::read(path) {
        Ok(b) => decode_text(&b),
        // 32 / 33: in use by another program (sharing or lock violation): try again next scan
        Err(e) if matches!(e.raw_os_error(), Some(32 | 33)) => return None,
        Err(_) => String::new(),
    };
    Some(
        text.lines()
            .map(|l| {
                l.split('#')
                    .next()
                    .unwrap_or("")
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .filter(|l| !l.is_empty())
            .collect(),
    )
}

/// Who runs a well-known public DNS server, by its address.
pub fn dns_provider(ip: &str) -> Option<&'static str> {
    const KNOWN: [(&str, &[&str]); 6] = [
        ("Quad9", &["9.9.9.", "149.112.112.", "2620:fe::"]),
        ("Cloudflare", &["1.1.1.", "1.0.0.", "2606:4700:4700:"]),
        ("Google", &["8.8.", "2001:4860:4860:"]),
        ("OpenDNS", &["208.67.222.", "208.67.220.", "2620:119:"]),
        ("Mullvad", &["194.242.2.", "2a07:e340:"]),
        ("Tailscale", &["100.100.100.100"]),
    ];
    KNOWN
        .iter()
        .find(|(_, starts)| starts.iter().any(|s| ip.starts_with(s)))
        .map(|(name, _)| *name)
}

/// A friendly name for a DNS server address.
pub fn dns_name(ip: &str, router: &str) -> String {
    let who = if ip == router {
        Some("your router")
    } else {
        dns_provider(ip)
    };
    match who {
        Some(who) => format!("{ip} ({who})"),
        None => ip.to_string(),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn reads_hosts_files_in_any_encoding() {
        use super::decode_text;
        assert_eq!(decode_text(b"1.2.3.4 a.com"), "1.2.3.4 a.com");
        assert_eq!(
            decode_text(b"\xEF\xBB\xBF1.2.3.4 a.com"),
            "1.2.3.4 a.com",
            "UTF-8 with its marker"
        );
        // an older one-byte encoding (caf\xE9 in a comment) must not make the whole file unreadable
        assert!(decode_text(b"# caf\xE9\n6.6.6.6 bank.com").ends_with("6.6.6.6 bank.com"));
        let utf16: Vec<u8> = [0xFF, 0xFE]
            .into_iter()
            .chain("6.6.6.6 bank.com".encode_utf16().flat_map(|u| u.to_le_bytes()))
            .collect();
        assert_eq!(decode_text(&utf16), "6.6.6.6 bank.com", "Notepad's \"Unicode\"");
    }

    /// Asks Windows for the network's name on this PC: `cargo test connected_network -- --ignored --nocapture`.
    #[test]
    #[ignore = "reads this PC's network"]
    fn connected_network() {
        let name = super::connected_network();
        println!("found a name: {}", name.is_some());
        assert!(name.is_some());
    }

    #[test]
    fn parses_netsh() {
        let text = "
Interface name : Wi-Fi 3
There are 2 networks currently visible.

SSID 1 : HomeNet
    Network type            : Infrastructure
    Authentication          : WPA2-Personal
    Encryption              : CCMP
    BSSID 1                 : c4:6e:1f:00:a1:b6
         Signal             : 90%
         Radio type         : 802.11ax
         Band               : 5 GHz
         Channel            : 36
    BSSID 2                 : c4:6e:1f:00:a1:b5
         Signal             : 70%
         Band               : 2.4 GHz
         Channel            : 6
         Channel Utilization: 20 (7 %)

SSID 2 : 
    Authentication          : Open
    BSSID 1                 : aa:bb:cc:dd:ee:ff
         Signal             : 15%
         Channel            : 11
";
        let l = super::parse_networks(text);
        assert_eq!(l.len(), 3);
        assert_eq!(
            (
                l[0].ssid.as_str(),
                l[0].bssid.as_str(),
                l[0].signal,
                l[0].channel,
                l[0].band.as_str()
            ),
            ("HomeNet", "C4:6E:1F:00:A1:B6", 90, 36, "5 GHz")
        );
        assert_eq!((l[1].signal, l[1].channel), (70, 6));
        assert_eq!((l[2].ssid.as_str(), l[2].auth.as_str()), ("", "Open"));
    }
}

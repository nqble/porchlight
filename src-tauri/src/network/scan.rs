//! Finds the devices on the home network. No Nmap and no admin rights needed:
//! 1. Asks Windows which network this PC is on (WMI).
//! 2. Sends an ARP request to every address in the /24 at once (SendARP); devices that answer are present.
//!    ARP works even for phones that ignore pings.
//! 3. Asks the router for each device's name (a reverse DNS lookup sent only to the router).
//! 4. Looks up the maker from the first half of the hardware address (bundled list).
use std::collections::HashMap;
use std::net::{Ipv4Addr, UdpSocket};
use std::path::Path;
use std::sync::{mpsc, OnceLock};
use std::time::Duration;
use wmi::{Variant, WMIConnection};

pub struct NetInfo {
    pub my_ip: Ipv4Addr,
    pub router: Ipv4Addr,
    pub network: String,
    /// Where this PC got its address (None when the address is set by hand).
    pub dhcp_server: Option<Ipv4Addr>,
}

pub struct Found {
    pub mac: String,
    pub ip: String,
    pub name: Option<String>,
    pub vendor: Option<String>,
}

fn strings(v: Option<&Variant>) -> Vec<String> {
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
        Some(Variant::String(s)) => vec![s.clone()],
        _ => vec![],
    }
}

/// The adapter that has a default gateway (the one used for the internet).
pub fn net_info(con: &WMIConnection) -> Result<NetInfo, String> {
    let rows: Vec<HashMap<String, Variant>> = con
        .raw_query("SELECT IPAddress, DefaultIPGateway, DHCPEnabled, DHCPServer FROM Win32_NetworkAdapterConfiguration WHERE IPEnabled = TRUE")
        .map_err(|e| format!("network adapters: {e}"))?;
    for r in rows {
        let gw = strings(r.get("DefaultIPGateway"))
            .into_iter()
            .find_map(|s| s.parse::<Ipv4Addr>().ok());
        let ip = strings(r.get("IPAddress"))
            .into_iter()
            .find_map(|s| s.parse::<Ipv4Addr>().ok());
        if let (Some(router), Some(my_ip)) = (gw, ip) {
            let o = my_ip.octets();
            let dhcp_on = matches!(r.get("DHCPEnabled"), Some(Variant::Bool(true)));
            let dhcp_server = if dhcp_on {
                strings(r.get("DHCPServer"))
                    .into_iter()
                    .find_map(|s| s.parse::<Ipv4Addr>().ok())
            } else {
                None
            };
            return Ok(NetInfo {
                my_ip,
                router,
                network: format!("{}.{}.{}.0/24", o[0], o[1], o[2]),
                dhcp_server,
            });
        }
    }
    Err("No network connection with a router was found.".into())
}

fn arp(dest: Ipv4Addr) -> Option<String> {
    let mut mac = [0u8; 8];
    let mut len: u32 = 6;
    // SAFETY: mac has room for 8 bytes and len tells Windows the buffer holds 6.
    let rc = unsafe {
        windows::Win32::NetworkManagement::IpHelper::SendARP(
            u32::from_ne_bytes(dest.octets()),
            0,
            mac.as_mut_ptr().cast(),
            &mut len,
        )
    };
    (rc == 0 && len == 6 && mac[..6] != [0; 6]).then(|| {
        mac[..6]
            .iter()
            .map(|b| format!("{b:02X}"))
            .collect::<Vec<_>>()
            .join(":")
    })
}

fn vendors(path: &Path) -> &'static HashMap<String, String> {
    static V: OnceLock<HashMap<String, String>> = OnceLock::new();
    V.get_or_init(|| {
        std::fs::read_to_string(path)
            .unwrap_or_default()
            .lines()
            .filter(|l| !l.starts_with('#') && l.len() > 7)
            .filter_map(|l| l.split_once(' ').map(|(k, v)| (k.to_uppercase(), v.trim().to_string())))
            .collect()
    })
}

/// Scans the /24 around this PC. Takes about as long as the slowest ARP timeout (~3 s).
pub fn sweep(info: &NetInfo, vendor_file: &Path) -> Vec<Found> {
    let o = info.my_ip.octets();
    let (tx, rx) = mpsc::channel();
    let mut handles = Vec::new();
    for host in 1..=254u8 {
        let ip = Ipv4Addr::new(o[0], o[1], o[2], host);
        if ip == info.my_ip {
            continue;
        }
        let tx = tx.clone();
        if let Ok(h) = std::thread::Builder::new().stack_size(64 * 1024).spawn(move || {
            if let Some(mac) = arp(ip) {
                let _ = tx.send((ip, mac));
            }
        }) {
            handles.push(h);
        }
    }
    drop(tx);
    for h in handles {
        let _ = h.join();
    }
    let hits: Vec<(Ipv4Addr, String)> = rx.into_iter().collect();

    // names from the router, in parallel
    let router = info.router;
    let names: HashMap<Ipv4Addr, String> = std::thread::scope(|s| {
        let hs: Vec<_> = hits
            .iter()
            .map(|(ip, _)| {
                let ip = *ip;
                s.spawn(move || (ip, ptr_name(router, ip)))
            })
            .collect();
        hs.into_iter()
            .filter_map(|h| h.join().ok())
            .filter_map(|(ip, n)| n.map(|n| (ip, n)))
            .collect()
    });

    let table = vendors(vendor_file);
    let mut found: Vec<Found> = hits
        .into_iter()
        .map(|(ip, mac)| {
            let prefix: String = mac.chars().filter(|c| *c != ':').take(6).collect();
            Found {
                name: names.get(&ip).cloned(),
                vendor: table.get(&prefix).cloned(),
                ip: ip.to_string(),
                mac,
            }
        })
        .collect();
    found.push(Found {
        mac: "THIS-PC".into(),
        ip: info.my_ip.to_string(),
        name: std::env::var("COMPUTERNAME").ok(),
        vendor: Some("This PC".into()),
    });
    found
}

/// Reverse DNS lookup sent to the router only. Returns the short name ("iPad", not "iPad.home.lan").
fn ptr_name(router: Ipv4Addr, ip: Ipv4Addr) -> Option<String> {
    let sock = UdpSocket::bind("0.0.0.0:0").ok()?;
    sock.set_read_timeout(Some(Duration::from_millis(1200))).ok()?;
    let o = ip.octets();
    let id = u16::from(o[3]) << 8 | 0x5A;
    let mut q = vec![(id >> 8) as u8, id as u8, 0x01, 0x00, 0, 1, 0, 0, 0, 0, 0, 0];
    for label in format!("{}.{}.{}.{}.in-addr.arpa", o[3], o[2], o[1], o[0]).split('.') {
        q.push(label.len() as u8);
        q.extend_from_slice(label.as_bytes());
    }
    q.extend_from_slice(&[0, 0, 12, 0, 1]);
    sock.send_to(&q, (router, 53)).ok()?;
    let mut buf = [0u8; 512];
    let n = sock.recv(&mut buf).ok()?;
    let b = &buf[..n];
    if n < 12 || b[..2] != q[..2] {
        return None;
    }
    let answers = u16::from_be_bytes([b[6], b[7]]);
    let mut p = skip_name(b, 12)? + 4;
    for _ in 0..answers {
        p = skip_name(b, p)?;
        if p + 10 > n {
            return None;
        }
        let typ = u16::from_be_bytes([b[p], b[p + 1]]);
        let len = u16::from_be_bytes([b[p + 8], b[p + 9]]) as usize;
        p += 10;
        if typ == 12 {
            let name = read_name(b, p)?;
            let short = name.split('.').next().unwrap_or("").to_string();
            return (!short.is_empty()).then_some(short);
        }
        p += len;
    }
    None
}

fn skip_name(b: &[u8], mut p: usize) -> Option<usize> {
    loop {
        let l = *b.get(p)? as usize;
        if l == 0 {
            return Some(p + 1);
        }
        if l & 0xC0 == 0xC0 {
            return Some(p + 2);
        }
        p += 1 + l;
    }
}

fn read_name(b: &[u8], mut p: usize) -> Option<String> {
    let mut parts = Vec::new();
    for _ in 0..64 {
        let l = *b.get(p)? as usize;
        if l == 0 {
            return Some(parts.join("."));
        }
        if l & 0xC0 == 0xC0 {
            p = ((l & 0x3F) << 8) | *b.get(p + 1)? as usize;
            continue;
        }
        parts.push(String::from_utf8_lossy(b.get(p + 1..p + 1 + l)?).into_owned());
        p += 1 + l;
    }
    None
}

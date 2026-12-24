//! Router port-forward watch. Devices on the home network can ask the router to open a port to the internet
//! (UPnP; game consoles, some apps and some cheap gadgets do this, and so does malware). This asks the router
//! which ports are open that way. Everything stays on the home network.
//! - discover(): one SSDP search (multicast on this PC's network) for the router's UPnP service.
//! - describe(): reads the router's service list to find where to ask.
//! - mappings(): asks for each open port in turn (GetGenericPortMappingEntry) until the router says "no more".
use crate::model::PortMap;
use std::net::{IpAddr, Ipv4Addr, SocketAddrV4, UdpSocket};
use std::time::{Duration, Instant};

const SEARCH: [&str; 3] = [
    "urn:schemas-upnp-org:device:InternetGatewayDevice:1",
    "urn:schemas-upnp-org:device:InternetGatewayDevice:2",
    "urn:schemas-upnp-org:service:WANIPConnection:1",
];

/// Router answers are small; anything bigger isn't a real router answer (and would slow the reading down).
const MAX_BODY: u64 = 256 * 1024;
/// The whole port listing must finish within this, so a slow or fake answer can't hold up the scans.
pub const LIST_TIME: Duration = Duration::from_secs(20);

fn agent() -> ureq::Agent {
    // the router answers "no more entries" with an error status: read it instead of failing
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(4)))
        .http_status_as_error(false)
        .max_redirects(0)
        .user_agent("porchlight")
        .build()
        .into()
}

/// True when a web address points at the router itself (any port). Any device on the network can fake an
/// answer that seems to come from the router, so every address it gives is checked before it's used.
pub fn host_is(url: &str, router: Ipv4Addr) -> bool {
    let Some(rest) = url.strip_prefix("http://") else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    !host.contains('@') && host.split(':').next() == Some(router.to_string().as_str())
}

/// The router's description address (LOCATION), or None when the router doesn't answer (UPnP off).
pub fn discover(my_ip: Ipv4Addr, router: Ipv4Addr, wait: Duration) -> Result<Option<String>, String> {
    use socket2::{Domain, Protocol, Socket, Type};
    let s = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP)).map_err(|e| format!("UPnP search: {e}"))?;
    s.bind(&SocketAddrV4::new(my_ip, 0).into())
        .map_err(|e| format!("UPnP search: {e}"))?;
    // send the search on the home network: without this Windows may pick a VPN adapter for it
    let _ = s.set_multicast_if_v4(&my_ip);
    let _ = s.set_multicast_ttl_v4(2);
    let sock: UdpSocket = s.into();
    sock.set_read_timeout(Some(Duration::from_millis(250)))
        .map_err(|e| e.to_string())?;
    for st in SEARCH {
        let msg = format!(
            "M-SEARCH * HTTP/1.1\r\nHOST: 239.255.255.250:1900\r\nMAN: \"ssdp:discover\"\r\nMX: 2\r\nST: {st}\r\n\r\n"
        );
        sock.send_to(msg.as_bytes(), "239.255.255.250:1900")
            .map_err(|e| format!("UPnP search: {e}"))?;
    }
    let end = Instant::now() + wait;
    let mut buf = [0u8; 2048];
    while Instant::now() < end {
        if let Ok((n, from)) = sock.recv_from(&mut buf) {
            if from.ip() == IpAddr::V4(router) {
                if let Some(l) = ssdp_location(&String::from_utf8_lossy(&buf[..n])).filter(|l| host_is(l, router)) {
                    return Ok(Some(l));
                }
            }
        }
    }
    Ok(None)
}

/// Where to ask for open ports: every (control address, service type) on the router, the usual one first.
pub fn describe(location: &str, router: Ipv4Addr) -> Result<Vec<(String, String)>, String> {
    let mut r = agent()
        .get(location)
        .call()
        .map_err(|e| format!("router's UPnP description: {e}"))?;
    let xml = r
        .body_mut()
        .with_config()
        .limit(MAX_BODY)
        .read_to_string()
        .map_err(|e| e.to_string())?;
    let found: Vec<(String, String)> = control_urls(&xml, location)
        .into_iter()
        .filter(|(u, _)| host_is(u, router))
        .collect();
    if found.is_empty() {
        Err("the router's UPnP description has no port-forward service".into())
    } else {
        Ok(found)
    }
}

/// The open ports from every service the router has (DSL routers can have two, and only one is in use).
/// Errors only when no service answered.
pub fn all_mappings(services: &[(String, String)], deadline: Instant) -> Result<Vec<PortMap>, String> {
    let (mut out, mut ok, mut err) = (Vec::<PortMap>::new(), false, None);
    for (url, svc) in services {
        match mappings(url, svc, deadline) {
            Ok(m) => {
                ok = true;
                for x in m {
                    if !out.contains(&x) {
                        out.push(x);
                    }
                }
            }
            Err(e) => err = Some(e),
        }
    }
    if ok {
        Ok(out)
    } else {
        Err(err.unwrap_or_else(|| "the router has no port-forward service".into()))
    }
}

/// Every open port, in the router's order.
pub fn mappings(url: &str, service: &str, deadline: Instant) -> Result<Vec<PortMap>, String> {
    let mut out = vec![];
    for i in 0..256 {
        if Instant::now() > deadline {
            return Err("the router took too long to list its open ports".into());
        }
        let body = format!(
            "<?xml version=\"1.0\"?><s:Envelope xmlns:s=\"http://schemas.xmlsoap.org/soap/envelope/\" \
             s:encodingStyle=\"http://schemas.xmlsoap.org/soap/encoding/\"><s:Body><u:GetGenericPortMappingEntry xmlns:u=\"{service}\">\
             <NewPortMappingIndex>{i}</NewPortMappingIndex></u:GetGenericPortMappingEntry></s:Body></s:Envelope>"
        );
        let mut r = agent()
            .post(url)
            .header("Content-Type", "text/xml; charset=\"utf-8\"")
            .header("SOAPAction", format!("\"{service}#GetGenericPortMappingEntry\""))
            .send(body)
            .map_err(|e| format!("asking the router for open ports: {e}"))?;
        let status = r.status().as_u16();
        let text = r
            .body_mut()
            .with_config()
            .limit(MAX_BODY)
            .read_to_string()
            .unwrap_or_default();
        if status == 200 {
            match parse_mapping(&text) {
                Some(m) => out.push(m),
                None => return Err("the router's answer couldn't be read".into()),
            }
            continue;
        }
        // the end of the list: 713 SpecifiedArrayIndexInvalid / 714 NoSuchEntryInArray, or what some routers
        // send instead (402 invalid argument, 501 action failed, or a plain error with no code)
        let code = tag(&text, "errorCode").unwrap_or("").trim().to_string();
        if is_end_of_list(status, &code) {
            break;
        }
        return Err(format!(
            "the router refused to list open ports (HTTP {status}{})",
            if code.is_empty() {
                String::new()
            } else {
                format!(", UPnP error {code}")
            }
        ));
    }
    Ok(out)
}

pub fn is_end_of_list(status: u16, code: &str) -> bool {
    matches!(code, "713" | "714" | "402" | "501") || (code.is_empty() && status == 500)
}

/// A stable name for one opening: what is open to the internet and where it leads. It doesn't depend on which
/// device the app thinks has that address, so an unchanged opening never alerts again.
pub fn key(m: &PortMap) -> String {
    format!(
        "{}|{}|{}|{}",
        m.protocol, m.external_port, m.internal_client, m.internal_port
    )
}

// ---------- parsing (no network; tested below) ----------

pub fn ssdp_location(reply: &str) -> Option<String> {
    reply.lines().find_map(|l| {
        let (k, v) = l.split_once(':')?;
        k.trim().eq_ignore_ascii_case("location").then(|| v.trim().to_string())
    })
}

/// Text between <name> and </name> (also <x:name>), first match.
fn tag<'a>(xml: &'a str, name: &str) -> Option<&'a str> {
    let mut from = 0;
    while let Some(p) = xml[from..].find(name) {
        let at = from + p;
        let open_end = xml[at..].find('>')? + at;
        let before = xml[..at].rfind('<')?;
        // an opening tag: "<name>" or "<prefix:name ...>" with nothing else between '<' and the name
        let head = &xml[before + 1..at];
        let rest = &xml[at + name.len()..open_end];
        if !head.starts_with('/')
            && (head.is_empty() || head.ends_with(':'))
            && (rest.is_empty() || rest.starts_with(' '))
        {
            if rest.ends_with('/') {
                return Some(""); // <name /> : empty
            }
            let close = xml[open_end..].find("</")? + open_end;
            return Some(xml[open_end + 1..close].trim());
        }
        from = at + name.len();
    }
    None
}

/// The five standard XML escapes (a description like "A&amp;B" means "A&B").
fn unescape(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

pub fn control_urls(xml: &str, location: &str) -> Vec<(String, String)> {
    let base = tag(xml, "URLBase")
        .filter(|b| !b.is_empty())
        .map(|b| unescape(b).trim_end_matches('/').to_string())
        .unwrap_or_else(|| {
            let start = location.find("://").map_or(0, |i| i + 3);
            let end = location[start..].find('/').map_or(location.len(), |i| start + i);
            location[..end].to_string()
        });
    let mut out: Vec<(String, String)> = vec![];
    for block in xml.split("<service>").skip(1) {
        let (Some(st), Some(cu)) = (tag(block, "serviceType"), tag(block, "controlURL")) else {
            continue;
        };
        let found = st.contains(":WANIPConnection:") || st.contains(":WANPPPConnection:");
        if !found {
            continue;
        }
        let cu = unescape(cu);
        let url = if cu.starts_with("http") {
            cu
        } else if cu.starts_with('/') {
            format!("{base}{cu}")
        } else {
            format!("{base}/{cu}")
        };
        if !out.iter().any(|(u, s)| *u == url && s == st) {
            out.push((url, st.to_string()));
        }
    }
    // WANIPConnection (the usual one) first
    out.sort_by_key(|(_, st)| !st.contains(":WANIPConnection:"));
    out
}

pub fn parse_mapping(xml: &str) -> Option<PortMap> {
    Some(PortMap {
        external_port: tag(xml, "NewExternalPort")?.parse().ok()?,
        protocol: tag(xml, "NewProtocol")?.to_uppercase(),
        internal_port: tag(xml, "NewInternalPort")?.parse().ok()?,
        internal_client: tag(xml, "NewInternalClient")?.to_string(),
        description: unescape(tag(xml, "NewPortMappingDescription").unwrap_or("")),
        enabled: tag(xml, "NewEnabled").is_none_or(|v| v == "1" || v.eq_ignore_ascii_case("true")),
        lease_seconds: tag(xml, "NewLeaseDuration").and_then(|v| v.parse().ok()).unwrap_or(0),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_location() {
        let r = "HTTP/1.1 200 OK\r\nCACHE-CONTROL: max-age=1800\r\nLocation: http://192.168.1.1:49152/wps_device.xml\r\nST: x\r\n\r\n";
        assert_eq!(
            ssdp_location(r).as_deref(),
            Some("http://192.168.1.1:49152/wps_device.xml")
        );
        assert_eq!(ssdp_location("HTTP/1.1 200 OK\r\n\r\n"), None);
    }

    #[test]
    fn finds_the_port_forward_service() {
        let xml = r#"<root><device><serviceList>
            <service><serviceType>urn:schemas-upnp-org:service:Layer3Forwarding:1</serviceType><controlURL>/l3f</controlURL></service>
            </serviceList><deviceList><device><serviceList>
            <service><serviceType>urn:schemas-upnp-org:service:WANPPPConnection:1</serviceType><controlURL>/ppp</controlURL></service>
            <service><serviceType>urn:schemas-upnp-org:service:WANIPConnection:1</serviceType><controlURL>/upnp/control/WANIPConn1</controlURL></service>
            </serviceList></device></deviceList></device></root>"#;
        let found = control_urls(xml, "http://192.168.1.1:49152/desc.xml");
        assert_eq!(
            found,
            vec![
                (
                    "http://192.168.1.1:49152/upnp/control/WANIPConn1".into(),
                    "urn:schemas-upnp-org:service:WANIPConnection:1".into()
                ),
                (
                    "http://192.168.1.1:49152/ppp".into(),
                    "urn:schemas-upnp-org:service:WANPPPConnection:1".into()
                ),
            ],
            "both services, the usual one first"
        );
        let with_base = format!("<root><URLBase>http://10.0.0.1:5000/</URLBase>{}</root>", &xml[6..]);
        assert_eq!(
            control_urls(&with_base, "http://ignored/x")[0].0,
            "http://10.0.0.1:5000/upnp/control/WANIPConn1"
        );
        for empty in ["<URLBase></URLBase>", "<URLBase/>"] {
            let xml = format!("<root>{empty}{}</root>", &xml[6..]);
            assert_eq!(
                control_urls(&xml, "http://192.168.1.1:49152/desc.xml")[0].0,
                "http://192.168.1.1:49152/upnp/control/WANIPConn1",
                "an empty base means the description's own address"
            );
        }
        assert!(control_urls("<root/>", "http://a/b").is_empty());
    }

    #[test]
    fn only_trusts_addresses_on_the_router() {
        let router = Ipv4Addr::new(192, 168, 1, 1);
        assert!(host_is("http://192.168.1.1:49152/desc.xml", router));
        assert!(host_is("http://192.168.1.1/x", router));
        assert!(!host_is("http://192.168.1.25:49152/desc.xml", router), "another device");
        assert!(!host_is("http://192.168.1.10/x", router));
        assert!(!host_is("http://evil.example/x", router), "the internet");
        assert!(
            !host_is("http://192.168.1.1@evil.example/x", router),
            "a disguised address"
        );
    }

    #[test]
    fn opening_key_includes_what_is_exposed() {
        let m = PortMap {
            external_port: 3074,
            protocol: "UDP".into(),
            internal_client: "192.168.1.50".into(),
            internal_port: 3074,
            ..Default::default()
        };
        let other = PortMap {
            external_port: 3389,
            ..m.clone()
        };
        assert_ne!(
            key(&m),
            key(&other),
            "a new outside port on the same inside port is a new opening"
        );
        assert_eq!(key(&m), "UDP|3074|192.168.1.50|3074");
    }

    #[test]
    fn reads_one_open_port() {
        let xml = r#"<?xml version="1.0"?><s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/"><s:Body>
            <u:GetGenericPortMappingEntryResponse xmlns:u="urn:schemas-upnp-org:service:WANIPConnection:1">
            <NewRemoteHost></NewRemoteHost><NewExternalPort>3074</NewExternalPort><NewProtocol>udp</NewProtocol>
            <NewInternalPort>3074</NewInternalPort><NewInternalClient>192.168.1.50</NewInternalClient><NewEnabled>1</NewEnabled>
            <NewPortMappingDescription>Xbox (3074)</NewPortMappingDescription><NewLeaseDuration>0</NewLeaseDuration>
            </u:GetGenericPortMappingEntryResponse></s:Body></s:Envelope>"#;
        let m = parse_mapping(xml).unwrap();
        assert_eq!(
            (
                m.external_port,
                m.protocol.as_str(),
                m.internal_port,
                m.internal_client.as_str()
            ),
            (3074, "UDP", 3074, "192.168.1.50")
        );
        assert_eq!(
            (m.description.as_str(), m.enabled, m.lease_seconds),
            ("Xbox (3074)", true, 0)
        );
        // prefixed argument names, which some routers use
        assert_eq!(
            tag("<a><m:NewProtocol>TCP</m:NewProtocol></a>", "NewProtocol"),
            Some("TCP")
        );
        // "NewProtocol" must not match inside "NewProtocolX"
        assert_eq!(tag("<NewProtocolX>1</NewProtocolX>", "NewProtocol"), None);
        assert!(parse_mapping("<x/>").is_none());
        // an empty element written as <name /> is empty, not the next element's text
        let empty_desc = xml.replace(
            "<NewPortMappingDescription>Xbox (3074)</NewPortMappingDescription>",
            "<NewPortMappingDescription />",
        );
        assert_eq!(parse_mapping(&empty_desc).unwrap().description, "");
        assert_eq!(
            parse_mapping(&xml.replace("Xbox (3074)", "A&amp;B"))
                .unwrap()
                .description,
            "A&B"
        );
    }

    #[test]
    fn reads_the_end_of_list_code() {
        let fault = "<s:Fault><detail><UPnPError><errorCode>713</errorCode><errorDescription>SpecifiedArrayIndexInvalid</errorDescription></UPnPError></detail></s:Fault>";
        assert_eq!(tag(fault, "errorCode"), Some("713"));
        for (status, code) in [(500, "713"), (500, "714"), (500, "402"), (500, "501"), (500, "")] {
            assert!(is_end_of_list(status, code), "{status} {code}");
        }
        assert!(!is_end_of_list(500, "606"), "not allowed to list: a real error");
        assert!(!is_end_of_list(401, ""));
    }
}

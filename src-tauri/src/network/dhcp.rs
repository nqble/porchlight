//! Who hands out network addresses (DHCP). Only the router should. A second device answering (a "rogue DHCP
//! server") can point everyone's traffic and website lookups at itself. probe() sends one standard request
//! ("DHCP discover") on the home network and collects the offers for a few seconds; nothing is accepted, so no
//! address is taken. It uses one fixed made-up hardware address, so repeated checks can't fill the router's list.
use std::net::{Ipv4Addr, SocketAddrV4, UdpSocket};
use std::time::{Duration, Instant};

const COOKIE: [u8; 4] = [99, 130, 83, 99];

#[derive(Debug, Clone, PartialEq)]
pub struct Offer {
    /// Who it says it is (its "server identifier", or the sender's address if it gave none). Anyone can claim
    /// to be the router here, so `from` is what counts.
    pub server: Ipv4Addr,
    /// The address the answer really came from.
    pub from: Ipv4Addr,
    pub offered: Ipv4Addr,
    /// The router and DNS servers it tells devices to use.
    pub gateway: Option<Ipv4Addr>,
    pub dns: Vec<Ipv4Addr>,
}

pub fn discover_packet(xid: u32, mac: [u8; 6]) -> Vec<u8> {
    let mut p = vec![0u8; 236];
    p[0] = 1; // request
    p[1] = 1; // Ethernet
    p[2] = 6; // hardware address length
    p[4..8].copy_from_slice(&xid.to_be_bytes());
    p[10] = 0x80; // "broadcast the answer": this made-up address can't receive a direct reply
    p[28..34].copy_from_slice(&mac);
    p.extend_from_slice(&COOKIE);
    p.extend_from_slice(&[53, 1, 1]); // DHCP discover
    p.extend_from_slice(&[55, 4, 1, 3, 6, 54]); // ask for: netmask, router, DNS, server id
    p.push(255);
    p.resize(300, 0);
    p
}

pub fn parse_offer(b: &[u8], xid: u32, from: Ipv4Addr) -> Option<Offer> {
    if b.len() < 240 || b[0] != 2 || b[4..8] != xid.to_be_bytes() || b[236..240] != COOKIE {
        return None;
    }
    let ip = |s: &[u8]| Ipv4Addr::new(s[0], s[1], s[2], s[3]);
    let (mut kind, mut server, mut gateway, mut dns) = (0u8, None, None, vec![]);
    let mut i = 240;
    while i < b.len() {
        let code = b[i];
        if code == 255 {
            break;
        }
        if code == 0 {
            i += 1;
            continue;
        }
        let len = *b.get(i + 1)? as usize;
        let v = b.get(i + 2..i + 2 + len)?;
        match code {
            53 if len == 1 => kind = v[0],
            54 if len == 4 => server = Some(ip(v)),
            3 if len >= 4 => gateway = Some(ip(v)),
            6 => dns = v.as_chunks::<4>().0.iter().map(|c| ip(c)).collect(),
            _ => {}
        }
        i += 2 + len;
    }
    (kind == 2).then(|| Offer {
        server: server.unwrap_or(from),
        from,
        offered: ip(&b[16..20]),
        gateway,
        dns,
    })
}

/// Sends one discover from this PC's home address and collects every offer for `wait`.
pub fn probe(my_ip: Ipv4Addr, mac: [u8; 6], wait: Duration) -> Result<Vec<Offer>, String> {
    use socket2::{Domain, Protocol, Socket, Type};
    let s = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP)).map_err(|e| e.to_string())?;
    // Windows' own DHCP client also uses port 68; sharing it is allowed and both get the broadcast answers
    s.set_reuse_address(true).map_err(|e| e.to_string())?;
    s.set_broadcast(true).map_err(|e| e.to_string())?;
    s.bind(&SocketAddrV4::new(my_ip, 68).into())
        .map_err(|e| format!("can't use the address-handout port: {e}"))?;
    let sock: UdpSocket = s.into();
    sock.set_read_timeout(Some(Duration::from_millis(250)))
        .map_err(|e| e.to_string())?;
    let xid = (chrono::Utc::now().timestamp_subsec_nanos() ^ std::process::id().rotate_left(16)) | 1;
    sock.send_to(&discover_packet(xid, mac), "255.255.255.255:67")
        .map_err(|e| format!("sending the request: {e}"))?;
    let (end, mut buf, mut out) = (Instant::now() + wait, [0u8; 1500], Vec::<Offer>::new());
    while Instant::now() < end {
        if let Ok((n, from)) = sock.recv_from(&mut buf) {
            let from = match from.ip() {
                std::net::IpAddr::V4(a) => a,
                _ => continue,
            };
            if let Some(o) = parse_offer(&buf[..n], xid, from) {
                if !out.iter().any(|x| x.server == o.server && x.from == o.from) {
                    out.push(o);
                }
            }
        }
    }
    Ok(out)
}

/// A locally administered (made-up) hardware address, from a seed kept in the database.
pub fn fake_mac(seed: u64) -> [u8; 6] {
    let b = seed.to_be_bytes();
    [0x02, b[3], b[4], b[5], b[6], b[7]]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn offer_reply(xid: u32, opts: &[u8]) -> Vec<u8> {
        let mut p = vec![0u8; 236];
        p[0] = 2;
        p[4..8].copy_from_slice(&xid.to_be_bytes());
        p[16..20].copy_from_slice(&[192, 168, 1, 77]);
        p.extend_from_slice(&COOKIE);
        p.extend_from_slice(opts);
        p.push(255);
        p
    }

    #[test]
    fn builds_a_standard_discover() {
        let p = discover_packet(0x1234_5678, [2, 1, 2, 3, 4, 5]);
        assert_eq!(p.len(), 300);
        assert_eq!((p[0], p[1], p[2]), (1, 1, 6));
        assert_eq!(&p[4..8], &[0x12, 0x34, 0x56, 0x78]);
        assert_eq!(p[10], 0x80);
        assert_eq!(&p[28..34], &[2, 1, 2, 3, 4, 5]);
        assert_eq!(&p[236..243], &[99, 130, 83, 99, 53, 1, 1]);
    }

    #[test]
    fn reads_an_offer() {
        let from = Ipv4Addr::new(192, 168, 1, 254);
        let r = offer_reply(
            7,
            &[
                53, 1, 2, 54, 4, 192, 168, 1, 254, 3, 4, 192, 168, 1, 254, 6, 8, 192, 168, 1, 254, 1, 1, 1, 1, 0, 0,
            ],
        );
        let o = parse_offer(&r, 7, from).unwrap();
        assert_eq!((o.server, o.from), (from, from));
        assert_eq!(o.offered, Ipv4Addr::new(192, 168, 1, 77));
        assert_eq!(o.gateway, Some(from));
        assert_eq!(o.dns, vec![from, Ipv4Addr::new(1, 1, 1, 1)]);
        // no server id: the sender counts
        let r = offer_reply(7, &[53, 1, 2]);
        assert_eq!(
            parse_offer(&r, 7, Ipv4Addr::new(192, 168, 1, 66)).unwrap().server,
            Ipv4Addr::new(192, 168, 1, 66)
        );
        // claiming to be the router doesn't hide where it came from
        let r = offer_reply(7, &[53, 1, 2, 54, 4, 192, 168, 1, 254]);
        let o = parse_offer(&r, 7, Ipv4Addr::new(192, 168, 1, 66)).unwrap();
        assert_eq!((o.server, o.from), (from, Ipv4Addr::new(192, 168, 1, 66)));
    }

    #[test]
    fn ignores_what_isnt_an_offer_to_us() {
        let from = Ipv4Addr::new(192, 168, 1, 254);
        assert!(
            parse_offer(&offer_reply(7, &[53, 1, 2]), 8, from).is_none(),
            "someone else's request"
        );
        assert!(
            parse_offer(&offer_reply(7, &[53, 1, 5]), 7, from).is_none(),
            "an ACK, not an offer"
        );
        assert!(
            parse_offer(&offer_reply(7, &[53, 1, 2, 6, 40, 1]), 7, from).is_none(),
            "option longer than the packet"
        );
        assert!(parse_offer(&[2u8; 100], 7, from).is_none(), "too short");
    }

    #[test]
    fn made_up_addresses_are_marked_local() {
        let m = fake_mac(0xDEAD_BEEF_1234_5678);
        assert_eq!(m[0], 0x02);
        assert_eq!(m, fake_mac(0xDEAD_BEEF_1234_5678), "same seed, same address");
    }
}

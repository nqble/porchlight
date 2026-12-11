# 0002: No admin rights, no Nmap, no packet capture

**Context.** Network tools often need admin rights, a packet-capture driver (Npcap) or Nmap. Each is something a
beginner has to install, trust and keep updated, and admin rights make any bug more dangerous.

**Decision.** Porchlight uses only what Windows offers to normal programs: ARP requests (`SendARP`), ICMP pings
(`IcmpSendEcho`), plain TCP and UDP sockets, WMI and `netsh wlan` to list Wi-Fi networks. It installs per user.

**Consequences.** One installer, no prompts, nothing else to install. It cannot see traffic between other devices
(that would need packet capture), and a device that ignores ARP requests can stay hidden; the docs say so.

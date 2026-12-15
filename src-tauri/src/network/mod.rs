//! Code that talks to the network directly. Each file does one job and knows nothing about the database or the
//! window; `checks/` decides when to run them and what the results mean.
//! - `scan.rs`: finds the home network and sweeps it for devices (ARP, no admin rights needed)
//! - `probe.rs`: router and internet response, open services on a device, DNS servers, hosts file, Wi-Fi radio scan
//! - `upnp.rs`: asks the router which ports devices opened on it (UPnP)
//! - `dhcp.rs`: sends one standard address request to see who answers (only the router should)
//! - `online.rs`: the privacy check, which leaves the home network (public address and provider, who answers DNS)
//! - `speedtest.rs`: the built-in speed test against a nearby Speedtest server
//! - `links.rs`: opens the repository or an alert's help page in the web browser
//! - `updates.rs`: asks GitHub whether a newer Porchlight is out, and installs it (signature checked)

pub(crate) mod dhcp;
pub(crate) mod links;
pub(crate) mod online;
pub(crate) mod probe;
pub(crate) mod scan;
pub(crate) mod speedtest;
pub(crate) mod updates;
pub(crate) mod upnp;

# Changelog

What changed in each version, newest first. The format follows [Keep a Changelog](https://keepachangelog.com).

## Unreleased

The first public version (not released yet).

### Added

- A **?** next to every alert opens a page that explains it: what it means, the likely reasons and what to do
  ([docs/alerts](docs/alerts/README.md)).
- Two views: Simple (the default: what needs a look, who is home, three plain checks) and Advanced (a sidebar of
  pages: Overview, Devices, Internet, Router, Wi-Fi, Activity, Alerts). The window draws its own title bar and shows the
  name of the network the PC is on.
- Device list with a week of presence per device, usual hours, address history and open services.
- Notifications for never-seen devices, devices you watch arriving, and security alerts.
- Safety checks: router impersonation (ARP spoofing), risky services on devices, unusual hours, copies of the home
  Wi-Fi's name, ports opened on the router (UPnP), other devices handing out addresses (DHCP), and changes to DNS
  servers and the hosts file.
- Router and internet response every minute, with an outage list and a daily history.
- Optional checks that reach the internet, both off at first: a privacy check (public address, provider and which DNS
  servers answer, whichever DNS service you use) and a built-in speed test (against a nearby Speedtest server,
  the ones speedtest.net uses; nothing to install) at the hour you choose, every day, every 3 days or once a week.
- CSV export, light and dark themes, and Developer tools with simulated alerts.
- Updates inside the app: a daily check (can be turned off), "Update ready" in the window and one notification,
  and "Update now" in Settings, which installs a signed update and restarts.

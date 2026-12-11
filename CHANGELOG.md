# Changelog

What changed in each version, newest first. The format follows [Keep a Changelog](https://keepachangelog.com).

## Unreleased

The first public version (not released yet).

### Added

- Device list with a week of presence per device, usual hours, address history and open services.
- Notifications for never-seen devices, devices you watch arriving, and security alerts.
- Safety checks: router impersonation (ARP spoofing), risky services on devices, unusual hours, copies of the home
  Wi-Fi's name, ports opened on the router (UPnP), other devices handing out addresses (DHCP), and changes to DNS
  servers and the hosts file.
- Router and internet response every minute, with an outage list and a daily history.
- Optional checks that reach the internet, both off at first: a privacy check (public address, provider and which DNS
  servers answer) and a built-in nightly speed test (Cloudflare's free speed test; nothing to install).
- CSV export, light and dark themes, and Developer tools with simulated alerts.
- Updates inside the app: a daily check (can be turned off), "Update available" in the window and one notification,
  and "Update now" in Settings, which installs a signed update and restarts.

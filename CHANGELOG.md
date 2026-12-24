# Changelog

Every release, newest first. An entry becomes the release's notes on GitHub, and the app shows them after the update:
see [docs/RELEASING.md](docs/RELEASING.md#release-notes) for the format.

## v1.0.1 — calmer alerts, truer charts

### 🐛 Fixed

- **No alert for going back to normal.** Turning a VPN on and off twice in a day no longer warns you the second time.
- **No lost warnings.** If a warning about your router or internet provider can't be saved, Porchlight tries again at the next check.
- **"… is mine" is about one device.** Warnings about other devices handing out addresses stay open.
- **"What to do" always opens something,** also for a copy of your Wi-Fi or a device you removed.
- **Honest times in the activity feed.** Hours when your PC was off no longer count as time a device was connected.
- **Charts survive a new scan interval.** Scanning more often no longer makes the past week look as if your PC was off.
- **A clean first start.** No "Invalid Date" or charts from 1970 before the first scan.
- **Port forwards on more routers.** Some routers leave out a detail that Porchlight relied on to read them.
- **The Router page names your own devices.** It no longer says only your router answered when a device you marked as yours did too.
- **Wi-Fi listening shows its real state.** Turning it back on no longer says it is off until the next scan.
- **No blank names.** A provider without a name says so, and Settings shows your Wi-Fi also when it is out of range.

## v1.0.0 — the first release

Porchlight shows who is on your home Wi-Fi and tells you, in plain words, when something isn't right. Everything it learns stays on your PC.

### ✨ New

- **Every device on your network.** Its name, maker and usual hours, a week of presence, the addresses it has had and the services it leaves open.
- **Notifications that matter.** A device that was never seen before, a device you follow coming home, and security warnings.
- **Safety checks.** Something pretending to be your router, risky services on a device, a copy of your Wi-Fi's name nearby, ports opened to the internet, another device handing out addresses, and changes to DNS or the hosts file. Each learns what is normal before it warns.
- **Help for every alert.** The **?** beside it opens a page with the likely reasons, the harmless ones first, and what to do.
- **Two views.** Simple shows what needs a look, who is home and three checks. Advanced has a page for each part of your network.
- **Your internet line.** Response times every minute, outages, and a daily history.
- **A speed test when you want it.** Off at first. Choose the hour, and every day, every 3 days or once a week.
- **A privacy check.** Off at first. It shows your public address, your provider and who answers your DNS lookups, whichever DNS service you use.
- **Updates in one click.** Porchlight downloads the new version, installs it out of sight and opens again with what's new.
- **Your data as spreadsheets.** Export the device list and daily history from Settings.
- **Light and dark themes,** matching Windows unless you choose one.

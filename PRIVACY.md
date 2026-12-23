# Privacy

Porchlight watches your home network so that you know what is on it. **Everything it learns stays on your PC.** There is no
account, no telemetry and no crash reporting, and it never uploads your device list or anything else about your home.

This page lists every request the app can make.

## At a glance

| What | Contacts | When | Starts as |
|---|---|---|---|
| Scans and router checks | Your own network only | Every 15 minutes | On |
| [Internet response time](#response-time) | `1.1.1.1` (Cloudflare), or `8.8.8.8` (Google) if that fails | Every minute | On |
| [Update check](#update-check) | GitHub | Once a day | On, can be turned off |
| [Privacy check](#privacy-check) | Mullvad's check service | Every 6 hours, or an hour after a failed one | **Off** |
| [Speed test](#speed-test) | speedtest.net and a server near you | At the time you choose: daily, every 3 days or weekly | **Off** |
| [GitHub logo and the "?" buttons](#links-to-github) | GitHub, in your browser | Only when you click | – |

Everyone you contact on the internet sees your public address. That is how the internet works, and it is true for every
website you visit. Nothing about your devices or your network is in any of these requests.

## On your own network

This traffic never goes past your router.

- **The scan** asks each address on your network who is there (ARP), and asks your router what those devices are called.
  When a device first joins, and about once a week
  after that, Porchlight also tries a short list of well-known services on it, to spot risky ones.
- **The router checks** ask your router which ports devices opened on it (UPnP). About once an hour they send one ordinary
  address request (DHCP) from a made-up hardware address, to see who answers. Nothing is accepted or changed.
- **Listening for Wi-Fi** lists the networks your PC can hear, as Windows does when you open the Wi-Fi menu. It never
  connects to them.

## On the internet

### Response time

One ping a minute, to time your connection and notice outages. Nothing else is in it.

### Update check

Once a day Porchlight asks GitHub for the public file that names its newest version (`latest.json` on the project's
releases page). When you click **Update now**, it downloads the installer from there too. Turn the daily check off under
Settings → Updates.

### Privacy check

Off until you turn it on. It asks Mullvad's public check service, `am.i.mullvad.net`, which address and provider the
internet sees, and which DNS servers looked up a made-up name. It works whichever provider or DNS service you use. Mullvad
describes on its website how it handles these requests.

### Speed test

Off until you turn it on, or press **Test now**. It takes about 30 seconds:

1. `www.speedtest.net` gives a list of servers near your public address.
2. Porchlight tries the nearest few, then downloads from and uploads to the fastest one. Most are run by internet
   providers.

The data it sends is meaningless filler. Porchlight works out the result itself and keeps it on your PC. No Ookla program is
involved.

### Links to GitHub

The GitHub logo and the **?** buttons open a page of this project in your web browser, and only when you click. GitHub can
see which help page you opened, but not which device or network the alert was about.

## What is stored, and where

One folder on your PC: `%LOCALAPPDATA%\io.github.nqble.porchlight\`. It holds:

- a database with your devices (names, makers, network and hardware addresses), when each was seen, your alerts, and the
  history of your connection;
- your settings;
- a log (`debug.log`) and a summary of the last week (`wifi-week.json`).

Which devices were on at each scan is kept for 7 days, response times for 30 days and alerts for 90 days. The device list
and one summary line per day stay until you remove them.

**To remove everything,** uninstall Porchlight and delete that folder.

## For contributors

Only the code in `src-tauri/src/network/` may talk to the network, and the window gets everything through the app, never
from the network directly. `npm test` checks this (`tools/check-privacy.mjs`); please don't weaken it.

A change that sends anything new off the PC needs a line on this page in the same pull request, and must start off.

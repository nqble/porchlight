# Privacy

Porchlight watches your home network so that you know what is on it. Everything it learns stays on your PC.

## What stays on your PC

- The list of devices (names, makers, network and hardware addresses), when each was seen, the alerts, and the
  history of your router and internet response. All of it is in one database file in
  `%LOCALAPPDATA%\io.github.nqble.porchlight\`, with the app's settings and its log (`debug.log`).
- Porchlight has no account, no telemetry and no crash reports. It never uploads the device list or anything else it
  learns.

To remove everything, uninstall Porchlight and delete that folder.

## What Porchlight sends, and to whom

On your home network only (it never leaves your router):

- **The scan:** an address request (ARP) to each address on your home network, and a connection attempt to a short
  list of well-known services on a device when it first joins and once a week, to spot risky ones.
- **The router checks:** a question to your router about ports devices opened on it (UPnP), and once an hour one
  standard address request (DHCP) from a made-up hardware address, to see who answers. Nothing is accepted or changed.
- **Listening for Wi-Fi:** the PC's Wi-Fi radio lists the networks it can hear, as Windows does when you open the
  Wi-Fi menu. It never connects to them.

To the internet:

- **Once a minute,** a ping to `1.1.1.1` (or `8.8.8.8` if that fails) to time your internet connection. Nothing else
  is in it.
- **Once a day, unless you turn it off (Settings → Updates): the update check.** A request to GitHub for the public
  file that names Porchlight's newest version (`latest.json` on the project's releases page). GitHub sees your public
  address, as with any website. Nothing about your network is in it. When you click **Update now**, the new installer
  is downloaded from the same releases page.
- **Only if you turn it on (off at first): the privacy check, every 6 hours.** A request to Mullvad's public check
  service, `am.i.mullvad.net`, which sees your public address (as every website does) and answers with your provider and
  which DNS servers answered a made-up name. Mullvad describes how it handles these requests on its website.
- **Only if you turn it on (off at first): the nightly speed test.** About 30 seconds of downloading from and
  uploading to a Speedtest server (the ones speedtest.net uses, most run by internet providers). The list of nearby
  servers comes from `www.speedtest.net`, which sees your public address to find servers near it; Porchlight then
  uses the quickest of them, which sees your public address and the test traffic, as with any website. No Ookla
  program is involved. The results are worked out and kept on your PC; none are sent anywhere.
- **Only when you click the GitHub logo or a "?" next to an alert:** your web browser opens the repository, or the
  page about that alert, on GitHub, which then sees that visit, as any website would. Which device or network the alert is about is not part of it.

## For contributors

Only the code in `src-tauri/src/network/` may talk to the network, and the window gets everything through the app,
never from the network directly. `npm test` checks this (`tools/check-privacy.mjs`); please don't weaken it.
A change that sends anything new off the PC needs a line in this file in the same pull request, and must start off.

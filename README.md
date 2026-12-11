<p align="center"><img src="assets/logo/logo.svg" width="96" alt="Porchlight logo: a house at night with its door lit"></p>

<h1 align="center">Porchlight</h1>

<p align="center">A small Windows tray app that keeps an eye on your home Wi-Fi:<br>who is connected, who is new, and whether something on the network is pretending to be what it isn't.</p>

> **Status:** early, and shared as-is. It is a personal project that grew up: it works well on the networks it was
> built on, but expect rough edges, and there is no promise of support. The name and logo are not final yet.

## What it does

Porchlight runs quietly in the tray and looks at the home network your PC is connected to, whichever one that is.
Everything it learns stays on your PC.

- **Who is on your Wi-Fi.** A scan every 15 minutes finds every device on the network, with its name and maker.
  A notification tells you once when a device joins that has never been seen before, and the tray icon stays amber
  until you say you know it.
- **When devices come and go.** A week of presence for every device, its usual hours, and an optional "tell me when
  it arrives" for the devices you care about.
- **Safety checks**, each one learning what is normal for your network first:
  - something answering as your router that isn't your router (ARP spoofing), or the router changing;
  - a device with a risky service open (Telnet, FTP, Android debugging and similar);
  - a known device joining at a night hour it never uses;
  - a copy of your Wi-Fi's name from another access point (an "evil twin"), heard by listening only;
  - a device opening ports on your router to the internet (UPnP);
  - another device handing out network addresses besides your router (rogue DHCP), and changes to the DNS servers
    your router hands out;
  - changes to this PC's DNS servers or its hosts file.
- **Your internet line.** Router and internet response once a minute, with outages listed for 30 days.
- **Plain words.** Every alert says what happened, why it matters and what to do, without jargon.

It is light: no admin rights, no extra tools to install, no background service. Between looks it is just a tray icon,
and the window is fully closed when you close it.

## What it doesn't do

- It doesn't block anything or change your router or Wi-Fi settings. It watches and tells you.
- It doesn't check your PC itself (antivirus, updates). It is about the home network.
- It never sends your device list or anything it learns to anyone. See [PRIVACY.md](PRIVACY.md).

## Install

Porchlight runs on Windows 10 and 11.

There is no published release yet. Until there is, build it from source (below). When releases appear, the installer
will be on the [Releases page](https://github.com/nqble/porchlight/releases). The installer isn't code-signed, so Windows
SmartScreen will warn you the first time ("Windows protected your PC" → More info → Run anyway).

Once installed, Porchlight keeps itself up to date: once a day it asks GitHub whether a newer version is out, and
shows **Update available** when there is one. It installs only when you click **Update now** (Settings → Updates), and
only an update signed by the project is accepted. You can turn the daily check off in Settings.

## Optional checks that leave your network

Besides the daily update check, two checks need the internet. They start **off**; turn them on in Settings if you
want them.

- **Privacy check, every 6 hours:** asks Mullvad's free public check service (`am.i.mullvad.net`) which address and
  provider the internet sees you as, and which DNS servers really answer your lookups. You are told when your
  provider or public address changes, and, if your PC is set to Mullvad's DNS, when some lookups skip it.
- **Nightly speed test:** uses Ookla's official Speedtest CLI, which you download yourself (its license is Ookla's):
  get the Windows version from [speedtest.net/apps/cli](https://www.speedtest.net/apps/cli) and put `speedtest.exe` in
  `%LOCALAPPDATA%\io.github.nqble.porchlight\ookla\`. Placing it there means you accept Ookla's license and privacy
  terms. Results are shared with Ookla, as on speedtest.net.

## Build from source

You need Windows 10 or 11, [Rust](https://rustup.rs) (stable), [Node.js](https://nodejs.org) 20 or newer, and the
WebView2 runtime (already part of Windows 11).

```
npm ci
npm run dev      # run the app with hot reload
npm run build    # the installer, in src-tauri/target/release/bundle/nsis/
```

The window's design can also be previewed in a normal browser with a made-up sample network: `npm run vite`, then
open http://localhost:1420. More in [docs/DEBUGGING.md](docs/DEBUGGING.md).

## Contributing

Bug reports and ideas are welcome as [issues](https://github.com/nqble/porchlight/issues). Please read
[CONTRIBUTING.md](CONTRIBUTING.md) first; the map of the code is [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).
Found a security problem? Please report it privately, as [SECURITY.md](SECURITY.md) explains.

## License

[MIT](LICENSE). The list of device makers comes from the IEEE's public registry; Ookla's Speedtest CLI is not part of
Porchlight and keeps its own license.

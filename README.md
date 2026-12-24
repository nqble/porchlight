<p align="center">
  <img src="assets/logo/logo.svg" alt="" width="96" height="96">
</p>

<h1 align="center">Porchlight</h1>

<p align="center">
  <b>Know who's on your home Wi-Fi, and hear about it when something isn't right.</b> A small, private Windows app that
  explains itself in plain words.
</p>

<p align="center">
  <a href="https://github.com/nqble/porchlight/releases/latest"><img src="https://img.shields.io/github/v/release/nqble/porchlight?style=flat-square" alt="Latest release"></a>
  <a href="https://github.com/nqble/porchlight/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/nqble/porchlight/ci.yml?branch=main&label=checks&style=flat-square" alt="Checks on the main branch"></a>
  <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-blue?style=flat-square" alt="Windows 10 and 11">
  <a href="LICENSE"><img src="https://img.shields.io/github/license/nqble/porchlight?style=flat-square" alt="MIT license"></a>
</p>

<p align="center">
  <a href="https://github.com/nqble/porchlight/releases/latest"><b>Download</b></a> ·
  <a href="CHANGELOG.md">What's new</a> ·
  <a href="docs/USING.md">User guide</a> ·
  <a href="#privacy">Privacy</a> ·
  <a href="#contributing">Contribute</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/simple-dark.png">
    <img src="docs/images/simple-light.png" alt="The Simple view: two things need a look, a camera with a risky service open and a new phone. Below them, the devices that are home right now and three checks that passed" width="760">
  </picture>
  <br>
  <sub>The network in every picture is made up.</sub>
</p>

## Why Porchlight

Your router knows which devices are on your Wi-Fi, but it rarely tells you when a new one joins, and almost never when
something looks wrong.

- 💬 **Plain words.** Every alert says what happened, why it matters and what to do.
- 🔕 **Quiet.** Each check learns what is normal on your network before it warns about anything.
- 🔒 **Private.** No account, no cloud, no telemetry. What it learns about your home never leaves your PC.
- 🪶 **Light.** The installer is about 3.6 MB. The app waits in the tray with about 15 MB of memory.
- 🙌 **Nothing to set up.** No admin rights, no extra tools, and it opens with Windows.

## Features

### Two views

**Simple**, above, shows what needs a decision, who is home and three checks. **Advanced** has a page for each part of
your network.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/overview-dark.png">
  <img src="docs/images/overview-light.png" alt="The Advanced view's Overview page: four key numbers, the internet connection over the last 24 hours, eight safety checks and recent activity">
</picture>

### Devices

See who is on the network now, who is new and when each one is usually on. Give them names, and get a notification when
someone's phone arrives home.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/devices-dark.png">
  <img src="docs/images/devices-light.png" alt="The Devices page: a searchable list of every device with its status, a week of presence, address and first-seen date">
</picture>

### Safety checks

Porchlight tells you when:

- something is [pretending to be your router](docs/alerts/router-spoof.md), or
  [handing out addresses](docs/alerts/dhcp-rogue.md) in its place;
- your router's [DNS setting changed](docs/alerts/router-dns-changed.md);
- a device has a [risky service](docs/alerts/risky-ports.md) such as Telnet, or
  [opened a port](docs/alerts/port-opened.md) on your router to the internet;
- [a copy of your Wi-Fi's name](docs/alerts/rogue-wifi.md) is being broadcast nearby;
- this PC's [DNS servers](docs/alerts/dns-changed.md) or [hosts file](docs/alerts/hosts-changed.md) changed, which
  malware does to redirect websites.

The **?** beside an alert opens [its own page](docs/alerts/README.md) with the likely reasons, the harmless ones first.

### Internet

See [outages](docs/alerts/outage.md) and response times, checked every minute. Two more checks are off until you turn
them on: a privacy check (your public address, your provider and who answers your DNS lookups) and a speed test, at the
time and as often as you choose.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/internet-dark.png">
  <img src="docs/images/internet-light.png" alt="The Internet page: response times, this week's outages, what the internet sees, and speed over time">
</picture>

## Get started

1. **Download** the installer from [Releases](https://github.com/nqble/porchlight/releases/latest) and run it. It isn't
   code-signed: if SmartScreen warns, click **More info → Run anyway**.
2. **Open Porchlight.** It scans your network right away. What it finds this first time counts as known.
3. **Look through the list once,** under **Advanced → Devices**, for anything you don't recognize.
4. **Close the window.** Porchlight keeps watching from the tray.

You need Windows 10 or 11 (64-bit). New versions install in one click. [Using Porchlight](docs/USING.md) has the rest.

**Is it for you?** It works best on a PC at home that is on for much of the day. What it doesn't do:

- **Block devices.** It watches and warns, but can't put a device off your Wi-Fi or change your router.
- **Watch while the PC is off,** asleep or away from home.
- **Protect the PC itself.** It isn't an antivirus or a firewall.
- **See every network in the house.** Devices on a guest Wi-Fi are usually kept apart and don't show up.

SmartScreen's warning only means the download isn't signed. An **antivirus detection** is different: don't override it;
[open an issue](https://github.com/nqble/porchlight/issues) with the detection's name.

## Privacy

- No account, no analytics, no telemetry. Porchlight keeps what it learns on your PC.
- Out of the box it contacts the internet for two things: **a ping every minute** to time your connection, and **one
  question a day to GitHub** about a newer version, which can be turned off. Neither says anything about your network.
- Only one folder of the code may use the network, and an automatic check on every change keeps it that way.

[PRIVACY.md](PRIVACY.md) lists every request the app can make, and to whom.

## Building from source

You need Windows 10/11, [Rust](https://rustup.rs) (stable) with the Microsoft C++ build tools its installer offers, and
[Node.js](https://nodejs.org) 22.18 or newer.

```powershell
git clone https://github.com/nqble/porchlight.git
cd porchlight
npm ci
npm run dev           # run it, with live reload of the window
npm run vite          # only the window, in a browser, with a made-up network (no Rust needed)
npm test              # Rust and window tests, and the privacy check
npm run check:types   # type-check the window's code
npm run format        # format the code (Prettier + rustfmt); CI checks it
npm run build         # installer in src-tauri/target/release/bundle/nsis/
```

Built with [Tauri](https://tauri.app) (Rust + Windows' own web view), [Preact](https://preactjs.com) with TypeScript,
[Tailwind CSS](https://tailwindcss.com), [TanStack Query](https://tanstack.com/query) and
[tauri-specta](https://github.com/specta-rs/tauri-specta).

## Contributing

Contributions are welcome. Porchlight is young and worked on in spare time, so expect a rough edge on networks it hasn't
met, and please [report it](https://github.com/nqble/porchlight/issues). For anything big, open an issue first. Start with
[CONTRIBUTING.md](CONTRIBUTING.md). Where every file lives: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md). Choices already
made: [docs/decisions/](docs/decisions/README.md). Everything else: [docs/](docs/README.md).

Found a security problem? Please [report it privately](SECURITY.md).

## License

[MIT](LICENSE). Third-party components keep their own licenses. Device makers come from the IEEE's public registry.
Porchlight isn't connected to Ookla, Mullvad or any other service it can contact.

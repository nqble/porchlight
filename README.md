<p align="center"><img src="assets/logo/logo.svg" width="104" alt="Porchlight logo: a house at night with its door lit"></p>

<h1 align="center">Porchlight</h1>

<p align="center"><b>Know who's on your home Wi-Fi, and hear about it when something isn't right.</b><br>
A small, private Windows app that sits in the tray and explains itself in plain words.</p>

<p align="center">
  <a href="https://github.com/nqble/porchlight/actions/workflows/ci.yml"><img src="https://github.com/nqble/porchlight/actions/workflows/ci.yml/badge.svg" alt="CI status"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-4f46e5" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/accounts%20%26%20telemetry-none-0aac23" alt="No accounts, no telemetry">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-4f46e5" alt="MIT license"></a>
</p>

<p align="center">
  <a href="#install">Install</a> ·
  <a href="docs/USING.md">User guide</a> ·
  <a href="docs/alerts/README.md">What the alerts mean</a> ·
  <a href="PRIVACY.md">Privacy</a> ·
  <a href="docs/README.md">All docs</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/simple-dark.png">
    <img src="docs/images/simple-light.png" width="760" alt="Porchlight's Simple view: two things need a look, a camera with a risky service open and a new phone. Below them, the devices that are home right now and three checks that passed.">
  </picture>
  <br><sub>The network in every screenshot is made up.</sub>
</p>

## Why Porchlight

Your router knows which devices are on your Wi-Fi, but it rarely tells you when a new one joins, and almost never when
something looks wrong. The tools that do were mostly made for people who run networks for a living.

Porchlight is for everyone else:

- **It speaks plainly.** Every alert says what happened, why it matters and what to do. The **?** beside it opens a
  [page](docs/alerts/README.md) with the likely reasons, the harmless ones first.
- **It stays quiet.** Each check learns what is normal on your network before it warns about anything.
- **It keeps to itself.** No account, no cloud, no telemetry. What it learns about your home never leaves your PC.
- **It's light.** A 3.5 MB installer, about 15 MB of memory in the tray, no admin rights, and nothing else to install.

## What it watches

| | What you find out |
|---|---|
| **Your devices** | Who is on the network now, who is new, when each one is usually on, and, if you like, when someone's phone arrives home |
| **Your router** | Whether [something is pretending to be it](docs/alerts/router-spoof.md), [handing out addresses](docs/alerts/dhcp-rogue.md) in its place, or has [changed its DNS](docs/alerts/router-dns-changed.md) |
| **Open doors** | Devices with a [risky service](docs/alerts/risky-ports.md) such as Telnet, and [ports they open](docs/alerts/port-opened.md) on your router to the internet |
| **Your Wi-Fi's name** | Whether [a copy of it](docs/alerts/rogue-wifi.md) is being broadcast nearby |
| **Where this PC's traffic goes** | Changes to its [DNS servers](docs/alerts/dns-changed.md) and [hosts file](docs/alerts/hosts-changed.md), which malware uses to redirect websites |
| **Your internet line** | [Outages](docs/alerts/outage.md) and response times, checked every minute |

Two more checks need the internet, so they are **off until you turn them on**: a privacy check (your public address,
your provider and who really answers your DNS lookups) and a speed test at a time and as often as you choose.

## Two views

**Simple** is what you see above: what needs a decision, who is home, and three checks. **Advanced** has everything else.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/overview-dark.png">
  <img src="docs/images/overview-light.png" alt="The Advanced view's Overview page: four key numbers, the internet connection over the last 24 hours, eight safety checks and recent activity.">
</picture>

<details>
<summary><b>More screenshots:</b> Devices and Internet</summary>
<br>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/devices-dark.png">
  <img src="docs/images/devices-light.png" alt="The Devices page: a searchable list of every device with its status, a week of presence, address and first-seen date.">
</picture>
<br><br>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/internet-dark.png">
  <img src="docs/images/internet-light.png" alt="The Internet page: response times, this week's outages, what the internet sees, and speed over time.">
</picture>
</details>

## Is it for you?

**Yes, if** you have a Windows PC at home that is on for much of the day, and you want to know who is on your network
without becoming a network expert.

**Probably not, if** you need one of these:

- **Blocking.** Porchlight watches and warns. It can't block a device or change your router.
- **Round-the-clock coverage from a laptop.** It only watches while the PC is on and at home.
- **Protection for the PC itself.** It isn't an antivirus or a firewall.
- **A view of every network in the house.** Devices on a guest Wi-Fi are usually kept apart and don't show up.

## Install

> [!NOTE]
> There is no ready-made download yet. Until the first release appears on the
> [Releases page](https://github.com/nqble/porchlight/releases), you can build the installer yourself, as below.

You need Windows 10 or 11 and:

- [Rust](https://rustup.rs) (stable). Its installer also offers the Microsoft C++ build tools it needs.
- [Node.js](https://nodejs.org) 22.18 or newer.
- The WebView2 runtime, which Windows 11 already has.

```powershell
git clone https://github.com/nqble/porchlight.git
cd porchlight
npm ci
npm run build
```

The installer is then in `src-tauri\target\release\bundle\nsis\`. It isn't code-signed, so Windows may warn you the first
time: choose **More info**, then **Run anyway**.

Porchlight scans as soon as it starts, and opens with Windows from then on; you can turn that off in Settings.
[Using Porchlight](docs/USING.md) walks you through the first day.

## Private by design

Out of the box, Porchlight contacts the internet for two things: a ping every minute to time your connection, and one
question a day to GitHub about a newer version. Neither says anything about your network.

That is more than a promise. Only one folder of the code is allowed to use the network, and an automatic check runs on
every change to keep it that way. [PRIVACY.md](PRIVACY.md) lists every request the app can make, and to whom.

## Contributing

Bug reports and ideas are welcome as [issues](https://github.com/nqble/porchlight/issues). For code, start with
[CONTRIBUTING.md](CONTRIBUTING.md) and the [map of the code](docs/ARCHITECTURE.md). You can try the window in a browser,
with a made-up network and no Rust, using `npm run vite`.

Found a security problem? Please [report it privately](SECURITY.md).

## Status and license

Porchlight is young: a personal project that grew up, shared as it is and worked on in spare time. It does well on the
networks it was built on, so expect a rough edge on others, and please report it.

[MIT license](LICENSE). Built with [Tauri](https://tauri.app), Rust and [Preact](https://preactjs.com). Device makers come
from the IEEE's public registry. Porchlight isn't connected to Ookla, Mullvad or any other service it can contact.

# Using Porchlight

Everything you need to live with the app. No network knowledge required.

- [The first day](#the-first-day)
- [The tray icon](#the-tray-icon)
- [Simple view](#simple-view)
- [Advanced view](#advanced-view)
- [Getting to know your devices](#getting-to-know-your-devices)
- [Settings](#settings)
- [What it can't see](#what-it-cant-see)
- [Questions](#questions)

## The first day

1. **Start Porchlight.** It scans your network right away, which takes a few seconds. Everything it finds this first time
   counts as known, so you won't get an alert for each device you own.
2. **Look through the list once.** Open **Advanced → Devices**. Is there anything you don't recognize?
   [A new device joined](alerts/new-device.md) explains how to find out what it is.
3. **Give the mysterious ones a name.** Hover over a device and click the pencil. "Upstairs TV" is easier to live with than
   a row of numbers.
4. **Turn on the extras if you want them.** In Settings, under **Online checks**: the privacy check and the speed
   test. Both are off because they contact someone outside your home.
5. **Close the window.** Porchlight keeps watching from the tray and notifies you when something needs a look.

The checks learn what is normal for your network during this time. Something that is already wrong on the first day is
learned as normal too, which is why step 2 is worth a few minutes.

## The tray icon

The little house near the clock tells you how things are.

| Color | What it means |
|---|---|
| **Green** | Nothing needs you |
| **Amber** | A new device joined, or the last scan didn't work |
| **Red** | A security alert is waiting |

Right-click it to open Porchlight, scan now or quit. Closing the window doesn't quit the app.

## Simple view

The view you start with. From top to bottom:

- **The headline** says whether anything needs a look.
- **The things that do,** each with its answers. **Got it** puts an alert away, and **It's ours** marks a new device as
  known. The **?** opens a page about that alert in your browser.
- **Home right now** shows which devices are on the network and since when. Those that left in the last day are faded.
- **Three checks:** your internet, your router, and copies of your Wi-Fi's name nearby.

## Advanced view

Switch with the button in the title bar. Porchlight remembers which view you used last.

| Page | What's on it |
|---|---|
| **Overview** | Key numbers, the connection over the last 24 hours, the eight safety checks and recent activity |
| **Devices** | Every device, with search, filters and a week of presence |
| **Internet** | Response times, outages, your public address and provider, and speed over time |
| **Router** | Its open services, the ports devices opened on it, and who hands out network addresses |
| **Wi-Fi** | Your signal at this PC, and the networks nearby |
| **Activity** | Who came and went, the last 24 hours as a timeline, and the busiest hours |
| **Alerts** | What is open now, and everything from the last 30 days |

## Getting to know your devices

Click a device to see its details:

- **When it's usually on,** hour by hour, and the last seven days.
- **Tell me when it joins.** Turn this on for a family member's phone, for example, and you get a
  notification when they come home.
- **Open services.** Which connections the device accepts. Risky ones are marked;
  [this page](alerts/risky-ports.md) says what to do about them.
- **Addresses** it has had on your network.
- **Forget this device,** for something that won't come back. If it does, it shows up as new.

## Settings

Open them with the gear in the title bar.

| Setting | Starts as | Good to know |
|---|---|---|
| Theme | Match Windows | |
| Start with Windows | On | |
| Look for devices every | 15 minutes | More often catches short visits; less often uses less |
| Listen for nearby Wi-Fi | On | Finds copies of your Wi-Fi. Needs Wi-Fi turned on, even if this PC uses a cable |
| Notifications | On | Separate switches for new devices, security warnings and devices you follow |
| Privacy check every 6 hours | Off | Asks a public service which address, provider and DNS the internet sees; tries again after an hour if that failed |
| Speed test | Off | About 30 seconds. Choose the hour (2 AM at first) and every day, every 3 days or once a week. If the PC is asleep then, it tries in the next 3 hours. On a very fast line one test can use several gigabytes |
| Check for updates once a day | On | Only installs when you click **Update now**. Porchlight then opens again with the release notes; **Read notes** shows them any time |

**Export to a spreadsheet** saves your device list and daily history as CSV files in Downloads.

## What it can't see

- **Anything while this PC is off or asleep.** Charts show those hours as "PC off", not as devices being away.
- **Devices on another network,** such as a guest Wi-Fi that your router keeps apart.
- **Very large networks.** A scan covers the 254 addresses around this PC, which is how nearly every home is set up.
- **What your devices do online.** Porchlight knows who is there, not which websites anyone visits.
- **A device that doesn't answer.** A few stay silent when asked, and phones do so while they sleep. Porchlight allows for
  short gaps.

## Questions

**My own phone shows up as new. Why?**
Phones hide behind a made-up hardware address, and sometimes change it. [How to stop
that](alerts/new-device.md#what-to-do).

**Can Porchlight remove a device from my Wi-Fi?**
No. It only watches. To put someone off your Wi-Fi, [change its
password](alerts/README.md#two-things-several-pages-ask-you-to-do) or block the device in your router.

**Does it work when my PC is connected by cable?**
Yes. It sees every device on the same network, on Wi-Fi or on a cable. Only the check for copies of your Wi-Fi needs the
PC's Wi-Fi to be turned on.

**Does it slow down my network or PC?**
A scan sends one tiny question to each address, and takes a few seconds. Between scans, the app waits in about 15 MB of
memory. The speed test does fill your line, which is why it runs at an hour you choose.

**I use a VPN. Is that a problem?**
No, but expect an alert or two the first time, because your [provider](alerts/isp-changed.md) and
[DNS](alerts/dns-changed.md) change when it is on. If scans fail, allow access to your local network in the VPN's settings.

**My firewall asks about Porchlight. What does it need?**
Your own network for the scans, and the internet for the update check and the two optional checks.
[PRIVACY.md](../PRIVACY.md) lists every address it contacts.

**Where is my data, and how do I remove it?**
In `%LOCALAPPDATA%\io.github.nqble.porchlight`. Uninstall Porchlight in Windows Settings, then delete that folder.

**Something doesn't work.**
Please [open an issue](https://github.com/nqble/porchlight/issues). Leave out device names, addresses and your Wi-Fi's name.

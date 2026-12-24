# Architecture

A small Tauri 2 app: a Rust process that runs in the tray and does all the work, and a dashboard window (Preact,
TypeScript, Tailwind CSS) that only shows what the Rust side found. The window asks for everything through typed
Tauri commands (tauri-specta writes `ui/src/data/bindings.ts`); it never touches the network or the database itself.

```mermaid
flowchart LR
  subgraph app["Porchlight (Rust, in the tray)"]
    checks["checks/<br>when to look, what it means"]
    network["network/<br>the only code that talks to the network"]
    store[("store/<br>local database")]
    commands["commands/<br>what the window can ask"]
  end
  window["Window (ui/)<br>only while it is open"]
  home(["Home network"])
  internet(["Internet"])

  checks --> network
  network <--> home
  network -.->|"few requests, all in PRIVACY.md"| internet
  checks <--> store
  checks --> alerts["Notifications and tray icon"]
  window <-->|typed commands| commands
  commands --> checks
  commands <--> store
```

## How it works

1. Every 15 minutes (`checks/devices.rs`) the app finds the home network the PC is on, sweeps it for devices
   (`network/scan.rs`) and records who is there (`store/scans.rs`). New and returning devices raise notifications.
2. After each scan it runs the safety checks in `checks/`: the router's identity, DNS settings and hosts file, the
   router's port openings and address handout, open services on new devices, and nearby Wi-Fi.
3. Once a minute (`checks/health.rs`) it times the router and the internet for the outage history. Once a day
   (`checks/updates.rs`) it asks GitHub whether a newer version is out; installing waits for a click
   (docs/RELEASING.md).
4. Each check learns what is normal first, saves what it finds in a local libSQL database (`store/`), and raises an
   alert when something changes. The tray icon (`tray.rs`) turns amber or red while something needs a look.
5. The window (`window.rs`) is created when opened and destroyed 10 minutes after it is closed, so between looks only
   the tray icon is in memory ([decision 0004](decisions/0004-the-window-exists-only-while-open.md)).

## Folder map

```
porchlight/
├── README.md  PRIVACY.md  SECURITY.md  CONTRIBUTING.md  CODE_OF_CONDUCT.md  CHANGELOG.md  LICENSE  CLAUDE.md
├── .github/            CI (checks every pull request on Windows), the Release workflow (signed installer and
│                       update file on a draft release), issue and pull request templates, dependabot
├── assets/logo/        the logo and tray icons as SVG drawings; the app's icons are made from them
├── docs/               you are here. README.md is the index; USING.md is the user guide; alerts/ has a page per
│                       alert (the "?" in the app opens them); decisions/ explains why things are the way they are;
│                       proposals/ holds what is not settled yet; images/ are the README's screenshots
├── tools/              make-icons.mjs (icons from the drawings), update-makers.mjs (device makers from the IEEE
│                       registry), check-privacy.mjs (only network/ talks to the network), time-open.ps1 (how fast
│                       the window opens); for releases: set-version.mjs, release-notes.mjs,
│                       update-manifest.mjs (docs/RELEASING.md)
├── src-tauri/          the Rust app
│   ├── tauri.conf.json   name, identifier, version, window security policy, installer, updater (public key)
│   ├── tauri.release.conf.json  added by release builds only: makes the signed update files
│   ├── icons/            made by tools/make-icons.mjs; don't edit by hand
│   ├── resources/        mac-prefixes.txt: device makers (made by tools/update-makers.mjs)
│   └── src/
│       ├── main.rs         entry point: starts the database, the tray, the scan loop and the minute check
│       ├── model.rs        the shapes shared with the window (exported to ui/src/data/bindings.ts)
│       ├── commands/       everything the window can ask for, one file per area
│       │   ├── mod.rs        the list of commands (tauri-specta)
│       │   ├── dashboard.rs  everything the dashboard shows, in one call
│       │   ├── devices.rs    names, "I know this one", watching, forgetting, open services, alerts
│       │   ├── settings.rs   home Wi-Fi, start with Windows, theme, the Settings panel
│       │   ├── checks.rs     the "Check now" buttons, and opening help pages
│       │   ├── updates.rs    "Check now" and "Update now" for updates, and the release notes
│       │   ├── export.rs     CSV export to Downloads
│       │   └── developer.rs  Developer tools
│       ├── checks/         the background work, one file per kind of check (when to run, what it means)
│       │   ├── devices.rs    the scan: joins, new devices, router impersonation, open services, unusual hours
│       │   ├── router_network.rs  port openings (UPnP) and address handout (DHCP), with their baselines
│       │   ├── dns.rs        this PC's DNS servers and hosts file, and whether the DNS it is set to really answers
│       │   ├── wifi.rs       copies of the home Wi-Fi's name nearby
│       │   ├── health.rs     router and internet response every minute; the weekly summary file
│       │   ├── internet.rs   the optional checks that leave the network: privacy check and speed test
│       │   └── updates.rs    the daily update check, its notification, and installing an update
│       ├── network/        the only code that talks to the network (npm test checks this)
│       │   ├── scan.rs       which network the PC is on, and the ARP sweep (no admin rights)
│       │   ├── probe.rs      pings, open services, DNS servers, hosts file, Wi-Fi radio scan
│       │   ├── upnp.rs       asks the router which ports devices opened (UPnP)
│       │   ├── links.rs      opens the repository, a release or an alert's help page in the web browser
│       │   ├── dhcp.rs       one standard address request, to see who answers
│       │   ├── online.rs     the privacy check: public address, provider, and who answers DNS lookups
│       │   ├── speedtest.rs  the speed test against a nearby Speedtest server
│       │   └── updates.rs    asks GitHub for a newer version and installs it (signature checked)
│       ├── store/          the local database (libSQL), one file per group of tables
│       │   ├── mod.rs        opening it, the schema, small key-value settings
│       │   ├── scans.rs      scans, sightings, address and Wi-Fi signal history
│       │   ├── devices.rs    the device list
│       │   ├── alerts.rs     alerts and their de-duplication
│       │   ├── history.rs    minute-by-minute response, outages, the daily summary
│       │   └── tests.rs      tests of the rules in these files
│       ├── release_notes.rs  reads CHANGELOG.md's entries, and shows a version's notes once after an update
│       ├── notify.rs       Windows notifications, and reporting a change (DNS, hosts file, provider)
│       ├── tray.rs         the tray icon and its menu
│       ├── window.rs       the dashboard window (created on open, destroyed on close)
│       └── debug.rs        the log, Developer tools actions and the --run command line
└── ui/                 the dashboard window
    ├── index.html  public/boot.js (applies the theme before the first paint)
    ├── dev/            your own network's dump for the preview (git ignores this folder)
    ├── tests/          tests of the window's code (npm run test:window)
    └── src/
        ├── main.tsx  App.tsx  style.css (design tokens: brand, status and chart colors)
        ├── sections/       one file per part of the window: simple (the Simple view), advanced (the Advanced view's
        │                   sidebar and pages), alerts, activity, devices, details (the device panel), internet,
        │                   health, wifi, settings, release-notes, developer
        ├── components/     shared pieces: titlebar (the window's own title bar), help (the "?" next to alerts), ui
        │                   (cards, banners, tiles), charts, icons, logo, tip (tooltip)
        └── data/           api.ts (queries over the commands), bindings.ts (generated), lib.ts (types, formatting),
                            presence.ts (when each device was on), days.ts (calendar days and usual hours), status.ts
                            (what needs a look), alert-target.ts (where "What to do" leads),
                            dev-mock.ts + sample-network.ts (the browser preview's made-up network)
```

## Where to start

| You want to | Start in |
|---|---|
| Add or change a check | `checks/`, with the network part in `network/` and a page in `docs/alerts/` |
| Change what the window shows | `ui/src/sections/`, using `npm run vite` |
| Give the window new data | `model.rs` and `commands/`, then `npm run bindings` |
| Keep something new on disk | `store/` (the schema is in `store/mod.rs`) |

## Data

The database is `porchlight.db` in `%LOCALAPPDATA%\io.github.nqble.porchlight\`, next to `debug.log`,
`window.json` (the window's place) and `wifi-week.json` (the last 7 days, for your own scripts). What each table keeps
and for how long is at the top of `src-tauri/src/store/mod.rs`.

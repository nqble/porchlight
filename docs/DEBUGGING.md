# Debugging

## The window in a browser (no Rust build)

`npm run vite`, then open http://localhost:1420. Outside the app the window shows a simulated week
(`ui/src/data/dev-mock.ts`) so the design can be checked in seconds.

- **Which network it shows:** the made-up home in `ui/src/data/sample-network.ts` ("Maple Street"), unless you saved
  your own network as `ui/dev/fixture.json`. To preview with the network your PC is on: in the running app, Developer
  tools → "Save everything the app knows to dump.json" (or `porchlight.exe --run dump`), then copy `dump.json` from the
  data folder to `ui/dev/fixture.json`. Git ignores `ui/dev/`, so your own network never lands in the repository.
- **URL options,** which can be combined:

  | Option | What it does |
  |---|---|
  | `?view=simple` or `advanced` | Which view |
  | `?page=overview`, `devices`, `internet`, `router`, `wifi`, `activity` or `alerts` | The Advanced page |
  | `?theme=light` or `dark` | The theme |
  | `?settings=1` | Opens Settings |
  | `?open=N` | Opens the Nth device's panel (on the Devices page) |
  | `?y=N` | Scrolls N pixels down, for screenshots |
  | `?update=1` | Shows a newer version waiting |
  | `?notes=1` | Opens the release notes, as after an update |

- **The README's screenshots** (`docs/images/`) come from this preview with the made-up home, in light and dark, at 1.5x
  scale. Take them again when the window changes noticeably, never from a real network.

## The app with real data

`npm run dev` runs the real app with the window reloading as you edit. A firewall that only allows the installed
program online will make the online checks fail here; that is expected.

## Developer tools in the app

Open Settings and click the version line at the bottom five times. You can run any check now, simulate alerts (titled
"[Test]", removable in one click), reset what a check has learned, read the log, see what is stored, and save
`dump.json`. "Hide" puts the section away again.

## Command line

While the app runs, `"%LOCALAPPDATA%\Porchlight\porchlight.exe" --run <actions>` hands actions to it without opening
the window, for example `--run scan,router-network`. Several actions are separated by commas. The full list, with what
each does, is `ACTIONS` at the top of `src-tauri/src/debug.rs`: checks (`scan`, `online-check`, `speed-test`,
`wifi-check`, `router-check`, `router-network`, `summary`, `update-check`), simulated alerts (`simulate-…`,
`clear-test-alerts`), resets (`reset-dns`, `reset-wifi`, `reset-online`) and `dump`.

## Log and timings

- `debug.log` in `%LOCALAPPDATA%\io.github.nqble.porchlight\`: scans with timings, every check's result,
  notifications, actions and errors. It is trimmed at 1 MB. A debug report (Developer tools → Copy report) holds the
  last lines of it plus the app's state; it names devices on your network, so look it over before sharing it.
- `PORCHLIGHT_TRACE=1` writes window-opening timings to `%TEMP%\porchlight-trace.log`;
  `PORCHLIGHT_KEEP_WARM_SECS` changes how long a closed window is kept ready. `tools/time-open.ps1` uses both to
  measure how fast the window opens.

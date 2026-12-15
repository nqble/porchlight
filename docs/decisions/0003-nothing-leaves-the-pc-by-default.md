# 0003: Nothing leaves the PC by default

**Context.** A list of every device in someone's home is private. Some useful checks still need the internet: which
public address and DNS servers the internet sees, and the line's speed.

**Decision.** Nothing the app learns is ever sent anywhere. The only default internet traffic is a once-a-minute ping
to time the connection, and a daily update check (decision 0007). Checks that contact a third party (Mullvad's public
check service, a Speedtest server for the speed test) start off and are turned on in Settings, with a sentence saying
who they contact. Only `src-tauri/src/network/` talks to the network; `tools/check-privacy.mjs` (part of `npm test`) enforces it, and PRIVACY.md lists every request.

**Consequences.** New users see fewer checks until they turn them on. The speed test is built in (it talks to the
Speedtest servers itself) rather than Ookla's Speedtest CLI: that program isn't Porchlight's to ship, and it sends every
result to Ookla, while Porchlight keeps its own results. Ookla doesn't officially support this use of the servers, so
the test may need changes if they do.

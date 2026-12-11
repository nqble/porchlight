# 0007: Updates are checked once a day and installed only on a click

**Context.** Porchlight is a security tool, so fixes need to reach people. Decision 0003 keeps everything that contacts
someone off by default, but an update check is different: it asks the project's own GitHub releases for a public file
and sends nothing about the home network. An app that never learns about fixes is the bigger risk.

**Decision.** "Check for updates once a day" starts **on** (Settings → Updates turns it off). The check reads
`latest.json` from the newest published release; a newer version shows "Update available" in the window and one
notification. Installing always waits for the user's click on "Update now", and every download must carry a signature
from the project's update key (docs/RELEASING.md), or it is refused.

**Consequences.** GitHub sees one request a day from each running copy (its address, like any website visit). Nothing
changes on the PC without the user's click. Losing the update key would strand installed copies, so the maintainer keeps
it backed up.

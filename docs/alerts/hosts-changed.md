# The Windows hosts file changed

**In the app:** "New lines in the Windows hosts file…" or "Lines were removed from the Windows hosts file".

## What it means

The hosts file is a small text file that Windows reads before it asks DNS. Each line sends one website name to a fixed
address. A line such as `203.0.113.9 mybank.example` would send this PC to that address whenever you open
`mybank.example`, whatever your DNS says. Programs use the file for good reasons, and malware uses it to redirect
websites or to block security updates.

## Why it happens

1. **A program you use added lines.** Docker, some VPNs and developer tools do this.
2. **An ad blocker or privacy tool added a block list.** Those lines start with `0.0.0.0` or `127.0.0.1`, which lead
   nowhere, so the site is blocked and not redirected.
3. **You or someone else edited it.**
4. **Malware added lines.** The signs: names of banks, email, Windows Update or antivirus sites.

Lines being **removed** is usually a program tidying up after itself.

## How to read the lines

| A line starting with | Does this | Worry? |
|---|---|---|
| `0.0.0.0` or `127.0.0.1` | Blocks the site | Only if it blocks an update or antivirus site |
| An address on your own network (`192.168.…`, `10.…`) | Points to a device at home | Rarely |
| Any other address | Sends the site somewhere else | Yes, unless you know why |

## What to do

1. **Read the new lines in the alert.** Do you know the program or the site names?
2. **If you do,** press **Got it**.
3. **If you don't, open the file.** Search for Notepad in the Start menu, right-click it, choose **Run as administrator**,
   then open `C:\Windows\System32\drivers\etc\hosts` (set the file type to "All files").
4. **Switch the line off** by typing `#` at its start, and save. That keeps the line, so you can undo it.
5. **If it was an important site** (a bank, email, Windows Update), run a full scan with Windows Security. Then change
   that site's password from another device.
6. **If the line comes back,** a program is adding it again. Uninstall what you don't recognize in Settings → Apps.

## How Porchlight decides

After each scan it compares the file with the last time. Comments and blank lines don't count, and
neither does undoing a change within a day. It only reads the file and
never changes it.

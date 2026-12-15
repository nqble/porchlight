# The last scan didn't work

**In the app:** "The last scan didn't work", followed by the reason.

## What it means

Porchlight couldn't look at your network this time, so the devices you see are from the last scan that worked. New devices
and changes are not noticed until a scan works again. It tries again by itself at the next scan.

## Why it happens

| The reason shown | What it means |
|---|---|
| **No network connection with a router was found** | This PC had no network at that moment: the cable was out, Wi-Fi was off, or it had just started or woken up |
| **Windows (WMI): …** | Windows didn't answer Porchlight's question about your network. Usually passes by itself. |
| Anything else | Something in the scan failed; the text says what |

## What to do

1. **Press Scan now.** Right after starting or waking the PC, that is often all it takes.
2. **Does this PC have internet?** If not, fix that first: check the cable or the Wi-Fi.
3. **Do you use a VPN?** Turn it off and scan once. Some VPNs have a setting that blocks your own network, often called
   "local network access" or "allow LAN". Turn on access to the local network.
4. **Do you use a firewall program?** Allow Porchlight in it.
5. **Restart the PC** if it keeps failing with a Windows (WMI) message.
6. **Still failing?** [Report it](https://github.com/nqble/porchlight/issues) with the reason shown in the app. Leave out
   device names and addresses. [DEBUGGING.md](../DEBUGGING.md) says where the log is.

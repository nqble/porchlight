# Your router's identity changed

**In the app:** "Your router's hardware address changed from … to …".

## What it means

Porchlight remembers your router's hardware address, a kind of serial number. The device now answering at the router's
address has a different one. Either the router really is another one, or something has taken its place. All your internet
traffic goes through whatever sits there.

## Why it happens

1. **You have a new router,** or your provider replaced it.
2. **You added a mesh system or a second router,** which now sits between you and the old one.
3. **This PC is on another network** that happens to use the same router address. Many networks use `192.168.1.1`.
4. **A repair or a reset** at the router changed it. This is uncommon.
5. **A device is impersonating the router.**

## What to do

1. **Did the router change, or are you somewhere else?** Then press **Got it**. Porchlight has already learned the new
   one.
2. **Nothing changed? Compare with the sticker on the router.** It usually lists a "MAC address". The last few characters
   can differ, because a router has several, but the first six should match the new address in the alert.
3. **They don't match?** Restart the router, wait two minutes, then press **Scan now**.
4. **Still different?** Treat it as [Something is pretending to be your router](router-spoof.md) and follow those steps.

## How Porchlight decides

It compares the router's hardware address with the one from the scan before, as long as the router's network address is
the same. It alerts once, then takes the new one as normal.

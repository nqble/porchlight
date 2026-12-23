# Your internet provider looks different

**In the app:** "Your internet now reaches the world through … instead of …".

## What it means

Every website sees the address your traffic comes from, and each address belongs to a company, normally your internet
provider. That company is now a different one, so your traffic is leaving through somewhere else.

## Why it happens

1. **A VPN is on.** By far the most common reason. The new name is the VPN's, or the hosting company it rents servers
   from, so it may be a name you have never seen.
2. **You changed provider,** or this PC is using a phone's hotspot or another network.
3. **Your provider changed its name,** merged, or uses addresses registered to a partner.
4. **Your router switched to a backup connection,** such as mobile internet.
5. **A program set up a tunnel or proxy without asking.** Rare, and the case worth catching.

## What to do

1. **Is a VPN on?** Check its icon near the clock. If so, press **Got it**. You will get this alert again when it turns
   off, because the provider changes back.
2. **No VPN?** Look in Settings → Network & internet → VPN, and in the same place under Proxy. Nothing should be
   connected or switched on there that you didn't set up.
3. **Search the web for the new company's name.** If it is a partner or the new name of your provider, you are fine.
4. **Check from your phone on the same Wi-Fi:** search for "what is my IP". If the phone shows the same company, the
   change is at your router or provider; ask the provider. If it shows your normal provider, something on this PC is
   rerouting its traffic.
5. **In that last case,** look for programs you don't know in Settings → Apps → Installed apps, and run a full scan with
   Windows Security.

## When you can ignore it

Whenever you turned a VPN on or off around that time.

## How Porchlight decides

This is part of the privacy check, which is off until you turn it on in Settings. Every 6 hours (an hour
later if it failed) it asks a public test service which address and company it sees. Only a different **company** alerts,
and changing back within a day doesn't. A new address from the same provider is
normal, and is just listed under "Earlier addresses".

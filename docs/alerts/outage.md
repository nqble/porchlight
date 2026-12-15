# Internet down, or the router didn't answer

**In the app:** "Internet down" or "Router didn't answer" under Outages this week.

## What it means

Once a minute Porchlight checks two things: does your router answer, and does the internet answer? This list shows when
one of them didn't. It is not a security warning.

| In the list | What failed | Where to look |
|---|---|---|
| **Internet down** | The router answered, the internet didn't | Your provider, or the cable to the router |
| **Router didn't answer** | This PC couldn't reach the router either | The router, its power, or this PC's cable or Wi-Fi |

## What to do

**It is happening now**

1. Does your phone have internet on the same Wi-Fi? If it does, the problem is this PC: unplug its network cable and plug
   it in again, or turn its Wi-Fi off and on.
2. If nothing works, unplug the router (and the modem, if it is separate), wait 30 seconds and plug it in. Give it five
   minutes.
3. Still down? Look at your provider's outage page on mobile data, or call them.

**It keeps happening**

- **At the same time each day?** The router may restart itself on a schedule, or the line is overloaded then.
- **"Router didn't answer" on a PC with Wi-Fi** usually means a weak signal. Look at the Wi-Fi page, and try a cable.
- **"Internet down" while the router is fine** is a matter for your provider. The times and lengths in the list are useful
  when you call.

## When the internet is "up" but websites don't load

If Porchlight shows no outage and pages still don't open, or only after several seconds, the cause is often DNS: your
connection works, but the server that finds websites doesn't answer. See
[If websites stop loading after a change](dns-changed.md#if-websites-stop-loading-after-a-change).

## Good to know

- **A VPN can hide the router.** With some VPNs the router doesn't answer this PC while the internet does. That isn't
  counted as an outage.
- A single missed check doesn't count. Two in a row do.
- Nothing is recorded while this PC is off or asleep.

## How Porchlight decides

It sends one ping to the router and one to `1.1.1.1`, or to `8.8.8.8` if the first doesn't answer. If most checks in an
outage also missed the router, it is listed as "Router didn't answer".

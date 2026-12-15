# Another device is handing out network addresses

**In the app:** "… answered a request for a network address, as only your router should".

## What it means

A device that joins your network asks "which address can I use?". Your router should be the only one to answer. With the
address, the answer also says where to send internet traffic and which DNS to use. So any other device that answers can
quietly put itself in the middle.

Even when it is an accident, two devices handing out addresses cause trouble: devices that lose their connection for no
clear reason, or that can't find each other.

## Why it happens

1. **A second router is plugged into the first.** An old router used as an extender, or a mesh system in "router mode",
   is the usual reason.
2. **You run something that does this on purpose,** such as a Pi-hole or a NAS.
3. **A computer is sharing its connection,** or runs virtual machines that reach into your network.
4. **A device is trying to take over traffic.**

## What to do

1. **See which device it is.** Its name and address are in the alert and on the Router page.
2. **Did you set it up for this?** On the Router page, press **… is mine**. Porchlight won't alert about it again.
3. **Is it a second router or a mesh unit?** In its settings, switch it to **access point** or **bridge** mode. It then
   keeps giving you Wi-Fi, and only the main router hands out addresses.
4. **Is it a computer?** Turn off Mobile hotspot and internet connection sharing on it.
5. **You don't know it?** Unplug it or turn it off. If you can't find it,
   [change the Wi-Fi password](README.md#two-things-several-pages-ask-you-to-do).
6. **Afterwards, restart your devices** so they ask again and get an answer from the router.

## How Porchlight decides

About once an hour it sends one ordinary address request and notes who answers, without taking the address. After each
scan it also looks at who gave this PC its own address. Some networks don't let the answers through, and the Router page
then says it couldn't tell.

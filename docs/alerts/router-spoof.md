# Something is pretending to be your router

**In the app:** "The device at … answers with your router's hardware address".

## What it means

Every device on a network has a hardware address, and no two should be the same. Another network address is answering
with your **router's**. Attackers do this on purpose, to make devices send their traffic through them first. The trick is
called ARP spoofing. It needs someone, or an infected device, already on your network.

Most websites and apps encrypt what they send, so passwords are not simply readable. The attacker can still see which
sites you visit, block traffic, or send you to fake pages.

## Why it happens

1. **Your router has a second address.** Some routers answer on more than one address, for example for a guest network.
   If the alert came right after you changed the router's settings, this is likely.
2. **A Wi-Fi extender or mesh unit** answers on behalf of others. Some do.
3. **A network tool someone at home is using** to block or watch devices. Several "kick people off the Wi-Fi" apps work
   exactly this way.
4. **An attack,** by someone who has your Wi-Fi password or through an infected device.

## What to do

Until you know the reason, don't sign in to your bank or email on this network. Use mobile data.

1. **Look up the address from the alert** on the Devices page. Is it a device you know?
2. **Ask at home** whether anyone runs an app that blocks or watches devices. If so, have them stop it, then press
   **Scan now**.
3. **Unplug or turn off the devices you don't recognize,** one at a time, and scan after each. When the problem stops,
   you have found the device.
4. **Restart the router.**
5. **Change the Wi-Fi password** ([how](README.md#two-things-several-pages-ask-you-to-do)), and the router's admin
   password as well.
6. **Update or reset the device that caused it** before you let it back on.

## When you can ignore it

When you have confirmed that the second address is your own router or extender.

## How Porchlight decides

In each scan every device gives its network address and hardware address. The alert comes when an address other than the
router's shows the router's hardware address.

Related: [Your router's identity changed](router-changed.md)

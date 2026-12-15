# A copy of your Wi-Fi is nearby

**In the app:** "A Wi-Fi network named … (like yours) is being broadcast by a device that isn't your router", or "An open
network (no password) named …, like yours, is nearby".

## What it means

This PC hears a Wi-Fi network with **your network's name** that doesn't come from your router. Anyone can give a network
any name. Phones and laptops join known names by themselves, so a copy can trick them into connecting. Whoever runs it can
then watch their traffic or show a fake sign-in page.

An **open** copy, without a password, is the more serious of the two. No one sets that up by accident with your exact
name, apart from a router that was just reset.

## Why it happens

1. **You added an extender, a mesh unit or a second router** that uses the same name. This is the usual reason.
2. **Your router was replaced or reset,** or got an extra Wi-Fi band.
3. **A neighbor has the same name.** Likely if yours is a standard one, such as the provider's name.
4. **Someone set up a copy on purpose.**

## What to do

1. **Did you add or replace something recently?** Then press **Got it**. If the alerts about your own extender keep
   coming, give it a slightly different name, such as your name with `-EXT` at the end.
2. **Turn off your own router and extenders for a minute** and look at the Wi-Fi list on your phone. If your name is still
   there, it comes from someone else.
3. **Until you know, don't type your Wi-Fi password anywhere new.** Your own router never asks for it again on a web page.
   A page that does is the trap.
4. **Change your network's name and password** to something only you use. Then have every device "forget" the old name,
   so it can't join the copy.
5. **If an open copy keeps coming back,** tell your internet provider. In an apartment building, tell the building's
   management too.

## When you can ignore it

When the copy is your own extender, or a neighbor whose network simply has the same standard name.

## How Porchlight decides

With each scan it reads Windows' list of Wi-Fi networks in range. It only listens and never connects. In the first few
scans it learns which transmitters belong to your Wi-Fi, and it accepts new ones from the same maker and series as the
ones it knows. It needs Wi-Fi to be turned on in this PC, and only hears what is in range of it.

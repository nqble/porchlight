# A device opened a port on your router

**In the app:** "… asked your router to open … port … to the internet".

## What it means

Your router normally blocks everything from the internet that nobody at home asked for. A device has asked it to open one
door (a "port") through which the internet can reach that device. The feature that allows this without a password is
called UPnP.

An open port is only as safe as the device behind it. A game console copes well. A cheap camera or an old media server
can be found by strangers within hours.

## Why it happens

1. **A game console or PC game,** so that others can join you.
2. **Video calls, file sharing or a media server** you want to reach from outside.
3. **A camera, doorbell or smart gadget** that makes itself reachable. Often you don't need this.
4. **Malware,** which opens a door so it can be controlled from outside.

## What to do

1. **Do you know the device and the reason?** For example, a console while someone was playing. Press **Got it**.
2. **Look at the name it gave.** If it named the port, the name is in the alert and often says which app it was.
3. **Not needed? Turn the feature off in that device or app.** Look for "UPnP", "remote access" or "port forwarding".
4. **To stop all devices at once,** [sign in to your router](README.md#two-things-several-pages-ask-you-to-do) and turn
   off UPnP. Games and calls nearly always still work; some consoles will report a "strict" connection type.
5. **Don't recognize the device?** Turn it off, and follow [A new device joined](new-device.md).
6. **If it was this PC and you don't know the app,** run a full scan with Windows Security.

The Router page lists everything that is open now. Many of these doors close when the app stops or the router restarts.

## How Porchlight decides

After each scan it asks the router which ports devices have opened. The first answer is learned as normal, and after that
every new one alerts once. If UPnP is off in the router, devices can't do this and there is nothing to list. Ports you
opened by hand in the router's settings may not be shown.

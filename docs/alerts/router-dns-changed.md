# Your router changed the DNS it gives devices

**In the app:** "Your router now tells devices to look up websites through … instead of …".

## What it means

When a phone, TV or computer joins your network, the router tells it which DNS server to ask for website addresses. The
router is now giving out a different one, so this affects **every device in your home**, not just this PC.

Attackers who get into a router change exactly this setting. With it they can send the whole home to fake websites, and
nothing looks different on the devices themselves.

## Why it happens

1. **You or someone at home changed it,** for example to a Pi-hole or a filtering service.
2. **Your provider changed it,** often together with a router update.
3. **The router was reset** and went back to its standard setting.
4. **Someone got into the router,** usually because it still had its standard admin password.

## What to do

1. **Did someone at home change it?** Then press **Got it**.
2. **Search the web for the new address** together with "DNS". Your provider's own servers and the well-known services are
   easy to recognize.
3. **Don't recognize it? Sign in to the router** ([how](README.md#two-things-several-pages-ask-you-to-do)) and find the
   DNS setting, usually under Internet, WAN, LAN or DHCP. Set it to automatic, or to a service you choose.
4. **Change the router's admin password.** This is a different password from the Wi-Fi one.
5. **Turn off remote management** (also called remote access or WAN access), and install any router update.
6. **Restart your devices** so they pick up the right setting.
7. **If the setting changes back,** reset the router to factory settings and set it up again, or ask your provider for
   help.

## How Porchlight decides

About once an hour it asks the network for an address, as a new device would, and reads which DNS servers the router
offers. It never takes the address. The same servers in another order don't count as a change.

Related: [This PC's DNS settings changed](dns-changed.md)

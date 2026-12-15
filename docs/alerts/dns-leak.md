# Some website lookups skip your DNS

**In the app:** "Some website lookups skip Quad9" (or Cloudflare, Google, OpenDNS: whichever this PC is set to).

## What it means

Before your PC can open a website, it asks a DNS server for the site's address. Windows lets you choose which one. This
PC is set to one DNS service, but Porchlight saw another one answer.

The other service can see which websites this PC looks up. If you chose your DNS for privacy, or because it blocks
harmful sites, the lookups that skip it don't get that protection. It does **not** by itself mean you were hacked, and
the pages you open are still encrypted.

## Why it happens

Most likely first:

1. **A VPN is on.** Most VPNs answer lookups themselves. That is normal and safe if you trust the VPN.
2. **A security, ad-blocking or parental-control app** answers lookups so it can filter them.
3. **Windows has a second DNS setting, for IPv6.** If you only changed the IPv4 one, the router can still hand this PC
   its provider's DNS over IPv6, and Windows uses both.
4. **Your router or provider catches ordinary lookups** and answers them itself, whatever this PC is set to. This only
   works on unencrypted lookups.
5. **Something changed it without you.** Rare, but malware does this to send you to fake websites.

## What to do

1. **Do you use a VPN?** Turn it off, then press **Check now** on the Internet page. If the warning goes away, the VPN
   was the reason, and you can ignore this while it is on.
2. **Look at who answered** on the Internet page. Your own provider's name points to reasons 3 and 4. A VPN's or an
   app's name points to 1 and 2. The name of a hosting company is usually a VPN too.
3. **Set the DNS for IPv6 as well.** Settings → Network & internet → Ethernet (or your Wi-Fi) → DNS server assignment →
   Edit → Manual. Turn on both IPv4 and IPv6 and fill in your service's addresses for each; its website lists them.
4. **Turn on encrypted lookups** in the same window: set **DNS over HTTPS** to **On (automatic template)**. The router
   and provider can then no longer answer in its place.
5. **Press Check now again.**
6. **Still there, and you use no VPN or filtering app?** Run a full scan with Windows Security, and check that the
   DNS addresses in step 3 are still the ones you typed.

## When you can ignore it

While a VPN or a filtering app you installed yourself is on.

## How Porchlight decides

This is part of the privacy check, which is off until you turn it on in Settings. It looks up a made-up name through
Windows and asks a public test service who answered. It then compares that with the DNS this PC is set to.

- It only warns for services whose answers it can recognize: **Quad9, Cloudflare, Google and OpenDNS**. With your
  router, your provider, a VPN's DNS or any other service, it just shows who answered.
- It tests Windows' lookups. A browser with its own "secure DNS" setting can use a different service, and Porchlight
  can't see that.

Related: [This PC's DNS settings changed](dns-changed.md)

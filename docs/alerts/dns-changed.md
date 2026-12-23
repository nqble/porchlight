# This PC's DNS settings changed

**In the app:** "This PC now looks up websites through … instead of …".

## What it means

DNS turns website names into addresses. Windows has a setting for which DNS server this PC asks, and that setting is
different from before. Whoever runs your DNS can see which sites you look up, and a dishonest one can send you to a fake
copy of a site. That is why a change is worth a look.

## Why it happens

1. **You changed it,** for example to a service that blocks harmful sites.
2. **A VPN came on.** VPNs add their own DNS, often an address starting with `10.`. It changes back when the VPN stops,
   and you may get this alert a second time.
3. **A security or ad-blocking app** set its own.
4. **You joined another network,** or the router now gives out a different DNS.
5. **Malware changed it.** Rare, but this is the case the alert exists for.

## What to do

1. **Did you just change it, or turn on a VPN?** Then press **Got it**. You are done.
2. **Look at the new address in the alert.** Porchlight names the ones it knows, such as your router, Quad9, Cloudflare
   and Google. For any other, search the web for the address together with the word "DNS".
3. **Don't recognize it? Put it back.** Settings → Network & internet → Ethernet (or your Wi-Fi) → DNS server
   assignment → Edit. Choose **Automatic (DHCP)** to use your router's, or type the one you want.
4. **Then run a full scan** with Windows Security, and look through Settings → Apps → Installed apps for anything you
   didn't install.
5. **If it changes back by itself,** a program on this PC is doing it. Until you have found it, sign in to your bank and
   email from another device.

## If websites stop loading after a change

The new DNS server may not be answering. Choose **Automatic (DHCP)** in step 3. If that fixes it, the problem was the
DNS service and not your connection.

## How Porchlight decides

After each scan it reads the DNS servers of every connection that has a router. A change must be there in two scans in a
row, so a VPN that connects for a minute doesn't alert. Changing back within a day doesn't alert either; any other change does.
It reads the IPv4 setting only.

Related: [Some website lookups skip your DNS](dns-leak.md) ·
[Your router changed the DNS it gives devices](router-dns-changed.md)

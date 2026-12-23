# What each alert means

The **?** next to an alert in [Porchlight](../../README.md) opens its page here. Each page says what you are seeing, why it happens (the
harmless reasons first), what to do, and how Porchlight decided.

| In the app | Page | How worried to be |
|---|---|---|
| Something is pretending to be your router | [router-spoof](router-spoof.md) | Act now |
| Another device is handing out network addresses | [dhcp-rogue](dhcp-rogue.md) | Act now, unless you set it up |
| Your router changed the DNS it gives devices | [router-dns-changed](router-dns-changed.md) | Act now, unless you changed it |
| A device has a risky service open | [risky-ports](risky-ports.md) | Fix it this week |
| Your router's identity changed | [router-changed](router-changed.md) | Fine with a new router, otherwise act now |
| A copy of your Wi-Fi is nearby | [rogue-wifi](rogue-wifi.md) | Check it |
| New lines in the Windows hosts file | [hosts-changed](hosts-changed.md) | Check it |
| A device opened a port on your router | [port-opened](port-opened.md) | Check it |
| This PC's DNS settings changed | [dns-changed](dns-changed.md) | Usually a VPN, or you |
| Some website lookups skip your DNS | [dns-leak](dns-leak.md) | Usually a VPN, or a setting |
| Your internet provider looks different | [isp-changed](isp-changed.md) | Usually a VPN |
| A new device joined | [new-device](new-device.md) | Usually someone you know |
| A device joined at an unusual time | [unusual-time](unusual-time.md) | Usually harmless |
| Internet down, or the router didn't answer | [outage](outage.md) | Not a security problem |
| The last scan didn't work | [scan-failed](scan-failed.md) | Not a security problem |

## Good to know about every alert

- **Porchlight watches and warns; it changes nothing.** It can't block a device or change a setting on your router.
- **Each check first learns what is normal** on your network, then alerts when that changes
  ([why](../decisions/0005-learn-first-then-alert.md)). Something already wrong on the first day is learned as normal.
- **The same alert comes at most once a day.** A different change on the same day alerts again; undoing one (a VPN turned
  off) doesn't.
- **Got it** hides an alert. It stays in the Advanced view under Alerts, "Last 30 days".
- **Two or three alerts at once often share one cause.** Turning on a VPN can change your DNS, your provider and who
  answers your lookups within minutes.

## Two things several pages ask you to do

**Sign in to your router.** Type the router's address (Porchlight shows it on the Router page) into a web browser. The
admin password is often on a sticker on the router; many providers use a phone app instead.

**Change the Wi-Fi password.** It is in the router's settings or your provider's app, under Wi-Fi or Wireless. Choose
WPA2 or WPA3 security and a long password you use nowhere else. Every device is signed out, and only the ones you give
the new password to come back.

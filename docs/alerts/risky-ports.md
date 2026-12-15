# A device has a risky service open

**In the app:** "… has Telnet remote login open" (or FTP file sharing, or Android debugging).

## What it means

A device on your network accepts connections through an old or unprotected service. Anyone on your network can try to use
it, including an infected device or a guest. Nobody has broken in as far as Porchlight knows; it found an unlocked door,
not a burglar.

| Service | Port | Why it is risky | Often found on |
|---|---|---|---|
| **Telnet** | 23, 2323 | Remote control without encryption, often with a standard password. It is the usual way malware takes over gadgets. | Cameras, older routers, cheap smart devices |
| **FTP** | 21 | File sharing that sends passwords readable to others | Network drives, printers, cameras |
| **Android debugging (ADB)** | 5555 | Lets others install apps and control the device, in many cases without a password | TV boxes, streaming sticks, projectors, Android devices in developer mode |

It is most serious when the device can also be reached from the internet. Check that nothing is listed for it under
[ports opened by devices](port-opened.md) on the Router page.

## What to do

**Android debugging (ADB)**

1. On the device, open **Settings → Developer options**. On TVs it is often under Device Preferences or System.
2. Turn off **USB debugging**, **Wireless debugging** and **ADB over network**, whichever it has. Then turn Developer
   options off.
3. Restart the device. Some cheap TV boxes switch it on again by themselves or don't have the setting. See "If you
   can't turn it off".

**Telnet**

1. Update the device in its app or on its settings page. Many makers removed Telnet in an update.
2. Look in its settings for Telnet or "remote management" and turn it off.
3. Change its standard password, whether or not you could turn Telnet off.

**FTP**

1. Open the settings page of the device, usually a network drive, printer or camera, and turn FTP off.
2. If you need it, choose **SFTP** or **FTPS** if the device offers them, and set a strong password.

**Then check again:** click the device in Porchlight and press **Check now** under "Open services".

## If you can't turn it off

- Move the device to your router's **guest Wi-Fi**. It keeps its internet, and can't reach your other devices.
- If it gets no more updates, plan to replace it. Many cheap TV boxes leave the factory this way, and some with malware
  already on them.

## When you can ignore it

When you opened it on purpose, for example because you develop Android apps on that device. Turn it off when you finish.

## How Porchlight decides

It checks new devices right away and every device about once a week, by trying to connect to a short list of well-known
ports. It doesn't sign in or try passwords. That is why it can tell that a service is open, but not whether it has a good
password.

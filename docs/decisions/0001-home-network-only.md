# 0001: Porchlight is about the home network, not the PC

**Context.** A security app can easily grow into everything: antivirus status, Windows updates, firewall settings,
startup programs. Windows already shows most of that, and other tools do it better.

**Decision.** Porchlight looks at the home network the PC is connected to: the devices on it, the router, the Wi-Fi
around it and the internet line. The only things it checks on the PC itself are the ones that decide where the PC's
network traffic goes (its DNS servers and its hosts file).

**Consequences.** A small, focused app that is easy to explain. Requests for PC checks are out of scope.

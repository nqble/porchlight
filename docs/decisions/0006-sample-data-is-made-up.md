# 0006: Sample data is made up; your own network stays out of the repository

**Context.** The browser preview and the tests need devices, addresses and Wi-Fi names. Copying them from a real network
is easy and leaks that home's details (device names, hardware addresses, the Wi-Fi name) into a public repository.

**Decision.** The app always shows the network the PC is connected to, learned at run time; nothing about a particular
home is built in. Sample data (`ui/src/data/sample-network.ts`, test fixtures) is invented: real maker prefixes so the
maker column works, made-up everything else, and addresses from the documentation ranges where they leave the home
network (203.0.113.0/24). A developer's own network can be used for the preview through `ui/dev/`, which git ignores.

**Consequences.** Contributors must not paste logs, dumps or screenshots of their own network into the repository or
issues without removing private details first (CONTRIBUTING.md says so).

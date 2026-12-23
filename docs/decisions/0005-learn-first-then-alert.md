# 0005: Every check learns what is normal before it alerts

**Context.** Every home network is different: one has UPnP on and twenty smart plugs, another a Pi-hole handing out
addresses. A check that alerts on everything unusual on the first day teaches people to ignore alerts.

**Decision.** Each check first records what it finds as the baseline (the router's identity, the open ports, the DNS
servers, the access points of the home Wi-Fi) and alerts only on a change after that. Alerts are de-duplicated (one
per problem a day; undoing a change within a day is quiet, a different change is not), and where a "change" can be legitimate, the user can say so ("That's mine", "… is mine").

**Consequences.** Something already wrong on the first day is learned as normal; the Overview shows what each check
learned, so a careful user can look once. Alerts stay rare enough to be read.

# 0004: The window exists only while it is open

**Context.** A web view costs tens of megabytes of memory. A tray app that is open all day should cost almost nothing.

**Decision.** The dashboard window is created when opened and destroyed 10 minutes after it is closed (kept briefly so
reopening is instant). Between looks the app is a tray icon and a sleeping loop; it gives unused memory back to
Windows after each scan.

**Consequences.** Opening the window after a long time takes a moment longer. Nothing in the window may hold state
that must survive closing it; that state lives in the Rust side or the database.

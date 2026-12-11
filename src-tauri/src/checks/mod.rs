//! The app's background work, one file per kind of check. Each check learns what is normal for the home network
//! the PC is connected to, saves what it finds (`store.rs`) and raises an alert when something changes.
//! The code that talks to the network itself is in `network/`.

pub(crate) mod devices;
pub(crate) mod dns;
pub(crate) mod health;
pub(crate) mod internet;
pub(crate) mod router_network;
pub(crate) mod updates;
pub(crate) mod wifi;

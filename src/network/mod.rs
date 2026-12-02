//! Réseau : client D-Bus de NetworkManager et logique du contrôleur, sans interface graphique
//! (port de `libs/opela/network` et de `apps/settings/src/network_controller` C++).
//!
//! ```ignore
//! let client = NetworkClient::start(|state: Snapshot| {
//!     // Sur le fil de travail : revenir sur le fil de l'interface.
//!     slint::invoke_from_event_loop(move || { /* afficher `state` */ }).ok();
//! });
//! client.connect_wifi(&network.key);
//! ```
//!
//! Organisation : [`model`] (valeurs D-Bus, erreurs, trait [`NetworkBus`], actions), [`dbus`]
//! (zbus), [`ip`] (formulaire IPv4/IPv6), [`state`] (instantané affiché), [`controller`] (logique,
//! testable avec un faux NetworkManager) et [`client`] (fil de travail).

mod client;
mod controller;
mod dbus;
pub mod ip;
pub mod model;
pub mod state;

#[cfg(test)]
mod tests;

pub use client::{NetworkClient, Snapshot};
pub use controller::Core;
pub use dbus::SystemBus;
pub use ip::{IpFamilyForm, IpForm};
pub use model::{Action, NetworkBus, NmError, NmResult, Signal, Value};
pub use state::{
    Choice, Connectivity, EapMethod, EthernetItem, EthernetState, Fact, LinkState, NetworkState, Prompt,
    PromptInput, PromptKind, SavedItem, Security, VpnItem, WifiItem,
};

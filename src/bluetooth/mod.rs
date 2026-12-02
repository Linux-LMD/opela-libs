//! Bluetooth : client BlueZ, agent d'appairage et logique de la page Bluetooth, sans interface
//! graphique (port de `libs/opela/agents`, `libs/opela/config/bluetooth` et du contrôleur des
//! Paramètres).
//!
//! Utilisation :
//! ```ignore
//! let client = opela::bluetooth::BluetoothClient::start();
//! let updates = client.subscribe(); // Receiver<Arc<State>>
//! std::thread::spawn(move || {
//!     for state in updates {
//!         slint::invoke_from_event_loop(move || { /* appliquer `state` à la fenêtre */ }).ok();
//!     }
//! });
//! client.pair("/org/bluez/hci0/dev_AA_BB_CC_DD_EE_FF");
//! ```
//!
//! Organisation :
//! - [`BluetoothClient`] : poignée clonable, commandes et abonnements ;
//! - [`Controller`] : machine à états (testable avec un faux [`Backend`]) ;
//! - [`AgentCore`] : demandes d'appairage en attente de réponse ;
//! - [`KeyedList`] : différences incrémentales pour les modèles de liste de l'interface ;
//! - [`power`] : batteries des périphériques vues par le noyau.

pub mod agent;
mod client;
pub mod controller;
mod dbus;
pub mod list;
pub mod power;
pub mod types;

pub use agent::{AgentCore, AgentEvent, Capability};
pub use client::BluetoothClient;
pub use controller::{
    Backend, Command, Controller, DeviceEntry, Msg, Operation, Request, RequestKind, State,
};
pub use dbus::{ZbusBackend, AGENT_PATH};
pub use list::{Change, Keyed, KeyedList};
pub use types::{Adapter, BusError, Device};

#[cfg(test)]
mod live_tests {
    use super::*;
    use std::sync::mpsc;
    use std::sync::Arc;

    /// Lecture seule sur le bus système réel (BlueZ ou simulateur `scripts/bluetooth/sim.py`) :
    /// `cargo test -p opela -- --ignored live_`. N'enregistre pas l'agent et ne modifie rien.
    #[test]
    #[ignore = "nécessite BlueZ sur le bus système"]
    fn live_lists_adapters_and_devices() {
        let (tx, _rx) = mpsc::channel();
        let agent = Arc::new(AgentCore::new(|_| {}));
        let mut backend = ZbusBackend::connect(tx, agent);
        let adapters = backend.adapters().expect("BlueZ répond");
        println!("adaptateurs : {adapters:#?}");
        let devices = backend.devices().expect("BlueZ répond");
        println!("appareils : {devices:#?}");
        assert!(!adapters.is_empty(), "aucun adaptateur Bluetooth");
    }
}

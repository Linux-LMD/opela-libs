//! Logique de la page Bluetooth, sans D-Bus ni interface : port de `BluetoothController`.
//!
//! Le [`Controller`] est une machine à états synchrone. Il reçoit des [`Msg`] (commandes de
//! l'utilisateur, événements de l'agent, signaux de BlueZ, fin d'opérations), parle à BlueZ par le
//! trait [`Backend`] et expose un instantané [`State`]. Le fil de travail de
//! [`crate::bluetooth::BluetoothClient`] le fait tourner ; les tests le pilotent avec un faux
//! `Backend`.

use std::collections::{HashMap, HashSet};
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::agent::{AgentCore, AgentEvent};
use super::list::Keyed;
use super::types::{Adapter, BusError, Device, ERROR_AUTHENTICATION_CANCELED, ERROR_IN_PROGRESS};

/// BlueZ signale chaque variation de signal : les actualisations sont regroupées.
pub const REFRESH_DELAY: Duration = Duration::from_millis(250);
/// Durée de visibilité demandée à BlueZ.
const DISCOVERABLE_TIMEOUT_SECONDS: u32 = 180;

/// Appel de BlueZ long (il attend l'utilisateur) : le résultat revient par [`Msg::OperationFinished`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Pair,
    Connect,
    Disconnect,
}

impl Operation {
    /// Nom de la méthode `org.bluez.Device1`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pair => "Pair",
            Self::Connect => "Connect",
            Self::Disconnect => "Disconnect",
        }
    }
}

/// Accès à BlueZ. Les appels sont bloquants, sauf [`Backend::start_operation`].
pub trait Backend: Send {
    fn adapters(&mut self) -> Result<Vec<Adapter>, BusError>;
    fn devices(&mut self) -> Result<Vec<Device>, BusError>;
    /// Déclare l'agent d'appairage à BlueZ et en fait l'agent par défaut.
    fn register_agent(&mut self) -> Result<(), BusError>;
    fn set_powered(&mut self, adapter: &str, powered: bool) -> Result<(), BusError>;
    /// `timeout_seconds` : durée de visibilité, 0 = sans limite.
    fn set_discoverable(
        &mut self,
        adapter: &str,
        discoverable: bool,
        timeout_seconds: u32,
    ) -> Result<(), BusError>;
    fn start_discovery(&mut self, adapter: &str) -> Result<(), BusError>;
    fn stop_discovery(&mut self, adapter: &str) -> Result<(), BusError>;
    /// Lance l'opération sans attendre : la fin est signalée par [`Msg::OperationFinished`].
    fn start_operation(&mut self, device: &str, operation: Operation);
    fn cancel_pairing(&mut self, device: &str) -> Result<(), BusError>;
    /// Un appareil de confiance se reconnecte sans redemander d'autorisation.
    fn set_trusted(&mut self, device: &str, trusted: bool) -> Result<(), BusError>;
    /// Oublie l'appareil et son appairage.
    fn remove_device(&mut self, adapter: &str, device: &str) -> Result<(), BusError>;
    /// Libère l'agent à l'arrêt de l'application.
    fn shutdown(&mut self) {}
}

/// Nature d'une demande d'appairage à présenter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestKind {
    /// Comparer le code affiché ici et sur l'autre appareil, puis confirmer.
    Confirm,
    /// Autoriser l'appairage.
    Authorize,
    /// Autoriser un service d'un appareil appairé.
    Service,
    /// Saisir un code PIN.
    Pin,
    /// Saisir un passkey (six chiffres).
    Passkey,
    /// Montrer un code à taper sur l'autre appareil (aucune réponse attendue).
    Display,
    /// L'appairage a été interrompu sans que l'utilisateur le demande.
    Abandoned,
}

impl RequestKind {
    /// Nom utilisé par l'ancienne interface QML.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Confirm => "confirm",
            Self::Authorize => "authorize",
            Self::Service => "service",
            Self::Pin => "pin",
            Self::Passkey => "passkey",
            Self::Display => "display",
            Self::Abandoned => "abandoned",
        }
    }
}

/// Demande d'appairage à présenter à l'utilisateur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub kind: RequestKind,
    pub device_path: String,
    /// « Appareil inconnu » si BlueZ ne le connaît pas encore.
    pub device_name: String,
    /// Code à six chiffres (zéros de tête compris) pour `Confirm` et `Display`, vide sinon.
    pub code: String,
}

/// Ligne d'une liste d'appareils.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceEntry {
    pub path: String,
    pub name: String,
    pub address: String,
    /// Nom d'icône freedesktop, par exemple « audio-headset ».
    pub kind: String,
    /// Opération en cours sur cet appareil.
    pub operation: Option<Operation>,
    /// Batterie en %, si l'appareil la publie.
    pub battery: Option<u8>,
    /// 1 faible, 2 moyen, 3 fort, 0 hors recherche.
    pub strength: u8,
    pub trusted: bool,
}

impl Keyed for DeviceEntry {
    fn key(&self) -> &str {
        &self.path
    }
}

/// Instantané de l'état Bluetooth, tout ce que la page affiche.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct State {
    /// BlueZ répond sur le bus.
    pub service_running: bool,
    /// Un adaptateur est présent.
    pub available: bool,
    pub powered: bool,
    pub discoverable: bool,
    pub scanning: bool,
    pub adapter_name: String,
    /// Appareils détectés sans nom (seulement leur adresse), masqués par défaut.
    pub unnamed_count: usize,
    pub show_unnamed: bool,
    pub connected: Vec<DeviceEntry>,
    pub paired: Vec<DeviceEntry>,
    pub nearby: Vec<DeviceEntry>,
    pub request: Option<Request>,
    /// Dernier message d'erreur, à présenter tant qu'il n'est pas effacé.
    pub error: Option<String>,
}

/// Commande de l'utilisateur.
#[derive(Debug)]
pub enum Command {
    SetPowered(bool),
    SetShowUnnamed(bool),
    Search,
    Pair(String),
    CancelPairing(String),
    Connect(String),
    Disconnect(String),
    SetTrusted(String, bool),
    Remove(String),
    /// `code` ne sert qu'aux demandes `Pin` et `Passkey` ; `reply` reçoit faux si le code est invalide.
    Accept {
        code: String,
        reply: Sender<bool>,
    },
    Refuse,
    ClearError,
}

/// Message du fil de travail.
#[derive(Debug)]
pub enum Msg {
    Command(Command),
    Agent(AgentEvent),
    /// Signal de BlueZ (propriétés, objets ajoutés ou retirés) : actualiser sous peu.
    BusChanged,
    OperationFinished {
        device: String,
        operation: Operation,
        result: Result<(), BusError>,
    },
    Shutdown,
}

fn strength_of(rssi: Option<i16>) -> u8 {
    match rssi {
        None => 0,
        Some(r) if r >= -60 => 3,
        Some(r) if r >= -75 => 2,
        Some(_) => 1,
    }
}

/// Les codes d'appairage gardent leurs zéros de tête.
fn six_digits(passkey: u32) -> String {
    format!("{passkey:06}")
}

fn by_name(left: &DeviceEntry, right: &DeviceEntry) -> std::cmp::Ordering {
    left.name
        .to_lowercase()
        .cmp(&right.name.to_lowercase())
        .then_with(|| left.name.cmp(&right.name))
        .then_with(|| left.path.cmp(&right.path))
}

/// Machine à états du Bluetooth.
pub struct Controller<B: Backend> {
    backend: B,
    agent: Arc<AgentCore>,
    state: State,
    adapter: Adapter,
    /// chemin → nom
    names: HashMap<String, String>,
    /// chemin → opération en cours
    operations: HashMap<String, Operation>,
    /// Appairages refusés ou annulés ici : l'échec est attendu.
    canceled_here: HashSet<String>,
    /// Adaptateur allumé sur lequel la recherche a été lancée.
    session_adapter: Option<String>,
    refresh_due: Option<Instant>,
    made_visible: bool,
    discovery_requested: bool,
    agent_failed: bool,
}

impl<B: Backend> Controller<B> {
    pub fn new(backend: B, agent: Arc<AgentCore>) -> Self {
        Self {
            backend,
            agent,
            state: State::default(),
            adapter: Adapter::default(),
            names: HashMap::new(),
            operations: HashMap::new(),
            canceled_here: HashSet::new(),
            session_adapter: None,
            refresh_due: None,
            made_visible: false,
            discovery_requested: false,
            agent_failed: false,
        }
    }

    /// Instantané courant.
    pub fn state(&self) -> &State {
        &self.state
    }

    /// Échéance de la prochaine actualisation, s'il y en a une.
    pub fn next_deadline(&self) -> Option<Instant> {
        self.refresh_due
    }

    /// À appeler quand l'échéance est atteinte (ou dépassée).
    pub fn on_timer(&mut self, now: Instant) {
        if self.refresh_due.is_some_and(|due| due <= now) {
            self.refresh();
        }
    }

    /// Arrête la recherche et rend la machine invisible si c'est cette page qui l'avait rendue
    /// visible. Les échecs sont sans conséquence : BlueZ arrête de lui-même et la visibilité
    /// expire après son délai.
    pub fn shutdown(&mut self) {
        let path = self.adapter.path.clone();
        if self.discovery_requested && self.adapter.powered {
            let _ = self.backend.stop_discovery(&path);
        }
        if self.made_visible && self.adapter.powered {
            let _ = self.backend.set_discoverable(&path, false, 0);
        }
        self.agent.shutdown();
        self.backend.shutdown();
    }

    pub fn handle(&mut self, msg: Msg) {
        match msg {
            Msg::Command(command) => self.command(command),
            Msg::Agent(event) => self.on_agent_event(event),
            Msg::BusChanged => self.schedule_refresh(),
            Msg::OperationFinished {
                device,
                operation,
                result,
            } => self.finish_operation(&device, operation, result),
            Msg::Shutdown => self.shutdown(),
        }
    }

    fn command(&mut self, command: Command) {
        match command {
            Command::SetPowered(powered) => self.set_powered(powered),
            Command::SetShowUnnamed(show) => self.set_show_unnamed(show),
            Command::Search => self.search(),
            Command::Pair(device) => self.pair(&device),
            Command::CancelPairing(device) => self.cancel_pairing(&device),
            Command::Connect(device) => {
                self.clear_error();
                self.start_connect(&device);
            }
            Command::Disconnect(device) => self.disconnect(&device),
            Command::SetTrusted(device, trusted) => self.set_trusted(&device, trusted),
            Command::Remove(device) => self.remove(&device),
            Command::Accept { code, reply } => {
                let _ = reply.send(self.accept(&code));
            }
            Command::Refuse => self.refuse(),
            Command::ClearError => self.clear_error(),
        }
    }

    // ---------------------------------------------------------------- Commandes

    pub fn set_show_unnamed(&mut self, show: bool) {
        if show == self.state.show_unnamed {
            return;
        }
        self.state.show_unnamed = show;
        self.refresh();
    }

    pub fn set_powered(&mut self, powered: bool) {
        if !self.state.available {
            return;
        }
        self.clear_error();
        let result = self.backend.set_powered(&self.adapter.path, powered);
        self.check(
            result,
            if powered {
                "Impossible d'activer le Bluetooth"
            } else {
                "Impossible de désactiver le Bluetooth"
            },
        );
        self.refresh();
    }

    /// Rend la machine visible et relance la recherche.
    pub fn search(&mut self) {
        if !self.state.powered {
            return;
        }
        self.clear_error();
        self.make_visible();
        self.start_discovery();
        self.schedule_refresh();
    }

    pub fn pair(&mut self, device: &str) {
        self.clear_error();
        self.canceled_here.remove(device);
        self.operations.insert(device.to_owned(), Operation::Pair);
        self.backend.start_operation(device, Operation::Pair);
        self.refresh();
    }

    pub fn cancel_pairing(&mut self, device: &str) {
        // Seul un appairage lancé ici se termine par un échec à passer sous silence.
        if self.operations.get(device) == Some(&Operation::Pair) {
            self.canceled_here.insert(device.to_owned());
        }
        let result = self.backend.cancel_pairing(device);
        self.check(result, "Impossible d'annuler l'appairage");
    }

    fn disconnect(&mut self, device: &str) {
        self.clear_error();
        self.operations.insert(device.to_owned(), Operation::Disconnect);
        self.backend.start_operation(device, Operation::Disconnect);
        self.refresh();
    }

    pub fn set_trusted(&mut self, device: &str, trusted: bool) {
        self.clear_error();
        let result = self.backend.set_trusted(device, trusted);
        self.check(result, "Impossible de modifier la connexion automatique");
        self.refresh();
    }

    pub fn remove(&mut self, device: &str) {
        self.clear_error();
        let result = self.backend.remove_device(&self.adapter.path, device);
        self.check(result, "Impossible de supprimer l'appareil");
        self.refresh();
    }

    /// Répond à la demande affichée. `code` ne sert qu'aux demandes `Pin` et `Passkey` ; faux s'il
    /// est invalide (la demande reste alors affichée).
    pub fn accept(&mut self, code: &str) -> bool {
        match self.state.request.as_ref().map(|r| r.kind) {
            Some(RequestKind::Pin) => {
                if !self.agent.provide_pin_code(code) {
                    return false;
                }
            }
            Some(RequestKind::Passkey) => {
                let Ok(passkey) = code.parse::<u32>() else {
                    return false;
                };
                if !self.agent.provide_passkey(passkey) {
                    return false;
                }
            }
            Some(RequestKind::Display | RequestKind::Abandoned) => {}
            // Faux : la demande n'attend plus, il n'y a plus qu'à la fermer.
            _ => {
                self.agent.confirm();
            }
        }
        self.clear_request();
        true
    }

    pub fn refuse(&mut self) {
        let Some(request) = self.state.request.clone() else {
            return;
        };
        match request.kind {
            // Un code affiché n'attend pas de réponse : c'est l'appairage qu'il faut annuler.
            RequestKind::Display => self.cancel_pairing(&request.device_path),
            // « Abandoned » : il n'y a qu'à fermer.
            RequestKind::Abandoned => {}
            _ => {
                if self.operations.get(&request.device_path) == Some(&Operation::Pair) {
                    self.canceled_here.insert(request.device_path.clone());
                }
                self.agent.reject();
            }
        }
        self.clear_request();
    }

    pub fn clear_error(&mut self) {
        self.state.error = None;
    }

    fn start_connect(&mut self, device: &str) {
        self.operations.insert(device.to_owned(), Operation::Connect);
        self.backend.start_operation(device, Operation::Connect);
        self.refresh();
    }

    // ---------------------------------------------------------------- Actualisation

    /// Relit BlueZ et reconstruit l'instantané.
    pub fn refresh(&mut self) {
        self.refresh_due = None;

        let adapters = self.backend.adapters();
        self.state.service_running = adapters.is_ok();
        self.adapter = adapters
            .ok()
            .and_then(|list| list.into_iter().next())
            .unwrap_or_default();

        if self.state.service_running && !self.agent.is_registered() {
            match self.backend.register_agent() {
                Ok(()) => {
                    self.agent.set_registered(true);
                    self.agent_failed = false;
                }
                Err(error) => {
                    if !self.agent_failed {
                        self.report(format!(
                            "Les demandes d'appairage ne pourront pas être traitées : {}",
                            error.message
                        ));
                    }
                    self.agent_failed = true;
                }
            }
        }

        if self.adapter.powered {
            self.start_session();
        } else {
            self.session_adapter = None;
            self.discovery_requested = false;
            self.made_visible = false;
        }

        let mut connected = Vec::new();
        let mut paired = Vec::new();
        let mut nearby = Vec::new();
        let mut unnamed = 0;
        self.names.clear();

        let devices = if self.state.service_running {
            self.backend.devices().unwrap_or_default()
        } else {
            Vec::new()
        };
        for device in devices {
            if device.adapter != self.adapter.path {
                continue;
            }
            // Le nom vient de l'autre appareil : ramené à une ligne.
            let name = device.name.split_whitespace().collect::<Vec<_>>().join(" ");
            self.names.insert(device.path.clone(), name.clone());
            if !self.adapter.powered {
                continue;
            }

            let operation = self.operations.get(&device.path).copied();
            let entry = DeviceEntry {
                path: device.path.clone(),
                name,
                address: device.address.clone(),
                kind: device.icon.clone(),
                operation,
                battery: device.battery,
                strength: strength_of(device.rssi),
                trusted: device.trusted,
            };
            let pairing = operation == Some(Operation::Pair);
            if device.connected && !pairing {
                connected.push(entry);
            } else if device.paired && !pairing {
                paired.push(entry);
            } else if !device.blocked && (device.rssi.is_some() || pairing) {
                // Sans signal, c'est un vieil appareil que BlueZ garde en mémoire.
                if !device.named {
                    unnamed += 1;
                }
                if device.named || self.state.show_unnamed || pairing {
                    nearby.push(entry);
                }
            }
        }

        connected.sort_by(by_name);
        paired.sort_by(by_name);
        nearby.sort_by(by_name);

        // Un code affiché devient inutile dès que l'appairage a abouti.
        let shown_done = self
            .state
            .request
            .as_ref()
            .filter(|r| r.kind == RequestKind::Display)
            .is_some_and(|r| {
                connected
                    .iter()
                    .chain(paired.iter())
                    .any(|e| e.path == r.device_path)
            });

        self.state.available = !self.adapter.path.is_empty();
        self.state.powered = self.adapter.powered;
        self.state.discoverable = self.adapter.discoverable;
        self.state.scanning = self.adapter.discovering;
        self.state.adapter_name = self.adapter.name.clone();
        self.state.unnamed_count = unnamed;
        self.state.connected = connected;
        self.state.paired = paired;
        self.state.nearby = nearby;

        if shown_done {
            self.clear_request();
        }
    }

    fn schedule_refresh(&mut self) {
        // Ne pas relancer un délai en cours : sous un flot de signaux, il n'expirerait jamais.
        if self.refresh_due.is_none() {
            self.refresh_due = Some(Instant::now() + REFRESH_DELAY);
        }
    }

    fn start_session(&mut self) {
        if self.session_adapter.as_deref() == Some(self.adapter.path.as_str()) {
            return;
        }
        self.session_adapter = Some(self.adapter.path.clone());
        self.make_visible();
        self.start_discovery();
        self.schedule_refresh();
    }

    fn make_visible(&mut self) {
        if self.adapter.discoverable {
            return;
        }
        let result = self
            .backend
            .set_discoverable(&self.adapter.path, true, DISCOVERABLE_TIMEOUT_SECONDS);
        self.made_visible = self.check(result, "Impossible de rendre cet appareil visible");
    }

    fn start_discovery(&mut self) {
        match self.backend.start_discovery(&self.adapter.path) {
            Ok(()) => self.discovery_requested = true,
            Err(error) if error.name == ERROR_IN_PROGRESS => {}
            Err(error) => self.report(format!(
                "Impossible de rechercher des appareils : {}",
                error.message
            )),
        }
    }

    // ---------------------------------------------------------------- Demandes d'appairage

    fn on_agent_event(&mut self, event: AgentEvent) {
        match event {
            AgentEvent::ConfirmationRequested { device, passkey } => {
                self.ask(RequestKind::Confirm, &device, six_digits(passkey));
            }
            AgentEvent::AuthorizationRequested { device } => {
                self.ask(RequestKind::Authorize, &device, String::new());
            }
            AgentEvent::ServiceAuthorizationRequested { device, .. } => {
                self.ask(RequestKind::Service, &device, String::new());
            }
            AgentEvent::PinCodeRequested { device } => {
                self.ask(RequestKind::Pin, &device, String::new());
            }
            AgentEvent::PasskeyRequested { device } => {
                self.ask(RequestKind::Passkey, &device, String::new());
            }
            AgentEvent::PinCodeDisplayed { device, pin_code } => {
                self.ask(RequestKind::Display, &device, pin_code);
            }
            AgentEvent::PasskeyDisplayed { device, passkey, .. } => {
                self.ask(RequestKind::Display, &device, six_digits(passkey))
            }
            AgentEvent::RequestCanceled => self.on_request_canceled(),
            AgentEvent::Released => {
                self.session_adapter = None;
                self.operations.clear();
                self.clear_request();
                self.schedule_refresh();
            }
        }
    }

    fn ask(&mut self, kind: RequestKind, device: &str, code: String) {
        // Un appareil qui vient d'apparaître (appairage entrant) n'est pas encore connu.
        if !self.names.contains_key(device) {
            self.refresh();
        }
        self.state.request = Some(Request {
            kind,
            device_path: device.to_owned(),
            device_name: self
                .names
                .get(device)
                .cloned()
                .unwrap_or_else(|| "Appareil inconnu".to_owned()),
            code,
        });
    }

    fn clear_request(&mut self) {
        self.state.request = None;
    }

    /// L'appareil abandonne, ou BlueZ se lasse d'attendre la réponse.
    fn on_request_canceled(&mut self) {
        let Some(device) = self.state.request.as_ref().map(|r| r.device_path.clone()) else {
            return;
        };
        // Agent libéré : c'est BlueZ qui s'arrête, pas l'appareil qui abandonne.
        if !self.agent.is_registered() || self.canceled_here.contains(&device) {
            self.clear_request();
        } else {
            self.ask(RequestKind::Abandoned, &device, String::new());
        }
    }

    fn finish_operation(&mut self, device: &str, operation: Operation, result: Result<(), BusError>) {
        self.operations.remove(device);
        if operation == Operation::Pair
            && self
                .state
                .request
                .as_ref()
                .is_some_and(|r| r.device_path == device && r.kind != RequestKind::Abandoned)
        {
            self.clear_request();
        }
        let canceled_here = operation == Operation::Pair && self.canceled_here.remove(device);

        match result {
            Err(error) => {
                if error.name == ERROR_AUTHENTICATION_CANCELED {
                    if !canceled_here {
                        self.ask(RequestKind::Abandoned, device, String::new());
                    }
                } else if !canceled_here {
                    let action = match operation {
                        Operation::Pair => "d'appairer",
                        Operation::Connect => "de connecter",
                        Operation::Disconnect => "de déconnecter",
                    };
                    // L'appareil peut avoir disparu entre-temps : son nom n'est alors plus connu.
                    let name = self
                        .names
                        .get(device)
                        .map_or_else(|| "l'appareil".to_owned(), |n| format!("« {n} »"));
                    self.report(format!("Impossible {action} {name} : {}", error.message));
                }
            }
            Ok(()) if operation == Operation::Pair => {
                let trusted = self.backend.set_trusted(device, true);
                self.check(trusted, "Impossible d'activer la connexion automatique");
                // Sans effacer une erreur signalée juste au-dessus.
                self.start_connect(device);
                return;
            }
            Ok(()) => {}
        }
        self.refresh();
    }

    fn report(&mut self, message: String) {
        self.state.error = Some(message);
    }

    /// Signale l'échec éventuel ; vrai si l'appel a réussi.
    fn check(&mut self, result: Result<(), BusError>, failure: &str) -> bool {
        match result {
            Ok(()) => true,
            Err(error) => {
                self.report(format!("{failure} : {}", error.message));
                false
            }
        }
    }
}

#[cfg(test)]
mod tests;

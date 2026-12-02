//! Client réseau : un fil de travail qui possède l'état, lui transmet commandes, signaux D-Bus et
//! résultats d'actions, et publie un instantané à chaque changement.

use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Instant;

use super::controller::Core;
use super::dbus::SystemBus;
use super::ip::IpForm;
use super::model::{perform, NetworkBus, NmError, NmResult, Objects, Props, Reply, Settings, Signal};
use super::state::{NetworkState, PromptInput};

/// Instantané de l'état, partagé sans copie.
pub type Snapshot = Arc<NetworkState>;

enum Command {
    SetWifiAdapter(String),
    SetNetworkingEnabled(bool),
    SetWifiEnabled(bool),
    Scan,
    ConnectWifi(String),
    ConnectEthernet {
        device: String,
        profile: String,
    },
    DisconnectDevice(String),
    Forget(String),
    SetAutoconnect(String, bool),
    SetMetered(String, bool),
    SetVpnActive(String, bool),
    AskHiddenNetwork,
    Submit(PromptInput),
    CancelPrompt,
    ApplyIp {
        profile: String,
        device: String,
        form: Box<IpForm>,
    },
    ClearError,
    Refresh,
}

enum Input {
    Command(Command),
    Signal(Signal),
    Done(u64, NmResult<Reply>),
    Stop,
}

/// Contrôleur réseau (NetworkManager) : les méthodes envoient une commande au fil de travail et
/// reviennent aussitôt ; le résultat arrive par le rappel donné au démarrage, sous forme d'un
/// nouvel instantané de [`NetworkState`].
///
/// Le rappel s'exécute sur le fil de travail : une interface Slint y fait
/// `slint::invoke_from_event_loop` pour revenir sur le fil de l'interface.
pub struct NetworkClient {
    sender: Sender<Input>,
    latest: Arc<Mutex<Snapshot>>,
}

impl NetworkClient {
    /// Démarre sur le bus système. Si le bus est inaccessible, l'état reste « service absent ».
    /// Tant que le client existe, les réseaux Wi-Fi sont recherchés régulièrement.
    #[must_use]
    pub fn start(on_change: impl Fn(Snapshot) + Send + 'static) -> Self {
        let (sender, receiver) = mpsc::channel();
        let bus: Arc<dyn NetworkBus> = match SystemBus::connect() {
            Ok(bus) => {
                let forward = sender.clone();
                if let Err(error) = bus.listen(move |signal| forward.send(Input::Signal(signal)).is_ok()) {
                    tracing::warn!("signaux NetworkManager indisponibles : {error}");
                }
                Arc::new(bus)
            }
            Err(error) => {
                tracing::warn!("bus système inaccessible : {error}");
                Arc::new(Unavailable(error))
            }
        };
        let user = std::env::var("USER").ok();
        Self::spawn(bus, user, sender, receiver, Box::new(on_change))
    }

    /// Variante qui publie les instantanés dans un canal.
    #[must_use]
    pub fn start_channel() -> (Self, Receiver<Snapshot>) {
        let (tx, rx) = mpsc::channel();
        let client = Self::start(move |snapshot| {
            let _ = tx.send(snapshot);
        });
        (client, rx)
    }

    /// Démarre sur un bus quelconque (tests, faux NetworkManager). Les signaux se transmettent avec
    /// le `Sender` retourné.
    #[must_use]
    pub fn start_with_bus(
        bus: Arc<dyn NetworkBus>,
        user: Option<String>,
        on_change: impl Fn(Snapshot) + Send + 'static,
    ) -> (Self, Sender<Signal>) {
        let (sender, receiver) = mpsc::channel();
        let (signals, incoming) = mpsc::channel::<Signal>();
        let forward = sender.clone();
        thread::spawn(move || {
            for signal in incoming {
                if forward.send(Input::Signal(signal)).is_err() {
                    break;
                }
            }
        });
        (
            Self::spawn(bus, user, sender, receiver, Box::new(on_change)),
            signals,
        )
    }

    fn spawn(
        bus: Arc<dyn NetworkBus>,
        user: Option<String>,
        sender: Sender<Input>,
        receiver: Receiver<Input>,
        on_change: Box<dyn Fn(Snapshot) + Send>,
    ) -> Self {
        let latest = Arc::new(Mutex::new(Arc::new(NetworkState::default())));
        let worker = Worker {
            core: Core::new(Arc::clone(&bus), user),
            bus,
            sender: sender.clone(),
            latest: Arc::clone(&latest),
            on_change,
        };
        let spawned = thread::Builder::new()
            .name("opela-network".into())
            .spawn(move || worker.run(&receiver));
        if let Err(error) = spawned {
            tracing::error!("fil réseau impossible à lancer : {error}");
        }
        Self { sender, latest }
    }

    /// Dernier instantané publié (état vide avant le premier).
    #[must_use]
    pub fn state(&self) -> Snapshot {
        Arc::clone(&self.latest.lock().unwrap_or_else(PoisonError::into_inner))
    }

    fn send(&self, command: Command) {
        // Fil de travail terminé : plus rien à commander.
        let _ = self.sender.send(Input::Command(command));
    }

    /// Choisit la carte Wi-Fi dont les réseaux sont listés (chemin D-Bus, voir
    /// `NetworkState::wifi_adapters`).
    pub fn set_wifi_adapter(&self, device: &str) {
        self.send(Command::SetWifiAdapter(device.to_owned()));
    }

    pub fn set_networking_enabled(&self, enabled: bool) {
        self.send(Command::SetNetworkingEnabled(enabled));
    }

    pub fn set_wifi_enabled(&self, enabled: bool) {
        self.send(Command::SetWifiEnabled(enabled));
    }

    /// Lance une recherche de réseaux Wi-Fi.
    pub fn scan(&self) {
        self.send(Command::Scan);
    }

    /// Se connecte à un réseau de `NetworkState::networks` (`WifiItem::key`) ; ouvre un
    /// `Prompt` si un mot de passe est nécessaire.
    pub fn connect_wifi(&self, key: &str) {
        self.send(Command::ConnectWifi(key.to_owned()));
    }

    /// `profile` vide : le profil de l'appareil, créé au besoin.
    pub fn connect_ethernet(&self, device: &str, profile: &str) {
        self.send(Command::ConnectEthernet {
            device: device.to_owned(),
            profile: profile.to_owned(),
        });
    }

    pub fn disconnect_device(&self, device: &str) {
        self.send(Command::DisconnectDevice(device.to_owned()));
    }

    /// Supprime un profil (oubli d'un réseau Wi-Fi enregistré).
    pub fn forget(&self, profile: &str) {
        self.send(Command::Forget(profile.to_owned()));
    }

    pub fn set_autoconnect(&self, profile: &str, enabled: bool) {
        self.send(Command::SetAutoconnect(profile.to_owned(), enabled));
    }

    pub fn set_metered(&self, profile: &str, metered: bool) {
        self.send(Command::SetMetered(profile.to_owned(), metered));
    }

    pub fn set_vpn_active(&self, profile: &str, active: bool) {
        self.send(Command::SetVpnActive(profile.to_owned(), active));
    }

    /// Ouvre la saisie d'un réseau masqué (`PromptKind::Hidden`).
    pub fn ask_hidden_network(&self) {
        self.send(Command::AskHiddenNetwork);
    }

    /// Répond à `NetworkState::prompt`. Une saisie refusée laisse la saisie ouverte avec
    /// `Prompt::problem` renseigné ; `Prompt::check` permet de valider avant l'envoi.
    pub fn submit(&self, input: PromptInput) {
        self.send(Command::Submit(input));
    }

    pub fn cancel_prompt(&self) {
        self.send(Command::CancelPrompt);
    }

    /// Applique un formulaire IP (`profile` vide : profil neuf pour le port `device`).
    /// `NetworkState::check_ip` valide avant l'envoi ; une erreur arrive dans `NetworkState::error`.
    pub fn apply_ip(&self, profile: &str, device: &str, form: IpForm) {
        self.send(Command::ApplyIp {
            profile: profile.to_owned(),
            device: device.to_owned(),
            form: Box::new(form),
        });
    }

    pub fn clear_error(&self) {
        self.send(Command::ClearError);
    }

    /// Force une relecture de l'état.
    pub fn refresh(&self) {
        self.send(Command::Refresh);
    }
}

impl Drop for NetworkClient {
    fn drop(&mut self) {
        let _ = self.sender.send(Input::Stop);
    }
}

struct Worker {
    core: Core,
    bus: Arc<dyn NetworkBus>,
    sender: Sender<Input>,
    latest: Arc<Mutex<Snapshot>>,
    on_change: Box<dyn Fn(Snapshot) + Send>,
}

impl Worker {
    fn run(mut self, receiver: &Receiver<Input>) {
        self.core.start();
        self.flush();
        loop {
            let wait = self
                .core
                .next_deadline()
                .saturating_duration_since(Instant::now());
            match receiver.recv_timeout(wait) {
                Ok(Input::Stop) | Err(RecvTimeoutError::Disconnected) => break,
                Ok(Input::Command(command)) => self.command(command),
                Ok(Input::Signal(signal)) => self.core.handle_signal(signal),
                Ok(Input::Done(id, result)) => self.core.finish(id, result),
                Err(RecvTimeoutError::Timeout) => {}
            }
            self.core.tick(Instant::now());
            self.flush();
        }
    }

    fn command(&mut self, command: Command) {
        let core = &mut self.core;
        match command {
            Command::SetWifiAdapter(device) => core.set_wifi_adapter(&device),
            Command::SetNetworkingEnabled(enabled) => core.set_networking_enabled(enabled),
            Command::SetWifiEnabled(enabled) => core.set_wifi_enabled(enabled),
            Command::Scan => core.scan(),
            Command::ConnectWifi(key) => core.connect_wifi(&key),
            Command::ConnectEthernet { device, profile } => core.connect_ethernet(&device, &profile),
            Command::DisconnectDevice(device) => core.disconnect_device(&device),
            Command::Forget(profile) => core.forget(&profile),
            Command::SetAutoconnect(profile, enabled) => core.set_autoconnect(&profile, enabled),
            Command::SetMetered(profile, metered) => core.set_metered(&profile, metered),
            Command::SetVpnActive(profile, active) => core.set_vpn_active(&profile, active),
            Command::AskHiddenNetwork => core.ask_hidden_network(),
            Command::Submit(input) => core.submit(&input),
            Command::CancelPrompt => core.cancel_prompt(),
            Command::ApplyIp {
                profile,
                device,
                form,
            } => core.apply_ip(&profile, &device, &form),
            Command::ClearError => core.clear_error(),
            Command::Refresh => core.refresh_now(),
        }
    }

    /// Lance les actions demandées (chacune sur son fil : une autorisation peut se faire attendre)
    /// et publie l'état s'il a changé.
    fn flush(&mut self) {
        for (id, action) in self.core.take_actions() {
            let bus = Arc::clone(&self.bus);
            let sender = self.sender.clone();
            let spawned = thread::Builder::new()
                .name("opela-network-action".into())
                .spawn(move || {
                    let result = perform(&*bus, &action);
                    let _ = sender.send(Input::Done(id, result));
                });
            if let Err(error) = spawned {
                self.core.finish(
                    id,
                    Err(NmError::local(format!("fil impossible à lancer : {error}"))),
                );
            }
        }
        if let Some(state) = self.core.publish() {
            let snapshot = Arc::new(state);
            *self.latest.lock().unwrap_or_else(PoisonError::into_inner) = Arc::clone(&snapshot);
            (self.on_change)(snapshot);
        }
    }
}

/// Bus inaccessible : toutes les requêtes échouent avec l'erreur d'origine.
struct Unavailable(NmError);

impl NetworkBus for Unavailable {
    fn objects(&self) -> NmResult<Objects> {
        Err(self.0.clone())
    }
    fn settings(&self, _: &str) -> NmResult<Settings> {
        Err(self.0.clone())
    }
    fn secrets(&self, _: &str, _: &str) -> NmResult<Props> {
        Err(self.0.clone())
    }
    fn permission(&self, _: &str) -> Option<String> {
        None
    }
    fn set_wireless_enabled(&self, _: bool) -> NmResult<()> {
        Err(self.0.clone())
    }
    fn set_networking_enabled(&self, _: bool) -> NmResult<()> {
        Err(self.0.clone())
    }
    fn activate(&self, _: &str, _: &str, _: &str) -> NmResult<String> {
        Err(self.0.clone())
    }
    fn add_and_activate(&self, _: &Settings, _: &str, _: &str) -> NmResult<String> {
        Err(self.0.clone())
    }
    fn add(&self, _: &Settings) -> NmResult<String> {
        Err(self.0.clone())
    }
    fn update(&self, _: &str, _: &Settings) -> NmResult<()> {
        Err(self.0.clone())
    }
    fn remove(&self, _: &str) -> NmResult<()> {
        Err(self.0.clone())
    }
    fn deactivate(&self, _: &str) -> NmResult<()> {
        Err(self.0.clone())
    }
    fn disconnect_device(&self, _: &str) -> NmResult<()> {
        Err(self.0.clone())
    }
    fn request_scan(&self, _: &str) -> NmResult<()> {
        Err(self.0.clone())
    }
}

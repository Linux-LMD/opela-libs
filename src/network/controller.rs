//! Logique du contrôleur réseau : état dérivé de NetworkManager, connexions, mots de passe,
//! profils. Entièrement synchrone et sans fil d'exécution propre : le pilote (voir
//! [`crate::network::NetworkClient`]) lui transmet commandes, signaux et échéances, exécute les
//! actions qu'elle demande et lui rend leurs résultats.

use std::collections::{BTreeMap, HashMap};
use std::hash::{BuildHasher, Hasher};
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::ip::{self, IpForm};
use super::model::{
    Action, NetworkBus, NmResult, Objects, Props, Reply, Settings, SettingsExt, Signal, Value,
    ACCESS_POINT_INTERFACE, ACTIVE_INTERFACE, DEVICE_INTERFACE, IP4_INTERFACE, IP6_INTERFACE,
    MANAGER_INTERFACE, MANAGER_PATH, NO_PATH, PROFILE_INTERFACE, WIRED_INTERFACE, WIRELESS_INTERFACE,
};
use super::state::{
    Choice, Connectivity, EapMethod, EthernetItem, EthernetState, Fact, LinkState, NetworkState, Prompt,
    PromptInput, PromptKind, SavedItem, Security, VpnItem, WifiItem,
};

/// Délai de regroupement des signaux avant de relire l'état.
pub const REFRESH_DELAY: Duration = Duration::from_millis(300);
/// Période de recherche des réseaux Wi-Fi.
pub const SCAN_PERIOD: Duration = Duration::from_secs(20);
/// Durée maximale de l'indicateur de recherche.
pub const SCAN_TIMEOUT: Duration = Duration::from_secs(10);

// Valeurs de l'API D-Bus de NetworkManager.
const TYPE_ETHERNET: u32 = 1;
const TYPE_WIFI: u32 = 2;
const TYPE_VETH: u32 = 20;
const DEVICE_UNMANAGED: u32 = 10;
const DEVICE_DISCONNECTED: u32 = 30;
const DEVICE_PREPARE: u32 = 40;
const DEVICE_NEED_AUTH: u32 = 60;
const DEVICE_ACTIVATED: u32 = 100;
const DEVICE_DEACTIVATING: u32 = 110;
const DEVICE_FAILED: u32 = 120;
const ACTIVE_ACTIVATING: u32 = 1;
const ACTIVE_ACTIVATED: u32 = 2;
const ACTIVE_DEACTIVATED: u32 = 4;

const WIFI_TYPE: &str = "802-11-wireless";
const ETHERNET_TYPE: &str = "802-3-ethernet";
const WIFI_SECURITY: &str = "802-11-wireless-security";
const CONNECTION: &str = "connection";

// ---------------------------------------------------------------- Aides pures

/// Propriétés d'un objet pour une interface (absentes : vides).
#[derive(Clone, Copy)]
struct P<'a>(Option<&'a Props>);

impl<'a> P<'a> {
    fn of(objects: &'a Objects, path: &str, interface: &str) -> Self {
        if path.is_empty() {
            return Self(None);
        }
        Self(objects.get(path).and_then(|object| object.get(interface)))
    }

    fn present(self) -> bool {
        self.0.is_some_and(|props| !props.is_empty())
    }

    fn get(self, key: &str) -> Option<&'a Value> {
        self.0.and_then(|props| props.get(key))
    }

    fn u32(self, key: &str) -> u32 {
        self.get(key).map_or(0, Value::as_u32)
    }

    fn i64(self, key: &str) -> i64 {
        self.get(key).map_or(0, Value::as_i64)
    }

    fn str(self, key: &str) -> String {
        self.get(key).map(|v| v.as_str().to_owned()).unwrap_or_default()
    }

    fn bool(self, key: &str, default: bool) -> bool {
        self.get(key).and_then(Value::as_bool).unwrap_or(default)
    }

    /// Chemin d'objet, vide pour « / » ou une valeur absente.
    fn path(self, key: &str) -> String {
        let path = self.str(key);
        if path == NO_PATH {
            String::new()
        } else {
            path
        }
    }

    fn paths(self, key: &str) -> Vec<String> {
        match self.get(key) {
            Some(Value::PathList(list)) => list.clone(),
            _ => Vec::new(),
        }
    }

    fn map_list(self, key: &str) -> Vec<&'a Props> {
        match self.get(key) {
            Some(Value::MapList(list)) => list.iter().collect(),
            _ => Vec::new(),
        }
    }
}

fn fact(label: &str, value: impl Into<String>) -> Fact {
    Fact {
        label: label.to_owned(),
        value: value.into(),
    }
}

/// Espaces de tête et de fin retirés, espaces internes réduits à un seul.
fn simplified(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Adresses, passerelle et serveurs DNS obtenus par un appareil.
fn ip_facts(objects: &Objects, device: P<'_>) -> Vec<Fact> {
    let mut facts = Vec::new();
    for v4 in [true, false] {
        let config = P::of(
            objects,
            &device.path(if v4 { "Ip4Config" } else { "Ip6Config" }),
            if v4 { IP4_INTERFACE } else { IP6_INTERFACE },
        );
        let family = if v4 { "IPv4" } else { "IPv6" };
        let addresses: Vec<String> = config
            .map_list("AddressData")
            .iter()
            .map(|entry| {
                format!(
                    "{}/{}",
                    entry.get("address").map_or("", Value::as_str),
                    entry.get("prefix").map_or(0, Value::as_u32)
                )
            })
            .collect();
        if !addresses.is_empty() {
            facts.push(fact(&format!("Adresse {family}"), addresses.join("\n")));
        }
        let gateway = config.str("Gateway");
        if !gateway.is_empty() {
            facts.push(fact(&format!("Passerelle {family}"), gateway));
        }
        let servers: Vec<String> = if v4 {
            config
                .map_list("NameserverData")
                .iter()
                .map(|entry| entry.get("address").map_or("", Value::as_str).to_owned())
                .collect()
        } else {
            match config.get("Nameservers") {
                Some(Value::BytesList(list)) => list
                    .iter()
                    .filter(|raw| raw.len() == 16)
                    .map(|raw| ip::format_ipv6(raw))
                    .collect(),
                _ => Vec::new(),
            }
        };
        if !servers.is_empty() {
            facts.push(fact(&format!("DNS {family}"), servers.join("\n")));
        }
    }
    facts
}

fn speed_label(megabits: u32) -> String {
    if megabits >= 1000 {
        let gigabits = f64::from(megabits) / 1000.0;
        // Séparateur décimal français, sans zéro inutile.
        format!("{gigabits:.1}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .replace('.', ",")
            + " Gbit/s"
    } else {
        format!("{megabits} Mbit/s")
    }
}

fn security_of(flags: u32, wpa: u32, rsn: u32) -> Security {
    let keys = wpa | rsn;
    if keys & (0x200 | 0x2000) != 0 {
        Security::Enterprise
    } else if keys & 0x100 != 0 {
        Security::Wpa
    } else if keys & 0x400 != 0 {
        Security::Sae
    } else if keys & (0x800 | 0x1000) != 0 {
        Security::Owe
    } else if flags & 0x1 != 0 {
        Security::Wep
    } else {
        Security::Open
    }
}

fn profile_security(settings: &Settings) -> Security {
    match settings.text(WIFI_SECURITY, "key-mgmt").as_str() {
        "" => Security::Open,
        "none" => Security::Wep,
        "wpa-psk" => Security::Wpa,
        "sae" => Security::Sae,
        "owe" => Security::Owe,
        _ => Security::Enterprise,
    }
}

fn reason_label(reason: u32) -> String {
    match reason {
        4 => "configuration impossible".into(),
        5 | 6 => "aucune adresse IP obtenue".into(),
        7 => "mot de passe manquant ou refusé".into(),
        8..=11 => "l'authentification Wi-Fi a échoué".into(),
        15..=17 => "le serveur DHCP ne répond pas".into(),
        40 => "câble débranché".into(),
        53 => "réseau introuvable".into(),
        other => format!("erreur {other} de NetworkManager"),
    }
}

/// Réglages de sécurité Wi-Fi d'un profil pour la saisie donnée.
fn security_settings(security: Security, input: &PromptInput) -> Settings {
    let section = |props: Props| Settings::from([(WIFI_SECURITY.to_owned(), props)]);
    let password = input.password.clone();
    match security {
        Security::Wpa | Security::Sae => section(Props::from([
            (
                "key-mgmt".to_owned(),
                if security == Security::Sae {
                    "sae"
                } else {
                    "wpa-psk"
                }
                .into(),
            ),
            ("psk".to_owned(), password.into()),
        ])),
        Security::Wep => {
            // 1 : clé (5 ou 13 caractères, ou hexadécimale) ; 2 : phrase secrète.
            let hex = matches!(password.len(), 10 | 26) && password.bytes().all(|b| b.is_ascii_hexdigit());
            let key = password.chars().count() == 5 || password.chars().count() == 13 || hex;
            section(Props::from([
                ("key-mgmt".to_owned(), "none".into()),
                ("wep-key0".to_owned(), password.into()),
                ("wep-key-type".to_owned(), Value::U32(if key { 1 } else { 2 })),
            ]))
        }
        Security::Owe => section(Props::from([("key-mgmt".to_owned(), "owe".into())])),
        Security::Enterprise => {
            let ttls = input.method == EapMethod::Ttls;
            // Le certificat du serveur est toujours vérifié : sans cela, un faux point d'accès
            // obtiendrait le mot de passe.
            let mut eap = Props::from([
                (
                    "eap".to_owned(),
                    Value::StrList(vec![if ttls { "ttls" } else { "peap" }.to_owned()]),
                ),
                ("identity".to_owned(), input.identity.trim().into()),
                ("password".to_owned(), password.into()),
                (
                    "phase2-auth".to_owned(),
                    if ttls { "pap" } else { "mschapv2" }.into(),
                ),
                ("system-ca-certs".to_owned(), Value::Bool(true)),
            ]);
            let domain = input.domain.trim();
            if !domain.is_empty() {
                eap.insert("domain-suffix-match".to_owned(), domain.into());
            }
            let mut settings = section(Props::from([("key-mgmt".to_owned(), "wpa-eap".into())]));
            settings.insert("802-1x".to_owned(), eap);
            settings
        }
        Security::Open => Settings::new(),
    }
}

/// UUID version 4. L'aléa vient du hachage aléatoire par processus de la bibliothèque standard :
/// suffisant pour distinguer des profils, sans prétention cryptographique.
fn uuid_v4() -> String {
    let state = std::collections::hash_map::RandomState::new();
    let mut bytes = [0_u8; 16];
    for (index, chunk) in bytes.chunks_mut(8).enumerate() {
        let mut hasher = state.build_hasher();
        hasher.write_usize(index);
        hasher.write_u128(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos()),
        );
        chunk.copy_from_slice(&hasher.finish().to_le_bytes());
    }
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )
}

// ---------------------------------------------------------------- Types internes

#[derive(Debug, Clone)]
struct Profile {
    path: String,
    settings: Settings,
}

impl Profile {
    fn value(&self, section: &str, key: &str) -> String {
        self.settings.text(section, key)
    }

    fn kind(&self) -> String {
        self.value(CONNECTION, "type")
    }

    fn id(&self) -> String {
        self.value(CONNECTION, "id")
    }
}

/// Un réseau Wi-Fi, visible, saisi à la main ou en cours de connexion.
#[derive(Debug, Clone)]
struct Network {
    device: String,
    access_point: String,
    profile: String,
    name: String,
    ssid: Vec<u8>,
    security: Security,
    hidden: bool,
}

impl Default for Network {
    fn default() -> Self {
        Self {
            device: String::new(),
            access_point: NO_PATH.to_owned(),
            profile: String::new(),
            name: String::new(),
            ssid: Vec::new(),
            security: Security::Open,
            hidden: false,
        }
    }
}

/// Connexion demandée ici, dont le résultat est attendu.
#[derive(Debug, Clone)]
struct Pending {
    /// Pour l'Ethernet : seuls `device` et `name` servent.
    network: Network,
    /// UUID du profil créé pour cet essai, à supprimer s'il échoue.
    created: String,
}

/// Suite d'une action réussie.
#[derive(Debug)]
enum Then {
    Nothing,
    /// Le Wi-Fi a été activé ou coupé : relire l'état, et chercher des réseaux à l'activation.
    WifiEnabled(bool),
    /// Suivre la connexion active du VPN démarré.
    TrackVpn(String),
    /// Profil créé pour un port : l'activer pour appliquer sa configuration.
    ProfileAdded {
        device: String,
    },
    /// Profil réécrit : le relire, puis la suite.
    Updated {
        profile: String,
        next: AfterUpdate,
    },
}

#[derive(Debug)]
enum AfterUpdate {
    Nothing,
    /// Mot de passe corrigé : réessayer la connexion.
    Reconnect(Network),
    /// Configuration IP modifiée sur un profil en cours d'utilisation : la réappliquer.
    Reapply {
        device: String,
    },
}

/// Suite d'une action échouée.
#[derive(Debug)]
enum Failed {
    Nothing,
    ClearPending(String),
}

#[derive(Debug)]
struct Job {
    /// Message d'échec ; `None` : action dont le résultat est ignoré.
    failure: Option<String>,
    then: Then,
    failed: Failed,
}

// ---------------------------------------------------------------- Contrôleur

/// Contrôleur réseau, sans fil d'exécution ni horloge propres.
pub struct Core {
    bus: Arc<dyn NetworkBus>,
    user: Option<String>,
    state: NetworkState,
    published: Option<NetworkState>,

    profiles: BTreeMap<String, Profile>,
    /// Clé affichée -> réseau.
    visible: HashMap<String, Network>,
    /// Appareil -> nom d'interface.
    interfaces: HashMap<String, String>,
    /// Profil -> connexion active.
    active: HashMap<String, String>,
    device_states: HashMap<String, u32>,
    /// Appareil -> profil actif.
    device_profile: HashMap<String, String>,
    pending: HashMap<String, Pending>,
    /// Connexion active -> nom du VPN.
    pending_vpns: HashMap<String, String>,
    /// Appareil Wi-Fi -> date de la dernière recherche.
    last_scans: HashMap<String, i64>,
    prompt_network: Network,

    jobs: HashMap<u64, Job>,
    next_job: u64,
    outbox: Vec<(u64, Action)>,

    refresh_at: Option<Instant>,
    scan_at: Instant,
    scanning_until: Option<Instant>,
}

impl Core {
    /// `user` : nom de l'utilisateur courant, pour réserver à lui les profils créés quand il n'a
    /// pas le droit d'en créer pour le système.
    #[must_use]
    pub fn new(bus: Arc<dyn NetworkBus>, user: Option<String>) -> Self {
        Self {
            bus,
            user: user.filter(|u| !u.is_empty()),
            state: NetworkState::default(),
            published: None,
            profiles: BTreeMap::new(),
            visible: HashMap::new(),
            interfaces: HashMap::new(),
            active: HashMap::new(),
            device_states: HashMap::new(),
            device_profile: HashMap::new(),
            pending: HashMap::new(),
            pending_vpns: HashMap::new(),
            last_scans: HashMap::new(),
            prompt_network: Network::default(),
            jobs: HashMap::new(),
            next_job: 0,
            outbox: Vec::new(),
            refresh_at: None,
            scan_at: Instant::now() + SCAN_PERIOD,
            scanning_until: None,
        }
    }

    /// Première lecture de l'état et première recherche de réseaux.
    pub fn start(&mut self) {
        self.refresh();
        self.scan_at = Instant::now() + SCAN_PERIOD;
        self.scan();
    }

    #[must_use]
    pub fn state(&self) -> &NetworkState {
        &self.state
    }

    /// L'état s'il a changé depuis le dernier appel.
    pub fn publish(&mut self) -> Option<NetworkState> {
        if self.published.as_ref() == Some(&self.state) {
            return None;
        }
        self.published = Some(self.state.clone());
        self.published.clone()
    }

    /// Actions à exécuter (identifiant à rendre à [`Core::finish`]).
    pub fn take_actions(&mut self) -> Vec<(u64, Action)> {
        std::mem::take(&mut self.outbox)
    }

    /// Prochaine échéance (relecture, recherche périodique, fin de l'indicateur).
    #[must_use]
    pub fn next_deadline(&self) -> Instant {
        [self.refresh_at, Some(self.scan_at), self.scanning_until]
            .into_iter()
            .flatten()
            .min()
            .unwrap_or(self.scan_at)
    }

    pub fn tick(&mut self, now: Instant) {
        if self.scanning_until.is_some_and(|t| t <= now) {
            self.scanning_until = None;
            self.state.scanning = false;
        }
        if self.refresh_at.is_some_and(|t| t <= now) {
            self.refresh();
        }
        if self.scan_at <= now {
            self.scan_at = now + SCAN_PERIOD;
            self.scan();
        }
    }

    pub fn handle_signal(&mut self, signal: Signal) {
        match signal {
            Signal::Changed => self.schedule_refresh(),
            Signal::ProfileChanged(path) => {
                self.profiles.remove(&path); // sera relu
                self.schedule_refresh();
            }
            Signal::DeviceState {
                device,
                state,
                reason,
            } => self.on_device_state(&device, state, reason),
            Signal::ActiveState {
                active,
                state,
                reason,
            } => self.on_active_state(&active, state, reason),
        }
    }

    /// Résultat d'une action rendue par [`Core::take_actions`].
    pub fn finish(&mut self, id: u64, result: NmResult<Reply>) {
        let Some(job) = self.jobs.remove(&id) else {
            return;
        };
        let Some(failure) = job.failure else {
            return;
        };
        match result {
            Err(error) => {
                let detail = if error.is_denied() {
                    "autorisation refusée par le système.".to_owned()
                } else {
                    error.message
                };
                self.report(format!("{failure} : {detail}"));
                match job.failed {
                    Failed::Nothing => {}
                    Failed::ClearPending(device) => {
                        self.pending.remove(&device);
                    }
                }
            }
            Ok(reply) => self.succeeded(job.then, reply),
        }
        self.schedule_refresh();
    }

    fn succeeded(&mut self, then: Then, reply: Reply) {
        match then {
            Then::Nothing => {}
            Then::WifiEnabled(enabled) => {
                self.refresh();
                if enabled {
                    self.scan();
                }
            }
            Then::TrackVpn(name) => {
                if let Some(active) = reply {
                    self.pending_vpns.insert(active, name);
                }
            }
            Then::ProfileAdded { device } => {
                if let Some(profile) = reply {
                    self.reapply(&profile, &device);
                }
            }
            Then::Updated { profile, next } => {
                self.profiles.remove(&profile); // sera relu
                self.refresh();
                match next {
                    AfterUpdate::Nothing => {}
                    AfterUpdate::Reconnect(network) => self.reconnect(&network),
                    AfterUpdate::Reapply { device } => self.reapply(&profile, &device),
                }
            }
        }
    }

    // ------------------------------------------------------------ Commandes

    pub fn set_wifi_adapter(&mut self, device: &str) {
        if device == self.state.wifi_adapter {
            return;
        }
        self.state.wifi_adapter = device.to_owned();
        self.refresh();
    }

    pub fn set_networking_enabled(&mut self, enabled: bool) {
        self.clear_error();
        self.run(
            Action::SetNetworkingEnabled(enabled),
            Some("Impossible de modifier l'état du réseau".into()),
            Then::Nothing,
            Failed::Nothing,
        );
    }

    pub fn set_wifi_enabled(&mut self, enabled: bool) {
        self.clear_error();
        self.run(
            Action::SetWirelessEnabled(enabled),
            Some("Impossible de modifier l'état du Wi-Fi".into()),
            Then::WifiEnabled(enabled),
            Failed::Nothing,
        );
    }

    pub fn scan(&mut self) {
        if !self.state.wifi_enabled || self.state.wifi_adapters.is_empty() {
            return;
        }
        let devices: Vec<String> = self
            .state
            .wifi_adapters
            .iter()
            .map(|adapter| adapter.value.clone())
            .collect();
        for device in devices {
            // Un refus (recherche trop rapprochée) est sans conséquence : la liste reste à jour.
            self.run(Action::RequestScan(device), None, Then::Nothing, Failed::Nothing);
        }
        self.state.scanning = true;
        self.scanning_until = Some(Instant::now() + SCAN_TIMEOUT);
    }

    pub fn connect_wifi(&mut self, key: &str) {
        let Some(network) = self.visible.get(key).cloned() else {
            return;
        };
        self.clear_error();
        if !network.profile.is_empty() {
            self.reconnect(&network);
        } else if !network.security.needs_password() {
            self.connect_network(
                &network,
                security_settings(network.security, &PromptInput::default()),
            );
        } else {
            let kind = if network.security == Security::Enterprise {
                PromptKind::Enterprise
            } else {
                PromptKind::Password
            };
            self.ask(kind, &network, "");
        }
    }

    /// Active le profil connu d'un réseau.
    fn reconnect(&mut self, network: &Network) {
        self.abandon_pending(&network.device);
        self.pending.insert(
            network.device.clone(),
            Pending {
                network: network.clone(),
                created: String::new(),
            },
        );
        self.run(
            Action::Activate {
                profile: network.profile.clone(),
                device: network.device.clone(),
                specific: network.access_point.clone(),
            },
            Some(format!("Impossible de se connecter à « {} »", network.name)),
            Then::Nothing,
            Failed::ClearPending(network.device.clone()),
        );
    }

    /// `profile` vide : le profil de l'appareil, créé au besoin.
    pub fn connect_ethernet(&mut self, device: &str, profile: &str) {
        self.clear_error();
        self.abandon_pending(device);
        let name = self.interfaces.get(device).cloned().unwrap_or_default();
        let mut pending = Pending {
            network: Network {
                device: device.to_owned(),
                name: name.clone(),
                ..Network::default()
            },
            created: String::new(),
        };
        let failure = Some(format!("Impossible de connecter {name}"));

        // Sans profil précis : celui que le port propose déjà.
        let mut chosen = profile.to_owned();
        if chosen.is_empty() {
            for candidate in self.profiles.values() {
                let bound = candidate.value(CONNECTION, "interface-name");
                if candidate.kind() == ETHERNET_TYPE
                    && (bound == name || (bound.is_empty() && chosen.is_empty()))
                {
                    chosen.clone_from(&candidate.path);
                    if bound == name {
                        break;
                    }
                }
            }
        }
        if chosen.is_empty() {
            let mut settings = self.new_profile(&format!("Ethernet {name}"), ETHERNET_TYPE);
            settings
                .entry(CONNECTION.into())
                .or_default()
                .insert("interface-name".into(), name.as_str().into());
            pending.created = settings.text(CONNECTION, "uuid");
            self.pending.insert(device.to_owned(), pending);
            self.run(
                Action::AddAndActivate {
                    settings,
                    device: device.to_owned(),
                    specific: NO_PATH.to_owned(),
                },
                failure,
                Then::Nothing,
                Failed::ClearPending(device.to_owned()),
            );
        } else {
            self.pending.insert(device.to_owned(), pending);
            self.run(
                Action::Activate {
                    profile: chosen,
                    device: device.to_owned(),
                    specific: NO_PATH.to_owned(),
                },
                failure,
                Then::Nothing,
                Failed::ClearPending(device.to_owned()),
            );
        }
    }

    pub fn disconnect_device(&mut self, device: &str) {
        self.clear_error();
        self.abandon_pending(device);
        let name = self.interfaces.get(device).cloned().unwrap_or_default();
        self.run(
            Action::DisconnectDevice(device.to_owned()),
            Some(format!("Impossible de déconnecter {name}")),
            Then::Nothing,
            Failed::Nothing,
        );
    }

    /// Supprime un profil (réseau enregistré, port Ethernet...).
    pub fn forget(&mut self, profile: &str) {
        self.clear_error();
        self.run(
            Action::Remove(profile.to_owned()),
            Some("Impossible de supprimer le profil".into()),
            Then::Nothing,
            Failed::Nothing,
        );
    }

    pub fn set_autoconnect(&mut self, profile: &str, enabled: bool) {
        self.edit_connection(
            profile,
            "autoconnect",
            Value::Bool(enabled),
            "Impossible de modifier la connexion automatique",
        );
    }

    pub fn set_metered(&mut self, profile: &str, metered: bool) {
        // NMMetered : 1 oui, 2 non.
        self.edit_connection(
            profile,
            "metered",
            Value::I32(if metered { 1 } else { 2 }),
            "Impossible de modifier le réseau limité",
        );
    }

    fn edit_connection(&mut self, profile: &str, key: &str, value: Value, failure: &str) {
        let Some(known) = self.profiles.get(profile) else {
            return;
        };
        let mut settings = known.settings.clone();
        self.clear_error();
        settings
            .entry(CONNECTION.into())
            .or_default()
            .insert(key.into(), value);
        self.update_profile(profile, settings, failure, AfterUpdate::Nothing);
    }

    pub fn set_vpn_active(&mut self, profile: &str, active: bool) {
        self.clear_error();
        let name = self.profiles.get(profile).map(Profile::id).unwrap_or_default();
        if !active {
            let Some(connection) = self.active.get(profile).cloned() else {
                return;
            };
            self.pending_vpns.remove(&connection);
            self.run(
                Action::Deactivate(connection),
                Some(format!("Impossible d'arrêter le VPN « {name} »")),
                Then::Nothing,
                Failed::Nothing,
            );
            return;
        }
        self.run(
            Action::Activate {
                profile: profile.to_owned(),
                device: NO_PATH.to_owned(),
                specific: NO_PATH.to_owned(),
            },
            Some(format!("Impossible de démarrer le VPN « {name} »")),
            Then::TrackVpn(name),
            Failed::Nothing,
        );
    }

    /// Demande le nom et la sécurité d'un réseau masqué.
    pub fn ask_hidden_network(&mut self) {
        if self.state.wifi_adapter.is_empty() {
            return;
        }
        self.clear_error();
        let network = Network {
            device: self.state.wifi_adapter.clone(),
            hidden: true,
            ..Network::default()
        };
        self.ask(PromptKind::Hidden, &network, "");
    }

    /// Répond à la saisie en cours. Une saisie refusée reste dans `state().prompt.problem`.
    pub fn submit(&mut self, input: &PromptInput) {
        let Some(prompt) = self.state.prompt.clone() else {
            return;
        };
        if let Err(problem) = prompt.check(input) {
            if let Some(current) = self.state.prompt.as_mut() {
                current.problem = Some(problem);
            }
            return;
        }
        let mut network = self.prompt_network.clone();
        if prompt.kind == PromptKind::Hidden {
            network.name.clone_from(&input.ssid);
            network.ssid = input.ssid.as_bytes().to_vec();
            network.security = input.security;
        }

        let security = security_settings(network.security, input);
        self.cancel_prompt();
        if network.profile.is_empty() || !self.profiles.contains_key(&network.profile) {
            network.profile.clear();
            self.connect_network(&network, security);
            return;
        }
        // Profil connu dont le mot de passe a été refusé : le corriger, puis réessayer.
        let mut settings = self.profiles[&network.profile].settings.clone();
        for (section, props) in security {
            settings.entry(section).or_default().extend(props);
        }
        let failure = format!("Impossible d'enregistrer le mot de passe de « {} »", network.name);
        let profile = network.profile.clone();
        self.update_profile(&profile, settings, &failure, AfterUpdate::Reconnect(network));
    }

    pub fn cancel_prompt(&mut self) {
        self.state.prompt = None;
    }

    /// Applique le formulaire IP à un profil (`profile` vide : profil neuf pour le port `device`).
    /// Une erreur de validation est signalée dans `state().error`.
    pub fn apply_ip(&mut self, profile: &str, device: &str, form: &IpForm) {
        self.clear_error();
        let existing = self.profiles.contains_key(profile);
        let name = self.interfaces.get(device).cloned().unwrap_or_default();
        let mut settings = if existing {
            self.profiles[profile].settings.clone()
        } else {
            let mut settings = self.new_profile(&format!("Ethernet {name}"), ETHERNET_TYPE);
            settings
                .entry(CONNECTION.into())
                .or_default()
                .insert("interface-name".into(), name.as_str().into());
            for family in ["ipv4", "ipv6"] {
                settings
                    .entry(family.into())
                    .or_default()
                    .insert("method".into(), "auto".into());
            }
            settings
        };
        if let Err(problem) = ip::write_form(&mut settings, form) {
            self.report(problem);
            return;
        }

        let failure = "Impossible d'enregistrer la configuration IP";
        if existing {
            let in_use = !device.is_empty() && self.device_profile.get(device).is_some_and(|p| p == profile);
            let next = if in_use {
                AfterUpdate::Reapply {
                    device: device.to_owned(),
                }
            } else {
                AfterUpdate::Nothing
            };
            self.update_profile(profile, settings, failure, next);
        } else {
            self.run(
                Action::Add(settings),
                Some(failure.into()),
                Then::ProfileAdded {
                    device: device.to_owned(),
                },
                Failed::Nothing,
            );
        }
    }

    pub fn clear_error(&mut self) {
        self.state.error = None;
    }

    /// Relit l'état tout de suite.
    pub fn refresh_now(&mut self) {
        self.refresh();
    }

    // ------------------------------------------------------------ Interne

    fn report(&mut self, message: String) {
        self.state.error = Some(message);
    }

    fn run(&mut self, action: Action, failure: Option<String>, then: Then, failed: Failed) {
        let id = self.next_job;
        self.next_job += 1;
        self.jobs.insert(
            id,
            Job {
                failure,
                then,
                failed,
            },
        );
        self.outbox.push((id, action));
    }

    fn update_profile(&mut self, profile: &str, settings: Settings, failure: &str, next: AfterUpdate) {
        self.run(
            Action::Update {
                profile: profile.to_owned(),
                settings,
            },
            Some(failure.into()),
            Then::Updated {
                profile: profile.to_owned(),
                next,
            },
            Failed::Nothing,
        );
    }

    /// La nouvelle configuration ne s'applique qu'en réactivant la connexion.
    fn reapply(&mut self, profile: &str, device: &str) {
        if device.is_empty() || self.device_states.get(device).copied().unwrap_or(0) < DEVICE_DISCONNECTED {
            return;
        }
        self.run(
            Action::Activate {
                profile: profile.to_owned(),
                device: device.to_owned(),
                specific: NO_PATH.to_owned(),
            },
            Some("Configuration enregistrée, mais non appliquée".into()),
            Then::Nothing,
            Failed::Nothing,
        );
    }

    fn schedule_refresh(&mut self) {
        // Ne pas relancer un délai en cours : sous un flot de signaux, il n'expirerait jamais.
        if self.refresh_at.is_none() {
            self.refresh_at = Some(Instant::now() + REFRESH_DELAY);
        }
    }

    fn ask(&mut self, kind: PromptKind, network: &Network, message: &str) {
        self.prompt_network = network.clone();
        self.state.prompt = Some(Prompt {
            kind,
            title: if kind == PromptKind::Hidden {
                "Réseau masqué".to_owned()
            } else {
                network.name.clone()
            },
            security: network.security,
            message: message.to_owned(),
            problem: None,
        });
    }

    fn new_profile(&self, name: &str, kind: &str) -> Settings {
        let mut connection = Props::from([
            ("id".to_owned(), name.into()),
            ("uuid".to_owned(), uuid_v4().into()),
            ("type".to_owned(), kind.into()),
        ]);
        // Sans le droit de créer un profil système, le profil reste propre à l'utilisateur.
        if let Some(user) = &self.user {
            let allowed = self
                .bus
                .permission("org.freedesktop.NetworkManager.settings.modify.system")
                .is_some_and(|p| p == "yes");
            if !allowed {
                connection.insert(
                    "permissions".into(),
                    Value::StrList(vec![format!("user:{user}:")]),
                );
            }
        }
        Settings::from([(CONNECTION.to_owned(), connection)])
    }

    fn connect_network(&mut self, network: &Network, security: Settings) {
        self.abandon_pending(&network.device);
        let mut settings = self.new_profile(&network.name, WIFI_TYPE);
        let mut wifi = Props::from([("ssid".to_owned(), Value::Bytes(network.ssid.clone()))]);
        if network.hidden {
            wifi.insert("hidden".into(), Value::Bool(true));
        }
        settings.insert(WIFI_TYPE.into(), wifi);
        settings.extend(security);
        let uuid = settings.text(CONNECTION, "uuid");
        self.pending.insert(
            network.device.clone(),
            Pending {
                network: network.clone(),
                created: uuid,
            },
        );
        self.run(
            Action::AddAndActivate {
                settings,
                device: network.device.clone(),
                specific: network.access_point.clone(),
            },
            Some(format!("Impossible de se connecter à « {} »", network.name)),
            Then::Nothing,
            Failed::ClearPending(network.device.clone()),
        );
    }

    /// Un essai remplacé ou annulé ne doit pas laisser de profil derrière lui.
    fn abandon_pending(&mut self, device: &str) {
        if let Some(pending) = self.pending.remove(device) {
            if !pending.created.is_empty() {
                self.remove_created(&pending.created);
            }
        }
    }

    fn remove_created(&mut self, uuid: &str) {
        self.refresh(); // le profil vient peut-être seulement d'apparaître
        let found = self
            .profiles
            .values()
            .find(|profile| profile.value(CONNECTION, "uuid") == uuid)
            .map(|profile| profile.path.clone());
        if let Some(path) = found {
            self.run(
                Action::Remove(path),
                Some("Impossible de supprimer le profil de l'essai".into()),
                Then::Nothing,
                Failed::Nothing,
            );
        }
    }

    fn on_device_state(&mut self, device: &str, state: u32, reason: u32) {
        self.schedule_refresh();
        if !self.pending.contains_key(device) {
            return;
        }
        if state == DEVICE_ACTIVATED {
            self.pending.remove(device);
        } else if state == DEVICE_FAILED {
            let Some(pending) = self.pending.remove(device) else {
                return;
            };
            let mut network = pending.network;
            // Retenir le profil existant avant de supprimer celui créé pour l'essai.
            if !pending.created.is_empty() {
                network.profile.clear();
                self.remove_created(&pending.created);
            }
            let secret = reason == 7 || (8..=11).contains(&reason);
            if secret && !network.ssid.is_empty() && network.security.needs_password() {
                let kind = if network.security == Security::Enterprise {
                    PromptKind::Enterprise
                } else {
                    PromptKind::Password
                };
                self.ask(
                    kind,
                    &network,
                    "La connexion a échoué : vérifiez le mot de passe.",
                );
            } else {
                self.report(format!(
                    "Impossible de se connecter à « {} » : {}.",
                    network.name,
                    reason_label(reason)
                ));
            }
        }
    }

    fn on_active_state(&mut self, active: &str, state: u32, reason: u32) {
        self.schedule_refresh();
        if !self.pending_vpns.contains_key(active) {
            return;
        }
        if state == ACTIVE_ACTIVATED {
            self.pending_vpns.remove(active);
        } else if state == ACTIVE_DEACTIVATED {
            let name = self.pending_vpns.remove(active).unwrap_or_default();
            // 9 : secrets manquants ; 10 : identification refusée.
            let detail = if reason == 9 || reason == 10 {
                " : identifiants manquants ou refusés (à enregistrer avec nmcli)"
            } else {
                ""
            };
            self.report(format!("Le VPN « {name} » n'a pas pu démarrer{detail}."));
        }
    }

    // ------------------------------------------------------------ État

    fn read_profiles(&mut self, objects: &Objects) {
        let mut found = BTreeMap::new();
        for (path, object) in objects {
            if !object.contains_key(PROFILE_INTERFACE) {
                continue;
            }
            if let Some(profile) = self.profiles.remove(path) {
                found.insert(path.clone(), profile);
            } else if let Ok(settings) = self.bus.settings(path) {
                found.insert(
                    path.clone(),
                    Profile {
                        path: path.clone(),
                        settings,
                    },
                );
            }
        }
        self.profiles = found;
    }

    /// Relit NetworkManager et reconstruit tout l'état affiché.
    fn refresh(&mut self) {
        self.refresh_at = None;

        let reply = self.bus.objects();
        self.state.service_running = reply.is_ok();
        let objects = reply.unwrap_or_default();
        let root = P::of(&objects, MANAGER_PATH, MANAGER_INTERFACE);
        self.state.networking_enabled = root.bool("NetworkingEnabled", false);
        self.state.wifi_enabled = root.bool("WirelessEnabled", false);
        self.state.wifi_blocked = self.state.service_running && !root.bool("WirelessHardwareEnabled", true);
        self.state.connectivity = match root.u32("Connectivity") {
            1 => Connectivity::None,
            2 => Connectivity::Portal,
            3 => Connectivity::Limited,
            4 => Connectivity::Full,
            _ => Connectivity::Unknown,
        };
        self.read_profiles(&objects);

        self.active.clear();
        for (path, object) in &objects {
            let active = P(object.get(ACTIVE_INTERFACE));
            if active.present() {
                self.active.insert(active.path("Connection"), path.clone());
            }
        }

        self.interfaces.clear();
        self.device_states.clear();
        self.device_profile.clear();
        let mut wired: Vec<(String, String)> = Vec::new(); // interface, chemin
        let mut wireless: Vec<(String, String)> = Vec::new();
        for (path, object) in &objects {
            let device = P(object.get(DEVICE_INTERFACE));
            if !device.present() {
                continue;
            }
            let name = device.str("Interface");
            let kind = device.u32("DeviceType");
            let state = device.u32("State");
            self.interfaces.insert(path.clone(), name.clone());
            self.device_states.insert(path.clone(), state);
            let active = P::of(&objects, &device.path("ActiveConnection"), ACTIVE_INTERFACE);
            self.device_profile
                .insert(path.clone(), active.path("Connection"));
            // Les paires virtuelles (conteneurs) ne comptent que si NetworkManager les gère.
            if kind == TYPE_ETHERNET || (kind == TYPE_VETH && state != DEVICE_UNMANAGED) {
                wired.push((name, path.clone()));
            } else if kind == TYPE_WIFI {
                wireless.push((name, path.clone()));
            }
        }
        wired.sort();
        wireless.sort();

        let ethernet: Vec<EthernetItem> = wired
            .iter()
            .map(|(_, path)| self.ethernet_item(&objects, path))
            .collect();

        self.state.wifi_adapters.clear();
        let mut adapter_present = false;
        for (name, path) in &wireless {
            self.state.wifi_adapters.push(Choice {
                value: path.clone(),
                label: name.clone(),
            });
            adapter_present = adapter_present || *path == self.state.wifi_adapter;
            let last = P::of(&objects, path, WIRELESS_INTERFACE).i64("LastScan");
            if self.state.scanning && self.last_scans.get(path).is_some_and(|l| *l != last) {
                self.state.scanning = false;
                self.scanning_until = None;
            }
            self.last_scans.insert(path.clone(), last);
        }
        if !adapter_present {
            self.state.wifi_adapter = wireless.first().map(|(_, path)| path.clone()).unwrap_or_default();
        }

        let main = P::of(&objects, &root.path("PrimaryConnection"), ACTIVE_INTERFACE);
        self.state.primary = if main.present() {
            let id = simplified(&main.str("Id"));
            match main.str("Type").as_str() {
                WIFI_TYPE => format!("Wi-Fi « {id} »"),
                ETHERNET_TYPE => format!("Ethernet « {id} »"),
                _ => format!("« {id} »"),
            }
        } else {
            String::new()
        };

        self.state.ethernet = ethernet;
        self.state.networks = self.network_items(&objects);
        self.state.saved_networks = self.saved_items();
        self.state.vpns = self.vpn_items(&objects);
        self.state.ip_forms = self
            .profiles
            .iter()
            .map(|(path, profile)| (path.clone(), ip::read_form(&profile.settings)))
            .collect();
    }

    fn ethernet_item(&self, objects: &Objects, path: &str) -> EthernetItem {
        let device = P::of(objects, path, DEVICE_INTERFACE);
        let wired = P::of(objects, path, WIRED_INTERFACE);
        let has_carrier = wired.present();
        let carrier = !has_carrier || wired.bool("Carrier", false);
        let speed = wired.u32("Speed");
        let state = device.u32("State");
        let name = self.interfaces.get(path).cloned().unwrap_or_default();

        let (kind, status) = if state == DEVICE_UNMANAGED {
            (EthernetState::Unmanaged, "Non géré par NetworkManager".to_owned())
        } else if !carrier {
            (EthernetState::Unplugged, "Câble débranché".to_owned())
        } else if (DEVICE_PREPARE..DEVICE_ACTIVATED).contains(&state) {
            (
                EthernetState::Connecting,
                if state == DEVICE_NEED_AUTH {
                    "Authentification…"
                } else {
                    "Connexion…"
                }
                .to_owned(),
            )
        } else if state == DEVICE_ACTIVATED {
            (
                EthernetState::Connected,
                if speed > 0 {
                    format!("Connecté · {}", speed_label(speed))
                } else {
                    "Connecté".to_owned()
                },
            )
        } else if state == DEVICE_DEACTIVATING {
            (EthernetState::Connecting, "Déconnexion…".to_owned())
        } else if state == DEVICE_FAILED {
            (EthernetState::Disconnected, "Échec de la connexion".to_owned())
        } else if state < DEVICE_DISCONNECTED {
            (EthernetState::Disconnected, "Indisponible".to_owned())
        } else {
            (EthernetState::Disconnected, "Déconnecté".to_owned())
        };

        let mut profiles: Vec<Choice> = device
            .paths("AvailableConnections")
            .iter()
            .filter_map(|available| self.profiles.get(available))
            .map(|profile| Choice {
                value: profile.path.clone(),
                label: profile.id(),
            })
            .collect();
        // Un port débranché ne propose aucun profil : retrouver ceux qui lui sont réservés.
        if profiles.is_empty() {
            profiles = self
                .profiles
                .values()
                .filter(|profile| {
                    profile.kind() == ETHERNET_TYPE && profile.value(CONNECTION, "interface-name") == name
                })
                .map(|profile| Choice {
                    value: profile.path.clone(),
                    label: profile.id(),
                })
                .collect();
        }
        profiles.sort_by(|a, b| a.label.cmp(&b.label));
        let mut current = self.device_profile.get(path).cloned().unwrap_or_default();
        if current.is_empty() {
            if let Some(first) = profiles.first() {
                current.clone_from(&first.value);
            }
        }
        let connection = self.profiles.get(&current).map(|p| &p.settings);
        let (autoconnect, metered) = connection_flags(connection);

        let mut details = if state == DEVICE_ACTIVATED {
            ip_facts(objects, device)
        } else {
            Vec::new()
        };
        let mac = device
            .get("HwAddress")
            .or_else(|| wired.get("HwAddress"))
            .map(|v| v.as_str().to_owned())
            .unwrap_or_default();
        if !mac.is_empty() {
            details.push(fact("Adresse MAC", mac));
        }
        let driver = device.str("Driver");
        if !driver.is_empty() {
            details.push(fact("Pilote", driver));
        }

        EthernetItem {
            key: path.to_owned(),
            device: path.to_owned(),
            name,
            state: kind,
            status,
            profile: current,
            profiles,
            autoconnect,
            metered,
            details,
        }
    }

    #[allow(clippy::too_many_lines)]
    fn network_items(&mut self, objects: &Objects) -> Vec<WifiItem> {
        self.visible.clear();
        let adapter = self.state.wifi_adapter.clone();
        if adapter.is_empty() || !self.state.wifi_enabled {
            return Vec::new();
        }
        let device = P::of(objects, &adapter, DEVICE_INTERFACE);
        let wireless = P::of(objects, &adapter, WIRELESS_INTERFACE);
        let interface = self.interfaces.get(&adapter).cloned().unwrap_or_default();
        let active_ap = wireless.path("ActiveAccessPoint");
        let active_profile = self.device_profile.get(&adapter).cloned().unwrap_or_default();
        let state = self.device_states.get(&adapter).copied().unwrap_or(0);

        struct Seen<'a> {
            access_point: String,
            properties: P<'a>,
            strength: u32,
            active: bool,
        }
        // Un réseau regroupe les points d'accès de même nom et de même sécurité.
        let mut groups: BTreeMap<(Vec<u8>, Security), Seen<'_>> = BTreeMap::new();
        for path in wireless.paths("AccessPoints") {
            let ap = P::of(objects, &path, ACCESS_POINT_INTERFACE);
            let ssid = ap.get("Ssid").map(|v| v.as_bytes().to_vec()).unwrap_or_default();
            if ssid.is_empty() {
                continue; // réseau masqué : voir « Réseau masqué »
            }
            let security = security_of(ap.u32("Flags"), ap.u32("WpaFlags"), ap.u32("RsnFlags"));
            let strength = ap.u32("Strength");
            let active = path == active_ap;
            let seen = groups.get(&(ssid.clone(), security));
            // Le point d'accès utilisé représente son réseau ; sinon le plus fort.
            if seen
                .is_none_or(|s| s.access_point.is_empty() || active || (!s.active && strength > s.strength))
            {
                groups.insert(
                    (ssid, security),
                    Seen {
                        access_point: path,
                        properties: ap,
                        strength,
                        active,
                    },
                );
            }
        }

        let mut items = Vec::new();
        for ((ssid, security), group) in &groups {
            let security = *security;
            let mut network = Network {
                device: adapter.clone(),
                access_point: group.access_point.clone(),
                name: simplified(&String::from_utf8_lossy(ssid)),
                ssid: ssid.clone(),
                security,
                ..Network::default()
            };
            for profile in self.profiles.values() {
                let wifi = profile.settings.get(WIFI_TYPE);
                let bound = profile.value(CONNECTION, "interface-name");
                let saved = profile_security(&profile.settings);
                let ssid_matches = wifi
                    .and_then(|w| w.get("ssid"))
                    .is_some_and(|v| v.as_bytes() == ssid.as_slice());
                let access_point_mode = wifi
                    .and_then(|w| w.get("mode"))
                    .is_some_and(|v| v.as_str() == "ap");
                // Un point d'accès WPA2/WPA3 accepte aussi un profil WPA3.
                let compatible = saved == security
                    || (security == Security::Wpa
                        && saved == Security::Sae
                        && group.properties.u32("RsnFlags") & 0x400 != 0);
                if profile.kind() != WIFI_TYPE
                    || !ssid_matches
                    || access_point_mode
                    || (!bound.is_empty() && bound != interface)
                    || !compatible
                {
                    continue;
                }
                // Parmi plusieurs profils d'un même réseau, celui en cours d'utilisation.
                if network.profile.is_empty() || profile.path == active_profile {
                    network.profile.clone_from(&profile.path);
                }
            }

            let link = if group.active && state == DEVICE_ACTIVATED {
                LinkState::Connected
            } else if (DEVICE_PREPARE..DEVICE_ACTIVATED).contains(&state)
                && !network.profile.is_empty()
                && network.profile == active_profile
            {
                LinkState::Connecting
            } else {
                LinkState::Idle
            };
            let key = format!("{adapter}|{}|{}", hex(ssid), security.as_str());
            self.visible.insert(key.clone(), network.clone());

            let frequency = group.properties.u32("Frequency");
            let band = if frequency >= 5925 {
                "6 GHz"
            } else if frequency >= 3000 {
                "5 GHz"
            } else {
                "2,4 GHz"
            };
            let mut details = vec![
                fact("Sécurité", security.label()),
                fact("Bande", band),
                fact("Signal", format!("{} %", group.strength)),
                fact("Point d'accès", group.properties.str("HwAddress")),
            ];
            if link == LinkState::Connected {
                let bitrate = wireless.u32("Bitrate") / 1000;
                if bitrate > 0 {
                    details.push(fact("Débit", speed_label(bitrate)));
                }
                details.extend(ip_facts(objects, device));
                let mac = device
                    .get("HwAddress")
                    .or_else(|| wireless.get("HwAddress"))
                    .map(|v| v.as_str().to_owned())
                    .unwrap_or_default();
                details.push(fact("Adresse MAC", mac));
            }

            let mut status: Vec<String> = Vec::new();
            match link {
                LinkState::Connected => status.push("Connecté".into()),
                LinkState::Connecting => status.push(
                    if state == DEVICE_NEED_AUTH {
                        "Authentification…"
                    } else {
                        "Connexion…"
                    }
                    .into(),
                ),
                LinkState::Idle if !network.profile.is_empty() => status.push("Enregistré".into()),
                LinkState::Idle => {}
            }
            status.push(security.label().to_owned());
            status.push(band.to_owned());

            let (autoconnect, metered) =
                connection_flags(self.profiles.get(&network.profile).map(|p| &p.settings));
            items.push(WifiItem {
                key,
                device: adapter.clone(),
                name: network.name.clone(),
                bars: u8::try_from((1 + group.strength / 25).min(4)).unwrap_or(4),
                secured: security.needs_password(),
                security,
                status: status.join(" · "),
                state: link,
                profile: network.profile.clone(),
                autoconnect,
                metered,
                details,
            });
        }

        // Connecté, puis enregistrés, puis par signal (en paliers, pour que la liste ne bouge pas
        // sans cesse) et par nom.
        let rank = |item: &WifiItem| {
            if item.state != LinkState::Idle {
                0
            } else if item.profile.is_empty() {
                2
            } else {
                1
            }
        };
        items.sort_by(|a, b| {
            rank(a)
                .cmp(&rank(b))
                .then(b.bars.cmp(&a.bars))
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
                .then_with(|| a.name.cmp(&b.name))
                .then_with(|| a.key.cmp(&b.key))
        });
        items
    }

    /// Autres réseaux enregistrés, ni listés ni utilisés par une autre carte.
    fn saved_items(&self) -> Vec<SavedItem> {
        let mut items: Vec<SavedItem> = self
            .profiles
            .values()
            .filter(|profile| profile.kind() == WIFI_TYPE)
            .filter(|profile| {
                let listed = self.visible.values().any(|n| n.profile == profile.path);
                !listed && !self.active.contains_key(&profile.path)
            })
            .map(|profile| SavedItem {
                key: profile.path.clone(),
                name: simplified(&profile.id()),
                status: profile_security(&profile.settings).label().to_owned(),
            })
            .collect();
        items.sort_by_key(|item| item.name.to_lowercase());
        items
    }

    fn vpn_items(&self, objects: &Objects) -> Vec<VpnItem> {
        let mut items: Vec<VpnItem> = self
            .profiles
            .values()
            .filter(|profile| matches!(profile.kind().as_str(), "vpn" | "wireguard"))
            .map(|profile| {
                let active = self.active.get(&profile.path).map_or("", String::as_str);
                let state = match P::of(objects, active, ACTIVE_INTERFACE).u32("State") {
                    ACTIVE_ACTIVATED => LinkState::Connected,
                    ACTIVE_ACTIVATING => LinkState::Connecting,
                    _ => LinkState::Idle,
                };
                let label = if profile.kind() == "wireguard" {
                    "WireGuard"
                } else {
                    "VPN"
                };
                VpnItem {
                    key: profile.path.clone(),
                    name: simplified(&profile.id()),
                    state,
                    status: match state {
                        LinkState::Connected => format!("{label} · Connecté"),
                        LinkState::Connecting => format!("{label} · Connexion…"),
                        LinkState::Idle => label.to_owned(),
                    },
                }
            })
            .collect();
        items.sort_by_key(|item| item.name.to_lowercase());
        items
    }
}

/// Connexion automatique (vraie par défaut) et réseau limité d'un profil.
fn connection_flags(settings: Option<&Settings>) -> (bool, bool) {
    let prop = |key: &str| settings.and_then(|s| s.prop(CONNECTION, key));
    (
        prop("autoconnect").and_then(Value::as_bool).unwrap_or(true),
        prop("metered").map(Value::as_u32) == Some(1),
    )
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

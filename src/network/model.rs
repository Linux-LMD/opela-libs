//! Types échangés avec NetworkManager, indépendants de zbus : valeurs D-Bus simplifiées, profils,
//! objets, erreurs, actions, et le trait [`NetworkBus`] qui isole l'accès au bus.

use std::collections::BTreeMap;
use std::fmt;

pub const SERVICE: &str = "org.freedesktop.NetworkManager";
pub const MANAGER_PATH: &str = "/org/freedesktop/NetworkManager";
pub const MANAGER_INTERFACE: &str = "org.freedesktop.NetworkManager";
pub const DEVICE_INTERFACE: &str = "org.freedesktop.NetworkManager.Device";
pub const WIRED_INTERFACE: &str = "org.freedesktop.NetworkManager.Device.Wired";
pub const WIRELESS_INTERFACE: &str = "org.freedesktop.NetworkManager.Device.Wireless";
pub const ACCESS_POINT_INTERFACE: &str = "org.freedesktop.NetworkManager.AccessPoint";
pub const ACTIVE_INTERFACE: &str = "org.freedesktop.NetworkManager.Connection.Active";
pub const PROFILE_INTERFACE: &str = "org.freedesktop.NetworkManager.Settings.Connection";
pub const IP4_INTERFACE: &str = "org.freedesktop.NetworkManager.IP4Config";
pub const IP6_INTERFACE: &str = "org.freedesktop.NetworkManager.IP6Config";

/// Chemin D-Bus signifiant « aucun » (profil, appareil ou point d'accès laissé au choix de
/// NetworkManager).
pub const NO_PATH: &str = "/";

/// Sections d'un profil qui peuvent contenir des mots de passe ou des clés.
const SECRET_SECTIONS: [&str; 4] = ["802-11-wireless-security", "802-1x", "vpn", "wireguard"];

/// Valeur D-Bus, réduite aux types que NetworkManager échange pour les réglages et les propriétés.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Bool(bool),
    U8(u8),
    U32(u32),
    I32(i32),
    U64(u64),
    I64(i64),
    Str(String),
    /// Chemin d'objet (`o`).
    Path(String),
    /// Tableau d'octets (`ay`) : SSID, adresse IPv6...
    Bytes(Vec<u8>),
    StrList(Vec<String>),
    PathList(Vec<String>),
    UintList(Vec<u32>),
    BytesList(Vec<Vec<u8>>),
    /// `a{ss}`.
    StrMap(BTreeMap<String, String>),
    /// `a{sv}`.
    Map(Props),
    /// `aa{sv}`.
    MapList(Vec<Props>),
    /// Type que ce client ne sait pas renvoyer : un profil qui en contient ne sera pas réécrit.
    Unknown,
}

/// Propriétés d'un objet pour une interface, ou section d'un profil : `a{sv}`.
pub type Props = BTreeMap<String, Value>;
/// Profil de connexion, ou propriétés d'un objet par interface : `a{sa{sv}}`.
pub type Settings = BTreeMap<String, Props>;
/// Réponse de `ObjectManager.GetManagedObjects`, par chemin d'objet.
pub type Objects = BTreeMap<String, Settings>;

impl Value {
    /// Entier non signé, quelle que soit la largeur D-Bus (valeur négative ou autre type : 0).
    #[must_use]
    pub fn as_u32(&self) -> u32 {
        match self {
            Self::U8(v) => u32::from(*v),
            Self::U32(v) => *v,
            Self::I32(v) => u32::try_from(*v).unwrap_or(0),
            Self::U64(v) => u32::try_from(*v).unwrap_or(0),
            Self::I64(v) => u32::try_from(*v).unwrap_or(0),
            _ => 0,
        }
    }

    #[must_use]
    pub fn as_i64(&self) -> i64 {
        match self {
            Self::U8(v) => i64::from(*v),
            Self::U32(v) => i64::from(*v),
            Self::I32(v) => i64::from(*v),
            Self::U64(v) => i64::try_from(*v).unwrap_or(0),
            Self::I64(v) => *v,
            _ => 0,
        }
    }

    #[must_use]
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(v) => Some(*v),
            _ => None,
        }
    }

    /// Texte, chemin d'objet compris ; vide pour un autre type.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Str(v) | Self::Path(v) => v,
            _ => "",
        }
    }

    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        match self {
            Self::Bytes(v) => v,
            _ => &[],
        }
    }
}

impl From<&str> for Value {
    fn from(value: &str) -> Self {
        Self::Str(value.to_owned())
    }
}

impl From<String> for Value {
    fn from(value: String) -> Self {
        Self::Str(value)
    }
}

impl From<bool> for Value {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

/// Accès commode aux sections d'un [`Settings`] ou d'un [`Objects`] (valeurs absentes : vides).
pub trait SettingsExt {
    fn prop(&self, section: &str, key: &str) -> Option<&Value>;
    fn text(&self, section: &str, key: &str) -> String {
        self.prop(section, key)
            .map(|v| v.as_str().to_owned())
            .unwrap_or_default()
    }
}

impl SettingsExt for Settings {
    fn prop(&self, section: &str, key: &str) -> Option<&Value> {
        self.get(section)?.get(key)
    }
}

/// Erreur D-Bus : nom (`org.freedesktop.NetworkManager.Settings.PermissionDenied`...) et message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NmError {
    pub name: String,
    pub message: String,
}

impl NmError {
    #[must_use]
    pub fn new(name: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            message: message.into(),
        }
    }

    /// Erreur propre à ce client (réponse inattendue, réglage non supporté...).
    #[must_use]
    pub fn local(message: impl Into<String>) -> Self {
        Self::new("org.opela.Error", message)
    }

    /// Autorisation refusée par le système (polkit).
    #[must_use]
    pub fn is_denied(&self) -> bool {
        self.name.ends_with("PermissionDenied") || self.name.ends_with("NotAuthorized")
    }

    /// Le service n'est pas lancé.
    #[must_use]
    pub fn is_service_missing(&self) -> bool {
        self.name.ends_with("ServiceUnknown") || self.name.ends_with("NameHasNoOwner")
    }
}

impl fmt::Display for NmError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for NmError {}

pub type NmResult<T> = Result<T, NmError>;

/// Évènement reçu du bus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Signal {
    /// Un objet ou une propriété a changé, ou le service est apparu ou a disparu.
    Changed,
    /// Contenu modifié ou suppression d'un profil.
    ProfileChanged(String),
    /// Valeurs `NMDeviceState` et `NMDeviceStateReason`.
    DeviceState { device: String, state: u32, reason: u32 },
    /// Valeurs `NMActiveConnectionState` et `NMActiveConnectionStateReason`.
    ActiveState { active: String, state: u32, reason: u32 },
}

/// Appels de NetworkManager, tous bloquants. Implémenté par [`crate::network::SystemBus`] et, dans
/// les tests, par un faux NetworkManager.
pub trait NetworkBus: Send + Sync {
    /// `GetManagedObjects`. Erreur si le service est absent.
    fn objects(&self) -> NmResult<Objects>;
    /// Profil sans ses secrets (les formes `addresses` et `routes`, doublées par `address-data` et
    /// `route-data`, sont retirées ; une valeur inconnue devient [`Value::Unknown`]).
    fn settings(&self, profile: &str) -> NmResult<Settings>;
    /// Secrets enregistrés d'une section d'un profil.
    fn secrets(&self, profile: &str, section: &str) -> NmResult<Props>;
    /// Droit de l'utilisateur (« yes », « no », « auth »), `None` si inconnu.
    fn permission(&self, name: &str) -> Option<String>;

    fn set_wireless_enabled(&self, enabled: bool) -> NmResult<()>;
    fn set_networking_enabled(&self, enabled: bool) -> NmResult<()>;
    /// Retourne le chemin de la connexion active.
    fn activate(&self, profile: &str, device: &str, specific: &str) -> NmResult<String>;
    /// Retourne le chemin de la connexion active.
    fn add_and_activate(&self, settings: &Settings, device: &str, specific: &str) -> NmResult<String>;
    /// Retourne le chemin du nouveau profil.
    fn add(&self, settings: &Settings) -> NmResult<String>;
    /// Remplace le profil (secrets compris : voir [`perform`]).
    fn update(&self, profile: &str, settings: &Settings) -> NmResult<()>;
    fn remove(&self, profile: &str) -> NmResult<()>;
    fn deactivate(&self, active_connection: &str) -> NmResult<()>;
    fn disconnect_device(&self, device: &str) -> NmResult<()>;
    fn request_scan(&self, device: &str) -> NmResult<()>;
}

/// Action sur NetworkManager, exécutée hors du fil de l'état (une autorisation peut être attendue).
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    SetWirelessEnabled(bool),
    SetNetworkingEnabled(bool),
    Activate {
        profile: String,
        device: String,
        specific: String,
    },
    AddAndActivate {
        settings: Settings,
        device: String,
        specific: String,
    },
    Add(Settings),
    /// Remplace le profil en conservant ses secrets enregistrés, sauf ceux présents dans
    /// `settings`.
    Update {
        profile: String,
        settings: Settings,
    },
    Remove(String),
    Deactivate(String),
    DisconnectDevice(String),
    RequestScan(String),
}

/// Chemin retourné par une action qui en produit un (connexion active ou nouveau profil).
pub type Reply = Option<String>;

fn has_unknown(settings: &Settings) -> bool {
    settings
        .values()
        .flat_map(BTreeMap::values)
        .any(|value| matches!(value, Value::Unknown))
}

/// Exécute une action. Pour `Update`, les secrets enregistrés sont relus et conservés ; en cas
/// d'impossibilité, rien n'est écrit.
pub fn perform(bus: &dyn NetworkBus, action: &Action) -> NmResult<Reply> {
    match action {
        Action::SetWirelessEnabled(enabled) => bus.set_wireless_enabled(*enabled).map(|()| None),
        Action::SetNetworkingEnabled(enabled) => bus.set_networking_enabled(*enabled).map(|()| None),
        Action::Activate {
            profile,
            device,
            specific,
        } => bus.activate(profile, device, specific).map(Some),
        Action::AddAndActivate {
            settings,
            device,
            specific,
        } => bus.add_and_activate(settings, device, specific).map(Some),
        Action::Add(settings) => bus.add(settings).map(Some),
        Action::Update { profile, settings } => {
            let merged = with_secrets(bus, profile, settings)?;
            bus.update(profile, &merged).map(|()| None)
        }
        Action::Remove(profile) => bus.remove(profile).map(|()| None),
        Action::Deactivate(active) => bus.deactivate(active).map(|()| None),
        Action::DisconnectDevice(device) => bus.disconnect_device(device).map(|()| None),
        Action::RequestScan(device) => bus.request_scan(device).map(|()| None),
    }
}

fn with_secrets(bus: &dyn NetworkBus, profile: &str, settings: &Settings) -> NmResult<Settings> {
    if has_unknown(settings) {
        return Err(NmError::local(
            "Ce profil contient un réglage inconnu : modifiez-le avec nmcli.",
        ));
    }
    let mut result = settings.clone();
    for section in SECRET_SECTIONS {
        if !settings.contains_key(section) {
            continue;
        }
        let stored = match bus.secrets(profile, section) {
            Ok(stored) => stored,
            // Erreur aussi pour une section sans aucun secret enregistré : rien à conserver.
            Err(error) if error.name.ends_with(".NoSecrets") => continue,
            Err(error) => return Err(error),
        };
        let target = result.entry(section.to_owned()).or_default();
        for (key, value) in stored {
            if target.contains_key(&key) {
                continue;
            }
            if matches!(value, Value::Unknown) {
                return Err(NmError::local("Secret d'un type inconnu"));
            }
            target.insert(key, value);
        }
    }
    Ok(result)
}

//! Modèle d'état exposé à l'interface : structures clonables et comparables, sans dépendance à
//! zbus ni à Slint.

use std::collections::BTreeMap;

use super::ip::{self, IpForm};

/// Ligne « libellé : valeur » d'un panneau de détails.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fact {
    pub label: String,
    pub value: String,
}

/// Choix d'une liste : valeur technique et libellé affiché.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    pub value: String,
    pub label: String,
}

/// État de la connectivité Internet, d'après NetworkManager.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Connectivity {
    #[default]
    Unknown,
    None,
    /// Page de connexion (portail captif).
    Portal,
    Limited,
    Full,
}

impl Connectivity {
    /// Nom stable (`full`, `portal`, `limited`, `none`, `unknown`), identique à celui de l'interface
    /// QML d'origine.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::None => "none",
            Self::Portal => "portal",
            Self::Limited => "limited",
            Self::Full => "full",
        }
    }
}

/// Sécurité d'un réseau Wi-Fi.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum Security {
    #[default]
    Open,
    /// Ouvert chiffré (OWE).
    Owe,
    Wep,
    /// WPA / WPA2 personnel.
    Wpa,
    /// WPA3 personnel.
    Sae,
    /// 802.1X.
    Enterprise,
}

impl Security {
    /// Nom stable (`open`, `owe`, `wep`, `wpa`, `sae`, `enterprise`).
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Owe => "owe",
            Self::Wep => "wep",
            Self::Wpa => "wpa",
            Self::Sae => "sae",
            Self::Enterprise => "enterprise",
        }
    }

    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Open => "Ouvert",
            Self::Owe => "Ouvert chiffré (OWE)",
            Self::Wep => "WEP (peu sûr)",
            Self::Sae => "WPA3",
            Self::Enterprise => "Entreprise (802.1X)",
            Self::Wpa => "WPA / WPA2",
        }
    }

    /// Un mot de passe est nécessaire.
    #[must_use]
    pub fn needs_password(self) -> bool {
        !matches!(self, Self::Open | Self::Owe)
    }
}

/// État d'une connexion Wi-Fi ou VPN.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LinkState {
    #[default]
    Idle,
    Connecting,
    Connected,
}

/// État d'un port Ethernet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EthernetState {
    #[default]
    Disconnected,
    /// Non géré par NetworkManager.
    Unmanaged,
    Unplugged,
    Connecting,
    Connected,
}

/// Un port Ethernet (ou une paire virtuelle gérée).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EthernetItem {
    /// Chemin D-Bus de l'appareil, identifiant stable de l'élément.
    pub key: String,
    /// Identique à `key` : argument de `connect_ethernet`, `disconnect_device` et `apply_ip`.
    pub device: String,
    /// Nom d'interface (`eth0`).
    pub name: String,
    pub state: EthernetState,
    /// Libellé d'état (« Connecté · 1 Gbit/s »...).
    pub status: String,
    /// Profil courant ou, à défaut, le premier proposé ; vide s'il n'y en a pas.
    pub profile: String,
    pub profiles: Vec<Choice>,
    pub autoconnect: bool,
    pub metered: bool,
    pub details: Vec<Fact>,
}

/// Un réseau Wi-Fi visible.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WifiItem {
    /// Identifiant à passer à `connect_wifi`.
    pub key: String,
    pub device: String,
    pub name: String,
    /// Force du signal, de 1 à 4 barres.
    pub bars: u8,
    pub secured: bool,
    pub security: Security,
    /// « Connecté · WPA / WPA2 · 5 GHz »...
    pub status: String,
    pub state: LinkState,
    /// Profil enregistré pour ce réseau, vide sinon : argument de `forget`, `set_autoconnect`,
    /// `set_metered` et `apply_ip`.
    pub profile: String,
    pub autoconnect: bool,
    pub metered: bool,
    pub details: Vec<Fact>,
}

/// Réseau Wi-Fi enregistré mais absent de la liste (hors de portée ou utilisé par une autre carte).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedItem {
    /// Chemin du profil : argument de `forget`.
    pub key: String,
    pub name: String,
    pub status: String,
}

/// Une connexion VPN (OpenVPN, WireGuard...).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VpnItem {
    /// Chemin du profil : argument de `set_vpn_active`.
    pub key: String,
    pub name: String,
    pub state: LinkState,
    pub status: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PromptKind {
    Password,
    Enterprise,
    /// Réseau masqué : nom et sécurité à saisir.
    Hidden,
}

/// Saisie attendue de l'utilisateur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prompt {
    pub kind: PromptKind,
    /// Nom du réseau, ou « Réseau masqué ».
    pub title: String,
    pub security: Security,
    /// Raison d'un nouvel essai (« La connexion a échoué : vérifiez le mot de passe. »), vide sinon.
    pub message: String,
    /// Dernière saisie refusée par `submit`, vide sinon.
    pub problem: Option<String>,
}

/// Méthode d'authentification 802.1X.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EapMethod {
    #[default]
    Peap,
    Ttls,
}

/// Réponse à un [`Prompt`].
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PromptInput {
    pub password: String,
    /// Entreprise : identifiant.
    pub identity: String,
    /// Entreprise : méthode.
    pub method: EapMethod,
    /// Entreprise : suffixe de domaine du serveur (facultatif).
    pub domain: String,
    /// Réseau masqué : nom (1 à 32 octets).
    pub ssid: String,
    /// Réseau masqué : sécurité.
    pub security: Security,
}

impl Prompt {
    /// Sécurité effective : celle choisie dans le formulaire pour un réseau masqué.
    pub(crate) fn effective_security(&self, input: &PromptInput) -> Security {
        if self.kind == PromptKind::Hidden {
            input.security
        } else {
            self.security
        }
    }

    /// Valide la saisie ; le message d'erreur est en français.
    pub fn check(&self, input: &PromptInput) -> Result<(), String> {
        if self.kind == PromptKind::Hidden && !(1..=32).contains(&input.ssid.len()) {
            return Err("Le nom du réseau doit contenir de 1 à 32 octets.".into());
        }
        if self.kind == PromptKind::Enterprise && input.identity.trim().is_empty() {
            return Err("Saisissez votre identifiant.".into());
        }
        let security = self.effective_security(input);
        if security.needs_password() {
            check_password(security, &input.password)?;
        }
        Ok(())
    }
}

/// Le mot de passe convient-il au type de sécurité ?
pub(crate) fn check_password(security: Security, password: &str) -> Result<(), String> {
    if security == Security::Wpa {
        let length = password.chars().count();
        let hex64 = password.len() == 64 && password.bytes().all(|b| b.is_ascii_hexdigit());
        if (8..=63).contains(&length) || hex64 {
            return Ok(());
        }
        return Err("Le mot de passe doit contenir de 8 à 63 caractères.".into());
    }
    if password.is_empty() {
        return Err("Saisissez le mot de passe.".into());
    }
    Ok(())
}

/// Instantané de l'état du réseau, publié à chaque changement.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct NetworkState {
    /// NetworkManager répond sur le bus.
    pub service_running: bool,
    pub networking_enabled: bool,
    pub wifi_enabled: bool,
    /// Interrupteur matériel (rfkill).
    pub wifi_blocked: bool,
    /// Recherche de réseaux Wi-Fi en cours.
    pub scanning: bool,
    pub connectivity: Connectivity,
    /// Connexion principale (« Wi-Fi « maison » »), vide s'il n'y en a pas.
    pub primary: String,
    /// Cartes Wi-Fi : valeur = chemin de l'appareil, libellé = interface.
    pub wifi_adapters: Vec<Choice>,
    /// Carte dont les réseaux sont listés (chemin), vide sans carte.
    pub wifi_adapter: String,
    pub ethernet: Vec<EthernetItem>,
    pub networks: Vec<WifiItem>,
    pub saved_networks: Vec<SavedItem>,
    pub vpns: Vec<VpnItem>,
    pub prompt: Option<Prompt>,
    pub error: Option<String>,
    /// Formulaire IP de chaque profil connu, par chemin de profil.
    pub ip_forms: BTreeMap<String, IpForm>,
}

impl NetworkState {
    #[must_use]
    pub fn wifi_present(&self) -> bool {
        !self.wifi_adapters.is_empty()
    }

    /// Formulaire IP d'un profil ; celui d'un profil neuf (automatique) si `profile` est vide ou
    /// inconnu.
    #[must_use]
    pub fn ip_form(&self, profile: &str) -> IpForm {
        self.ip_forms
            .get(profile)
            .cloned()
            .unwrap_or_else(|| ip::read_form(&BTreeMap::new()))
    }

    /// Valide un formulaire IP sans l'appliquer (les mêmes contrôles que `apply_ip`).
    pub fn check_ip(&self, profile: &str, form: &IpForm) -> Result<(), String> {
        ip::check_form(&self.ip_form(profile), form)
    }
}

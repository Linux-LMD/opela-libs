//! Tests de la logique réseau avec un faux NetworkManager (sans D-Bus).

use std::collections::BTreeMap;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::controller::{Core, REFRESH_DELAY, SCAN_TIMEOUT};
use super::model::*;
use super::state::*;
use super::{IpForm, NetworkClient};

// ---------------------------------------------------------------- Faux NetworkManager

#[derive(Default)]
struct Fake {
    objects: Option<Objects>,
    settings: BTreeMap<String, Settings>,
    secrets: BTreeMap<(String, String), Props>,
    permission: Option<String>,
    /// Échec de la prochaine action portant ce nom (`activate`, `update`...).
    failures: BTreeMap<&'static str, NmError>,
    calls: Vec<String>,
    updated: Vec<(String, Settings)>,
}

#[derive(Default, Clone)]
struct FakeBus(Arc<Mutex<Fake>>);

impl FakeBus {
    fn with<T>(&self, f: impl FnOnce(&mut Fake) -> T) -> T {
        f(&mut self.0.lock().expect("verrou"))
    }

    fn call(&self, name: &'static str, detail: String) -> NmResult<()> {
        self.with(|f| {
            f.calls.push(format!("{name} {detail}"));
            f.failures.remove(name).map_or(Ok(()), Err)
        })
    }

    fn calls(&self) -> Vec<String> {
        self.with(|f| f.calls.clone())
    }
}

impl NetworkBus for FakeBus {
    fn objects(&self) -> NmResult<Objects> {
        self.with(|f| f.objects.clone())
            .ok_or_else(|| NmError::new("org.freedesktop.DBus.Error.ServiceUnknown", "absent"))
    }
    fn settings(&self, profile: &str) -> NmResult<Settings> {
        self.with(|f| f.settings.get(profile).cloned())
            .ok_or_else(|| NmError::local("profil inconnu"))
    }
    fn secrets(&self, profile: &str, section: &str) -> NmResult<Props> {
        self.with(|f| f.secrets.get(&(profile.to_owned(), section.to_owned())).cloned())
            .ok_or_else(|| NmError::new("org.freedesktop.NetworkManager.Settings.NoSecrets", ""))
    }
    fn permission(&self, _: &str) -> Option<String> {
        self.with(|f| f.permission.clone())
    }
    fn set_wireless_enabled(&self, enabled: bool) -> NmResult<()> {
        self.call("wireless", enabled.to_string())
    }
    fn set_networking_enabled(&self, enabled: bool) -> NmResult<()> {
        self.call("networking", enabled.to_string())
    }
    fn activate(&self, profile: &str, device: &str, specific: &str) -> NmResult<String> {
        self.call("activate", format!("{profile} {device} {specific}"))?;
        Ok("/active/new".into())
    }
    fn add_and_activate(&self, _: &Settings, device: &str, specific: &str) -> NmResult<String> {
        self.call("add_and_activate", format!("{device} {specific}"))?;
        Ok("/active/new".into())
    }
    fn add(&self, _: &Settings) -> NmResult<String> {
        self.call("add", String::new())?;
        Ok("/profile/new".into())
    }
    fn update(&self, profile: &str, settings: &Settings) -> NmResult<()> {
        self.call("update", profile.to_owned())?;
        self.with(|f| f.updated.push((profile.to_owned(), settings.clone())));
        Ok(())
    }
    fn remove(&self, profile: &str) -> NmResult<()> {
        self.call("remove", profile.to_owned())
    }
    fn deactivate(&self, active: &str) -> NmResult<()> {
        self.call("deactivate", active.to_owned())
    }
    fn disconnect_device(&self, device: &str) -> NmResult<()> {
        self.call("disconnect", device.to_owned())
    }
    fn request_scan(&self, device: &str) -> NmResult<()> {
        self.call("scan", device.to_owned())
    }
}

// ---------------------------------------------------------------- Construction des objets

const ETH: &str = "/dev/eth0";
const WLAN: &str = "/dev/wlan0";

fn props<const N: usize>(entries: [(&str, Value); N]) -> Props {
    entries.into_iter().map(|(k, v)| (k.to_owned(), v)).collect()
}

fn object<const N: usize>(interfaces: [(&str, Props); N]) -> Settings {
    interfaces.into_iter().map(|(k, v)| (k.to_owned(), v)).collect()
}

fn path(p: &str) -> Value {
    Value::Path(p.to_owned())
}

fn paths(list: &[&str]) -> Value {
    Value::PathList(list.iter().map(|p| (*p).to_owned()).collect())
}

fn manager(primary: &str) -> Settings {
    object([(
        MANAGER_INTERFACE,
        props([
            ("NetworkingEnabled", Value::Bool(true)),
            ("WirelessEnabled", Value::Bool(true)),
            ("WirelessHardwareEnabled", Value::Bool(true)),
            ("Connectivity", Value::U32(4)),
            ("PrimaryConnection", path(primary)),
        ]),
    )])
}

fn ethernet(state: u32, carrier: bool, active: &str, available: &[&str]) -> Settings {
    object([
        (
            DEVICE_INTERFACE,
            props([
                ("Interface", "eth0".into()),
                ("DeviceType", Value::U32(1)),
                ("State", Value::U32(state)),
                ("ActiveConnection", path(active)),
                ("AvailableConnections", paths(available)),
                ("HwAddress", "AA:BB:CC:DD:EE:FF".into()),
                ("Driver", "e1000e".into()),
                ("Ip4Config", path("/ip4/1")),
            ]),
        ),
        (
            WIRED_INTERFACE,
            props([("Carrier", Value::Bool(carrier)), ("Speed", Value::U32(1000))]),
        ),
    ])
}

fn wifi_device(state: u32, active_ap: &str, aps: &[&str], active: &str) -> Settings {
    object([
        (
            DEVICE_INTERFACE,
            props([
                ("Interface", "wlan0".into()),
                ("DeviceType", Value::U32(2)),
                ("State", Value::U32(state)),
                ("ActiveConnection", path(active)),
                ("HwAddress", "11:22:33:44:55:66".into()),
            ]),
        ),
        (
            WIRELESS_INTERFACE,
            props([
                ("AccessPoints", paths(aps)),
                ("ActiveAccessPoint", path(active_ap)),
                ("LastScan", Value::I64(1)),
                ("Bitrate", Value::U32(300_000)),
            ]),
        ),
    ])
}

fn access_point(ssid: &str, strength: u8, rsn: u32, frequency: u32) -> Settings {
    object([(
        ACCESS_POINT_INTERFACE,
        props([
            ("Ssid", Value::Bytes(ssid.as_bytes().to_vec())),
            ("Strength", Value::U8(strength)),
            ("Flags", Value::U32(if rsn == 0 { 0 } else { 1 })),
            ("WpaFlags", Value::U32(0)),
            ("RsnFlags", Value::U32(rsn)),
            ("Frequency", Value::U32(frequency)),
            ("HwAddress", "00:11:22:33:44:55".into()),
        ]),
    )])
}

fn profile_object() -> Settings {
    object([(PROFILE_INTERFACE, Props::new())])
}

fn wifi_profile(id: &str, uuid: &str, ssid: &str, key_mgmt: Option<&str>) -> Settings {
    let mut settings = object([
        (
            "connection",
            props([
                ("id", id.into()),
                ("uuid", uuid.into()),
                ("type", "802-11-wireless".into()),
            ]),
        ),
        (
            "802-11-wireless",
            props([("ssid", Value::Bytes(ssid.as_bytes().to_vec()))]),
        ),
    ]);
    if let Some(key) = key_mgmt {
        settings.insert(
            "802-11-wireless-security".into(),
            props([("key-mgmt", key.into())]),
        );
    }
    settings
}

fn ethernet_profile(id: &str, interface: &str) -> Settings {
    object([(
        "connection",
        props([
            ("id", id.into()),
            ("uuid", "eth-uuid".into()),
            ("type", "802-3-ethernet".into()),
            ("interface-name", interface.into()),
        ]),
    )])
}

fn bus_with(objects: Vec<(&str, Settings)>, profiles: Vec<(&str, Settings)>) -> FakeBus {
    let bus = FakeBus::default();
    bus.with(|f| {
        let mut all: Objects = objects.into_iter().map(|(p, o)| (p.to_owned(), o)).collect();
        for (path, settings) in profiles {
            all.insert(path.to_owned(), profile_object());
            f.settings.insert(path.to_owned(), settings);
        }
        f.objects = Some(all);
        f.permission = Some("yes".into());
    });
    bus
}

fn core_for(bus: &FakeBus) -> Core {
    let mut core = Core::new(Arc::new(bus.clone()), Some("alice".into()));
    core.start();
    core
}

/// Exécute les actions demandées sur le faux bus et rend leurs résultats au contrôleur, jusqu'à
/// ce qu'il n'en reste plus.
fn pump(core: &mut Core, bus: &FakeBus) -> Vec<Action> {
    let mut done = Vec::new();
    loop {
        let actions = core.take_actions();
        if actions.is_empty() {
            return done;
        }
        for (id, action) in actions {
            let result = perform(bus, &action);
            core.finish(id, result);
            done.push(action);
        }
    }
}

fn scenario() -> FakeBus {
    bus_with(
        vec![
            (MANAGER_PATH, manager("/active/1")),
            (ETH, ethernet(100, true, "/active/1", &["/profile/eth"])),
            (
                WLAN,
                wifi_device(30, "/", &["/ap/1", "/ap/2", "/ap/3", "/ap/4", "/ap/5"], "/"),
            ),
            ("/ap/1", access_point("Maison", 40, 0x100, 2412)),
            ("/ap/2", access_point("Maison", 80, 0x100, 5180)),
            ("/ap/3", access_point("Café", 90, 0, 2437)),
            ("/ap/4", access_point("", 70, 0x100, 2437)),
            ("/ap/5", access_point("Bureau", 60, 0x200, 5180)),
            (
                "/active/1",
                object([(
                    ACTIVE_INTERFACE,
                    props([
                        ("Connection", path("/profile/eth")),
                        ("Id", "Filaire  principal".into()),
                        ("Type", "802-3-ethernet".into()),
                        ("State", Value::U32(2)),
                    ]),
                )]),
            ),
            (
                "/ip4/1",
                object([(
                    IP4_INTERFACE,
                    props([
                        (
                            "AddressData",
                            Value::MapList(vec![props([
                                ("address", "192.168.1.5".into()),
                                ("prefix", Value::U32(24)),
                            ])]),
                        ),
                        ("Gateway", "192.168.1.1".into()),
                        (
                            "NameserverData",
                            Value::MapList(vec![props([("address", "1.1.1.1".into())])]),
                        ),
                    ]),
                )]),
            ),
        ],
        vec![
            ("/profile/eth", ethernet_profile("Filaire", "eth0")),
            (
                "/profile/maison",
                wifi_profile("Maison", "u-maison", "Maison", Some("wpa-psk")),
            ),
            (
                "/profile/loin",
                wifi_profile("Loin", "u-loin", "Loin", Some("wpa-psk")),
            ),
        ],
    )
}

fn key_of(core: &Core, name: &str) -> String {
    core.state()
        .networks
        .iter()
        .find(|n| n.name == name)
        .unwrap_or_else(|| panic!("réseau {name} absent"))
        .key
        .clone()
}

// ---------------------------------------------------------------- État

#[test]
fn service_absent_gives_empty_state() {
    let bus = FakeBus::default();
    let core = core_for(&bus);
    let state = core.state();
    assert!(!state.service_running);
    assert!(state.ethernet.is_empty() && state.networks.is_empty() && !state.wifi_present());
    assert!(!state.wifi_blocked);
}

#[test]
fn global_state_and_primary_connection() {
    let core = core_for(&scenario());
    let state = core.state();
    assert!(state.service_running && state.networking_enabled && state.wifi_enabled);
    assert_eq!(state.connectivity, Connectivity::Full);
    assert_eq!(state.primary, "Ethernet « Filaire principal »");
    assert_eq!(
        state.wifi_adapters,
        vec![Choice {
            value: WLAN.into(),
            label: "wlan0".into()
        }]
    );
    assert_eq!(state.wifi_adapter, WLAN);
}

#[test]
fn ethernet_item_connected_with_details() {
    let core = core_for(&scenario());
    let [item] = core.state().ethernet.as_slice() else {
        panic!("un port attendu");
    };
    assert_eq!(item.state, EthernetState::Connected);
    assert_eq!(item.status, "Connecté · 1 Gbit/s");
    assert_eq!(item.profile, "/profile/eth");
    assert_eq!(item.profiles.len(), 1);
    assert!(item.autoconnect && !item.metered);
    let labels: Vec<&str> = item.details.iter().map(|f| f.label.as_str()).collect();
    assert_eq!(
        labels,
        [
            "Adresse IPv4",
            "Passerelle IPv4",
            "DNS IPv4",
            "Adresse MAC",
            "Pilote"
        ]
    );
    assert_eq!(item.details[0].value, "192.168.1.5/24");
}

#[test]
fn ethernet_unplugged_and_unmanaged() {
    let bus = bus_with(
        vec![(MANAGER_PATH, manager("/")), (ETH, ethernet(30, false, "/", &[]))],
        vec![("/profile/eth", ethernet_profile("Filaire", "eth0"))],
    );
    let core = core_for(&bus);
    let item = &core.state().ethernet[0];
    assert_eq!(item.state, EthernetState::Unplugged);
    assert_eq!(item.status, "Câble débranché");
    // Port débranché : le profil réservé à son interface est retrouvé.
    assert_eq!(item.profile, "/profile/eth");

    bus.with(|f| {
        let objects = f.objects.as_mut().expect("objets");
        objects.insert(ETH.into(), ethernet(10, true, "/", &[]));
    });
    let mut core = core_for(&bus);
    core.refresh_now();
    assert_eq!(core.state().ethernet[0].state, EthernetState::Unmanaged);
}

#[test]
fn wifi_networks_are_grouped_ranked_and_labelled() {
    let core = core_for(&scenario());
    let names: Vec<&str> = core.state().networks.iter().map(|n| n.name.as_str()).collect();
    // Enregistré d'abord, puis par signal ; le réseau masqué est ignoré.
    assert_eq!(names, ["Maison", "Café", "Bureau"]);
    let maison = &core.state().networks[0];
    assert_eq!(maison.profile, "/profile/maison");
    assert_eq!(maison.security, Security::Wpa);
    assert_eq!(maison.bars, 4);
    assert!(maison.secured);
    // Le point d'accès le plus fort représente le réseau.
    assert_eq!(maison.status, "Enregistré · WPA / WPA2 · 5 GHz");
    let cafe = &core.state().networks[1];
    assert_eq!(
        (cafe.security, cafe.secured, cafe.status.as_str()),
        (Security::Open, false, "Ouvert · 2,4 GHz")
    );
    assert_eq!(core.state().networks[2].security, Security::Enterprise);
    // « Loin » est enregistré mais hors de portée.
    let saved: Vec<&str> = core
        .state()
        .saved_networks
        .iter()
        .map(|s| s.name.as_str())
        .collect();
    assert_eq!(saved, ["Loin"]);
}

#[test]
fn connected_wifi_comes_first_with_details() {
    let bus = scenario();
    bus.with(|f| {
        let objects = f.objects.as_mut().expect("objets");
        objects.insert(
            WLAN.into(),
            wifi_device(100, "/ap/2", &["/ap/1", "/ap/2", "/ap/3"], "/active/wifi"),
        );
        objects.insert(
            "/active/wifi".into(),
            object([(
                ACTIVE_INTERFACE,
                props([("Connection", path("/profile/maison")), ("State", Value::U32(2))]),
            )]),
        );
    });
    let core = core_for(&bus);
    let first = &core.state().networks[0];
    assert_eq!(
        (first.name.as_str(), first.state),
        ("Maison", LinkState::Connected)
    );
    assert!(first.status.starts_with("Connecté · "));
    let labels: Vec<&str> = first.details.iter().map(|f| f.label.as_str()).collect();
    assert!(labels.contains(&"Débit") && labels.contains(&"Adresse MAC"));
    // Connectée à ce réseau, la carte ne le range plus parmi les enregistrés.
    assert!(core.state().saved_networks.iter().all(|s| s.name != "Maison"));
}

#[test]
fn wifi_disabled_hides_networks() {
    let bus = scenario();
    bus.with(|f| {
        let manager = f
            .objects
            .as_mut()
            .expect("objets")
            .get_mut(MANAGER_PATH)
            .expect("racine");
        manager
            .get_mut(MANAGER_INTERFACE)
            .expect("interface")
            .insert("WirelessEnabled".into(), Value::Bool(false));
    });
    let core = core_for(&bus);
    assert!(core.state().networks.is_empty());
    assert!(!core.state().wifi_enabled);
}

#[test]
fn publish_only_when_changed() {
    let mut core = core_for(&scenario());
    assert!(core.publish().is_some());
    assert!(core.publish().is_none());
    core.clear_error();
    assert!(core.publish().is_none());
    core.refresh_now();
    assert!(core.publish().is_none());
}

#[test]
fn scan_requests_each_adapter_and_expires() {
    let bus = scenario();
    let mut core = core_for(&bus);
    assert!(core.state().scanning);
    let actions = pump(&mut core, &bus);
    assert_eq!(actions, vec![Action::RequestScan(WLAN.into())]);
    core.tick(Instant::now() + SCAN_TIMEOUT + Duration::from_secs(1));
    assert!(!core.state().scanning);
}

#[test]
fn scan_ends_when_last_scan_changes() {
    let bus = scenario();
    let mut core = core_for(&bus);
    assert!(core.state().scanning);
    bus.with(|f| {
        let wireless = f.objects.as_mut().expect("objets").get_mut(WLAN).expect("carte");
        wireless
            .get_mut(WIRELESS_INTERFACE)
            .expect("interface")
            .insert("LastScan".into(), Value::I64(2));
    });
    core.refresh_now();
    assert!(!core.state().scanning);
}

#[test]
fn signals_are_debounced_into_one_refresh() {
    let bus = scenario();
    let mut core = core_for(&bus);
    bus.with(|f| {
        let manager = f
            .objects
            .as_mut()
            .expect("objets")
            .get_mut(MANAGER_PATH)
            .expect("racine");
        manager
            .get_mut(MANAGER_INTERFACE)
            .expect("interface")
            .insert("Connectivity".into(), Value::U32(2));
    });
    core.handle_signal(Signal::Changed);
    core.handle_signal(Signal::Changed);
    assert_eq!(core.state().connectivity, Connectivity::Full);
    core.tick(Instant::now() + REFRESH_DELAY + Duration::from_millis(50));
    assert_eq!(core.state().connectivity, Connectivity::Portal);
}

// ---------------------------------------------------------------- Connexions Wi-Fi

#[test]
fn open_network_connects_without_prompt_and_without_system_permission() {
    let bus = scenario();
    bus.with(|f| f.permission = Some("no".into()));
    let mut core = core_for(&bus);
    pump(&mut core, &bus);
    let key = key_of(&core, "Café");
    core.connect_wifi(&key);
    assert!(core.state().prompt.is_none());
    let actions = core.take_actions();
    let [(
        _,
        Action::AddAndActivate {
            settings,
            device,
            specific,
        },
    )] = actions.as_slice()
    else {
        panic!("AddAndActivate attendu : {actions:?}");
    };
    assert_eq!((device.as_str(), specific.as_str()), (WLAN, "/ap/3"));
    assert_eq!(settings.text("connection", "id"), "Café");
    assert_eq!(settings.text("connection", "type"), "802-11-wireless");
    assert_eq!(
        settings.get("connection").and_then(|c| c.get("permissions")),
        Some(&Value::StrList(vec!["user:alice:".into()]))
    );
    assert_eq!(
        settings["802-11-wireless"]["ssid"],
        Value::Bytes("Café".as_bytes().to_vec())
    );
    assert!(!settings.contains_key("802-11-wireless-security"));
}

#[test]
fn system_permission_keeps_profile_shared() {
    let bus = scenario();
    let mut core = core_for(&bus);
    pump(&mut core, &bus);
    let key = key_of(&core, "Café");
    core.connect_wifi(&key);
    let actions = core.take_actions();
    let [(_, Action::AddAndActivate { settings, .. })] = actions.as_slice() else {
        panic!("AddAndActivate attendu");
    };
    assert!(!settings["connection"].contains_key("permissions"));
}

#[test]
fn secured_network_asks_for_password_then_validates_it() {
    let bus = scenario();
    let mut core = core_for(&bus);
    pump(&mut core, &bus);
    let key = key_of(&core, "Bureau");
    core.connect_wifi(&key);
    let prompt = core.state().prompt.clone().expect("saisie attendue");
    assert_eq!(
        (prompt.kind, prompt.title.as_str()),
        (PromptKind::Enterprise, "Bureau")
    );

    // Identifiant manquant.
    core.submit(&PromptInput {
        password: "x".into(),
        ..PromptInput::default()
    });
    assert_eq!(
        core.state().prompt.as_ref().and_then(|p| p.problem.as_deref()),
        Some("Saisissez votre identifiant.")
    );
    assert!(core.take_actions().is_empty());

    core.submit(&PromptInput {
        identity: " alice ".into(),
        password: "secret".into(),
        method: EapMethod::Ttls,
        domain: "example.org".into(),
        ..PromptInput::default()
    });
    assert!(core.state().prompt.is_none());
    let actions = core.take_actions();
    let [(
        _,
        Action::AddAndActivate {
            settings, specific, ..
        },
    )] = actions.as_slice()
    else {
        panic!("AddAndActivate attendu");
    };
    assert_eq!(specific, "/ap/5");
    assert_eq!(settings.text("802-11-wireless-security", "key-mgmt"), "wpa-eap");
    let eap = &settings["802-1x"];
    assert_eq!(eap["identity"], Value::from("alice"));
    assert_eq!(eap["eap"], Value::StrList(vec!["ttls".into()]));
    assert_eq!(eap["phase2-auth"], Value::from("pap"));
    assert_eq!(eap["system-ca-certs"], Value::Bool(true));
    assert_eq!(eap["domain-suffix-match"], Value::from("example.org"));
}

#[test]
fn wpa_password_length_is_checked() {
    let prompt = Prompt {
        kind: PromptKind::Password,
        title: "x".into(),
        security: Security::Wpa,
        message: String::new(),
        problem: None,
    };
    let input = |password: &str| PromptInput {
        password: password.into(),
        ..PromptInput::default()
    };
    let message = Err("Le mot de passe doit contenir de 8 à 63 caractères.".to_owned());
    assert_eq!(prompt.check(&input("court")), message);
    assert_eq!(prompt.check(&input(&"g".repeat(64))), message);
    assert_eq!(prompt.check(&input(&"a".repeat(63))), Ok(()));
    assert_eq!(prompt.check(&input("12345678")), Ok(()));
    // Clé hexadécimale de 64 caractères.
    assert_eq!(prompt.check(&input(&"ab".repeat(32))), Ok(()));
    let wep = Prompt {
        security: Security::Wep,
        ..prompt
    };
    assert_eq!(
        wep.check(&input("")),
        Err("Saisissez le mot de passe.".to_owned())
    );
}

#[test]
fn hidden_network_is_validated_and_marked_hidden() {
    let bus = scenario();
    let mut core = core_for(&bus);
    pump(&mut core, &bus);
    core.ask_hidden_network();
    let prompt = core.state().prompt.clone().expect("saisie attendue");
    assert_eq!(
        (prompt.kind, prompt.title.as_str()),
        (PromptKind::Hidden, "Réseau masqué")
    );

    core.submit(&PromptInput::default());
    assert_eq!(
        core.state().prompt.as_ref().and_then(|p| p.problem.as_deref()),
        Some("Le nom du réseau doit contenir de 1 à 32 octets.")
    );
    core.submit(&PromptInput {
        ssid: "x".repeat(33),
        ..PromptInput::default()
    });
    assert!(core.state().prompt.as_ref().is_some_and(|p| p.problem.is_some()));

    core.submit(&PromptInput {
        ssid: "Secret".into(),
        security: Security::Wpa,
        password: "motdepasse".into(),
        ..PromptInput::default()
    });
    let actions = core.take_actions();
    let [(
        _,
        Action::AddAndActivate {
            settings, specific, ..
        },
    )] = actions.as_slice()
    else {
        panic!("AddAndActivate attendu");
    };
    assert_eq!(specific, NO_PATH);
    assert_eq!(settings["802-11-wireless"]["hidden"], Value::Bool(true));
    assert_eq!(
        settings["802-11-wireless-security"]["psk"],
        Value::from("motdepasse")
    );
}

#[test]
fn saved_network_activates_its_profile() {
    let bus = scenario();
    let mut core = core_for(&bus);
    pump(&mut core, &bus);
    let key = key_of(&core, "Maison");
    core.connect_wifi(&key);
    assert!(core.state().prompt.is_none());
    let actions = pump(&mut core, &bus);
    assert_eq!(
        actions,
        vec![Action::Activate {
            profile: "/profile/maison".into(),
            device: WLAN.into(),
            specific: "/ap/2".into()
        }]
    );
}

#[test]
fn failed_attempt_removes_created_profile_and_asks_again() {
    let bus = scenario();
    let mut core = core_for(&bus);
    pump(&mut core, &bus);
    let key = key_of(&core, "Bureau");
    core.connect_wifi(&key);
    core.submit(&PromptInput {
        identity: "alice".into(),
        password: "x".into(),
        ..PromptInput::default()
    });
    let actions = core.take_actions();
    let [(id, Action::AddAndActivate { settings, .. })] = actions.as_slice() else {
        panic!("AddAndActivate attendu");
    };
    let uuid = settings.text("connection", "uuid");
    assert_eq!(uuid.len(), 36);
    // NetworkManager a créé le profil puis l'essai échoue : mot de passe refusé.
    bus.with(|f| {
        let objects = f.objects.as_mut().expect("objets");
        objects.insert("/profile/essai".into(), profile_object());
        let mut created = wifi_profile("Bureau", &uuid, "Bureau", Some("wpa-eap"));
        created
            .get_mut("connection")
            .expect("section")
            .insert("uuid".into(), uuid.as_str().into());
        f.settings.insert("/profile/essai".into(), created);
    });
    core.finish(*id, Ok(Some("/active/new".into())));
    core.handle_signal(Signal::DeviceState {
        device: WLAN.into(),
        state: 120,
        reason: 8,
    });
    let removals = pump(&mut core, &bus);
    assert_eq!(removals, vec![Action::Remove("/profile/essai".into())]);
    let prompt = core.state().prompt.clone().expect("nouvelle saisie");
    assert_eq!(prompt.kind, PromptKind::Enterprise);
    assert_eq!(
        prompt.message,
        "La connexion a échoué : vérifiez le mot de passe."
    );
}

#[test]
fn failed_attempt_without_secret_reason_reports_error() {
    let bus = scenario();
    let mut core = core_for(&bus);
    pump(&mut core, &bus);
    let key = key_of(&core, "Maison");
    core.connect_wifi(&key);
    core.handle_signal(Signal::DeviceState {
        device: WLAN.into(),
        state: 120,
        reason: 15,
    });
    assert_eq!(
        core.state().error.as_deref(),
        Some("Impossible de se connecter à « Maison » : le serveur DHCP ne répond pas.")
    );
    assert!(core.state().prompt.is_none());
}

#[test]
fn wrong_password_on_saved_profile_updates_it_then_retries() {
    let bus = scenario();
    let mut core = core_for(&bus);
    pump(&mut core, &bus);
    let key = key_of(&core, "Maison");
    core.connect_wifi(&key);
    pump(&mut core, &bus);
    // Mot de passe refusé : une saisie s'ouvre pour corriger le profil.
    core.handle_signal(Signal::DeviceState {
        device: WLAN.into(),
        state: 120,
        reason: 7,
    });
    assert!(core.state().prompt.is_some());
    bus.with(|f| {
        f.secrets.insert(
            ("/profile/maison".into(), "802-11-wireless-security".into()),
            props([("psk", "ancien".into()), ("auth-alg", "open".into())]),
        );
    });
    core.submit(&PromptInput {
        password: "nouveaumdp".into(),
        ..PromptInput::default()
    });
    let actions = pump(&mut core, &bus);
    assert!(matches!(
        actions.as_slice(),
        [Action::Update { .. }, Action::Activate { .. }]
    ));
    let (profile, written) = bus.with(|f| f.updated[0].clone());
    assert_eq!(profile, "/profile/maison");
    let security = &written["802-11-wireless-security"];
    assert_eq!(security["psk"], Value::from("nouveaumdp"));
    assert_eq!(security["key-mgmt"], Value::from("wpa-psk"));
    // Le secret enregistré absent de la saisie est conservé.
    assert_eq!(security["auth-alg"], Value::from("open"));
}

#[test]
fn denied_action_is_reported_in_french() {
    let bus = scenario();
    let mut core = core_for(&bus);
    pump(&mut core, &bus);
    bus.with(|f| {
        f.failures.insert(
            "remove",
            NmError::new(
                "org.freedesktop.NetworkManager.Settings.PermissionDenied",
                "refusé",
            ),
        );
    });
    core.forget("/profile/loin");
    pump(&mut core, &bus);
    assert_eq!(
        core.state().error.as_deref(),
        Some("Impossible de supprimer le profil : autorisation refusée par le système.")
    );
    core.clear_error();
    assert!(core.state().error.is_none());
}

#[test]
fn other_errors_keep_the_message() {
    let bus = scenario();
    let mut core = core_for(&bus);
    pump(&mut core, &bus);
    bus.with(|f| {
        f.failures
            .insert("networking", NmError::new("org.x.Failed", "boum"));
    });
    core.set_networking_enabled(false);
    pump(&mut core, &bus);
    assert_eq!(
        core.state().error.as_deref(),
        Some("Impossible de modifier l'état du réseau : boum")
    );
}

// ---------------------------------------------------------------- Ethernet, VPN, profils

#[test]
fn ethernet_connect_reuses_existing_profile() {
    let bus = scenario();
    let mut core = core_for(&bus);
    pump(&mut core, &bus);
    core.connect_ethernet(ETH, "");
    let actions = pump(&mut core, &bus);
    assert_eq!(
        actions,
        vec![Action::Activate {
            profile: "/profile/eth".into(),
            device: ETH.into(),
            specific: NO_PATH.into()
        }]
    );
}

#[test]
fn ethernet_connect_creates_profile_when_none() {
    let bus = bus_with(
        vec![(MANAGER_PATH, manager("/")), (ETH, ethernet(30, true, "/", &[]))],
        vec![],
    );
    let mut core = core_for(&bus);
    core.connect_ethernet(ETH, "");
    let actions = core.take_actions();
    let [(_, Action::AddAndActivate { settings, .. })] = actions.as_slice() else {
        panic!("AddAndActivate attendu");
    };
    assert_eq!(settings.text("connection", "id"), "Ethernet eth0");
    assert_eq!(settings.text("connection", "interface-name"), "eth0");
}

#[test]
fn disconnect_and_forget_send_the_right_actions() {
    let bus = scenario();
    let mut core = core_for(&bus);
    pump(&mut core, &bus);
    core.disconnect_device(ETH);
    core.forget("/profile/loin");
    let actions = pump(&mut core, &bus);
    assert_eq!(
        actions,
        vec![
            Action::DisconnectDevice(ETH.into()),
            Action::Remove("/profile/loin".into())
        ]
    );
}

#[test]
fn autoconnect_and_metered_rewrite_the_profile() {
    let bus = scenario();
    let mut core = core_for(&bus);
    pump(&mut core, &bus);
    core.set_autoconnect("/profile/maison", false);
    core.set_metered("/profile/maison", true);
    core.set_autoconnect("/profile/inconnu", true);
    pump(&mut core, &bus);
    let updates = bus.with(|f| f.updated.clone());
    assert_eq!(updates.len(), 2);
    assert_eq!(updates[0].1["connection"]["autoconnect"], Value::Bool(false));
    assert_eq!(updates[1].1["connection"]["metered"], Value::I32(1));
}

#[test]
fn update_refuses_unknown_values_and_keeps_stored_secrets() {
    let bus = scenario();
    bus.with(|f| {
        f.secrets.insert(
            ("/p".into(), "802-1x".into()),
            props([("password", "enregistré".into()), ("pin", "1234".into())]),
        );
    });
    let mut settings = Settings::new();
    settings.insert("802-1x".into(), props([("password", "nouveau".into())]));
    let result = perform(
        &bus,
        &Action::Update {
            profile: "/p".into(),
            settings: settings.clone(),
        },
    );
    assert_eq!(result, Ok(None));
    let written = bus.with(|f| f.updated[0].1.clone());
    assert_eq!(written["802-1x"]["password"], Value::from("nouveau"));
    assert_eq!(written["802-1x"]["pin"], Value::from("1234"));

    settings.insert("ipv4".into(), props([("route-metric", Value::Unknown)]));
    let before = bus.calls().len();
    let error = perform(
        &bus,
        &Action::Update {
            profile: "/p".into(),
            settings,
        },
    )
    .expect_err("refus");
    assert!(error.message.contains("nmcli"));
    assert_eq!(bus.calls().len(), before, "rien ne doit être écrit");
}

#[test]
fn missing_secrets_do_not_block_update() {
    let bus = scenario();
    let mut settings = Settings::new();
    settings.insert("vpn".into(), props([("service-type", "org.x".into())]));
    assert_eq!(
        perform(
            &bus,
            &Action::Update {
                profile: "/p".into(),
                settings
            }
        ),
        Ok(None)
    );
}

#[test]
fn vpn_items_and_failure_reporting() {
    let bus = scenario();
    bus.with(|f| {
        let objects = f.objects.as_mut().expect("objets");
        objects.insert("/profile/vpn".into(), profile_object());
        objects.insert(
            "/active/vpn".into(),
            object([(
                ACTIVE_INTERFACE,
                props([("Connection", path("/profile/vpn")), ("State", Value::U32(1))]),
            )]),
        );
        f.settings.insert(
            "/profile/vpn".into(),
            object([(
                "connection",
                props([
                    ("id", "Travail".into()),
                    ("uuid", "v".into()),
                    ("type", "wireguard".into()),
                ]),
            )]),
        );
    });
    let mut core = core_for(&bus);
    let vpn = &core.state().vpns[0];
    assert_eq!(
        (vpn.state, vpn.status.as_str()),
        (LinkState::Connecting, "WireGuard · Connexion…")
    );

    core.set_vpn_active("/profile/vpn", false);
    core.set_vpn_active("/profile/vpn", true);
    pump(&mut core, &bus);
    // La connexion démarrée est suivie : son échec est signalé.
    core.handle_signal(Signal::ActiveState {
        active: "/active/new".into(),
        state: 4,
        reason: 9,
    });
    assert_eq!(
        core.state().error.as_deref(),
        Some("Le VPN « Travail » n'a pas pu démarrer : identifiants manquants ou refusés (à enregistrer avec nmcli).")
    );
}

#[test]
fn applying_ip_to_used_profile_updates_then_reactivates() {
    let bus = scenario();
    let mut core = core_for(&bus);
    pump(&mut core, &bus);
    let mut form = core.state().ip_form("/profile/eth");
    assert_eq!(form.ipv4.method, "auto");
    form.ipv4 = super::IpFamilyForm {
        method: "manual".into(),
        address: "192.168.1.50".into(),
        prefix: "255.255.255.0".into(),
        gateway: "192.168.1.1".into(),
        dns: "1.1.1.1".into(),
    };
    assert_eq!(core.state().check_ip("/profile/eth", &form), Ok(()));
    core.apply_ip("/profile/eth", ETH, &form);
    let actions = pump(&mut core, &bus);
    assert!(matches!(
        actions.as_slice(),
        [Action::Update { .. }, Action::Activate { .. }]
    ));
}

#[test]
fn applying_invalid_ip_reports_without_calling_the_bus() {
    let bus = scenario();
    let mut core = core_for(&bus);
    pump(&mut core, &bus);
    let mut form = core.state().ip_form("/profile/eth");
    form.ipv4.method = "manual".into();
    form.ipv4.address = "pas une adresse".into();
    assert_eq!(
        core.state().check_ip("/profile/eth", &form),
        Err("IPv4 : adresse invalide.".into())
    );
    core.apply_ip("/profile/eth", ETH, &form);
    assert_eq!(core.state().error.as_deref(), Some("IPv4 : adresse invalide."));
    assert!(core.take_actions().is_empty());
}

#[test]
fn applying_ip_without_profile_adds_one_and_activates_it() {
    let bus = bus_with(
        vec![(MANAGER_PATH, manager("/")), (ETH, ethernet(30, true, "/", &[]))],
        vec![],
    );
    let mut core = core_for(&bus);
    let mut form: IpForm = core.state().ip_form("");
    form.ipv4.method = "disabled".into();
    core.apply_ip("", ETH, &form);
    let actions = pump(&mut core, &bus);
    assert!(matches!(
        actions.as_slice(),
        [Action::Add(_), Action::Activate { profile, .. }] if profile == "/profile/new"
    ));
}

#[test]
fn uuids_are_well_formed_and_distinct() {
    let bus = scenario();
    let mut core = core_for(&bus);
    pump(&mut core, &bus);
    let mut seen = Vec::new();
    for _ in 0..3 {
        core.connect_ethernet(ETH, "/profile/eth");
        core.disconnect_device(ETH);
        let _ = core.take_actions();
        let mut p = BTreeMap::new();
        core.connect_ethernet("/dev/none", "");
        for (_, a) in core.take_actions() {
            if let Action::AddAndActivate { settings, .. } = a {
                p.insert(0, settings.text("connection", "uuid"));
            }
        }
        seen.extend(p.into_values());
    }
    for uuid in &seen {
        let parts: Vec<&str> = uuid.split('-').collect();
        assert_eq!(
            parts.iter().map(|p| p.len()).collect::<Vec<_>>(),
            [8, 4, 4, 4, 12]
        );
        assert!(parts[2].starts_with('4'));
        assert!(uuid.chars().all(|c| c == '-' || c.is_ascii_hexdigit()));
    }
    seen.dedup();
    assert_eq!(seen.len(), 3);
}

#[test]
fn speed_labels() {
    // Via un port 2,5 Gbit/s et 100 Mbit/s.
    for (speed, expected) in [(2500, "Connecté · 2,5 Gbit/s"), (100, "Connecté · 100 Mbit/s")] {
        let bus = scenario();
        bus.with(|f| {
            let eth = f.objects.as_mut().expect("objets").get_mut(ETH).expect("port");
            eth.get_mut(WIRED_INTERFACE)
                .expect("interface")
                .insert("Speed".into(), Value::U32(speed));
        });
        assert_eq!(core_for(&bus).state().ethernet[0].status, expected);
    }
}

// ---------------------------------------------------------------- Client complet

fn wait_for(
    receiver: &mpsc::Receiver<Snapshot>,
    mut predicate: impl FnMut(&NetworkState) -> bool,
) -> Snapshot {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        let snapshot = receiver.recv_timeout(left).expect("instantané attendu");
        if predicate(&snapshot) {
            return snapshot;
        }
    }
}

use super::Snapshot;

#[test]
fn client_publishes_state_runs_commands_and_follows_signals() {
    let bus = scenario();
    let (tx, rx) = mpsc::channel();
    let (client, signals) =
        NetworkClient::start_with_bus(Arc::new(bus.clone()), Some("alice".into()), move |snapshot| {
            let _ = tx.send(snapshot);
        });
    let first = wait_for(&rx, |s| s.service_running);
    assert_eq!(first.networks.len(), 3);
    assert_eq!(client.state().networks.len(), 3);

    client.forget("/profile/loin");
    for _ in 0..50 {
        if bus.calls().iter().any(|c| c == "remove /profile/loin") {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(bus.calls().iter().any(|c| c == "remove /profile/loin"));

    // Un signal provoque une relecture, regroupée par le délai.
    bus.with(|f| {
        let manager = f
            .objects
            .as_mut()
            .expect("objets")
            .get_mut(MANAGER_PATH)
            .expect("racine");
        manager
            .get_mut(MANAGER_INTERFACE)
            .expect("interface")
            .insert("Connectivity".into(), Value::U32(3));
    });
    signals.send(Signal::Changed).expect("canal ouvert");
    let state = wait_for(&rx, |s| s.connectivity == Connectivity::Limited);
    assert_eq!(state.connectivity, Connectivity::Limited);
}

/// Lecture seule sur le vrai bus système : `cargo test -p opela -- --ignored network`.
#[test]
#[ignore = "nécessite le bus système (et, pour la lecture complète, NetworkManager)"]
fn real_system_bus_read_only() {
    let bus = super::SystemBus::connect().expect("bus système");
    match bus.objects() {
        Ok(objects) => {
            assert!(
                objects.contains_key(MANAGER_PATH),
                "racine de NetworkManager absente"
            );
            for path in objects
                .iter()
                .filter(|(_, o)| o.contains_key(PROFILE_INTERFACE))
                .map(|(p, _)| p)
            {
                bus.settings(path).expect("profil lisible");
            }
        }
        Err(error) => assert!(error.is_service_missing(), "erreur inattendue : {error:?}"),
    }
}

//! Types échangés avec BlueZ, indépendants de D-Bus : le transport convertit les valeurs D-Bus en
//! [`PropValue`], et ce module en tire les adaptateurs et les appareils.

use std::collections::HashMap;
use std::fmt;

/// Valeur d'une propriété BlueZ (`a{sv}`), réduite aux types dont Opela se sert.
#[derive(Debug, Clone, PartialEq)]
pub enum PropValue {
    Bool(bool),
    Str(String),
    U8(u8),
    I16(i16),
    U32(u32),
    Path(String),
    Other,
}

/// Propriétés d'une interface.
pub type Props = HashMap<String, PropValue>;
/// Interfaces d'un objet BlueZ : nom d'interface → propriétés.
pub type Interfaces = HashMap<String, Props>;
/// Réponse de `GetManagedObjects` : chemin d'objet → interfaces.
pub type ManagedObjects = HashMap<String, Interfaces>;

pub const ADAPTER_INTERFACE: &str = "org.bluez.Adapter1";
pub const DEVICE_INTERFACE: &str = "org.bluez.Device1";
pub const BATTERY_INTERFACE: &str = "org.bluez.Battery1";

pub const ERROR_IN_PROGRESS: &str = "org.bluez.Error.InProgress";
pub const ERROR_AUTHENTICATION_CANCELED: &str = "org.bluez.Error.AuthenticationCanceled";

/// Erreur renvoyée par BlueZ ou par le bus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BusError {
    /// Nom D-Bus de l'erreur, par exemple `org.bluez.Error.Failed`.
    pub name: String,
    pub message: String,
}

impl BusError {
    pub fn new(name: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            message: message.into(),
        }
    }

    /// Erreur générique `org.freedesktop.DBus.Error.Failed`.
    pub fn failed(message: impl Into<String>) -> Self {
        Self::new("org.freedesktop.DBus.Error.Failed", message)
    }
}

impl fmt::Display for BusError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for BusError {}

/// Contrôleur Bluetooth de la machine (`org.bluez.Adapter1`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Adapter {
    pub path: String,
    pub address: String,
    pub name: String,
    pub powered: bool,
    /// Visible des autres appareils.
    pub discoverable: bool,
    /// Accepte les appairages entrants.
    pub pairable: bool,
    /// Recherche en cours.
    pub discovering: bool,
}

/// Appareil connu ou détecté (`org.bluez.Device1`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Device {
    pub path: String,
    pub adapter: String,
    pub address: String,
    pub name: String,
    /// Nom d'icône freedesktop, par exemple « audio-headset ».
    pub icon: String,
    pub paired: bool,
    pub trusted: bool,
    pub blocked: bool,
    pub connected: bool,
    /// Force du signal, présente pendant la recherche.
    pub rssi: Option<i16>,
    /// Niveau de batterie en % (`org.bluez.Battery1`).
    pub battery: Option<u8>,
    /// Faux si « name » n'est que l'adresse.
    pub named: bool,
}

fn boolean(props: &Props, key: &str) -> bool {
    matches!(props.get(key), Some(PropValue::Bool(true)))
}

fn string(props: &Props, key: &str) -> String {
    match props.get(key) {
        Some(PropValue::Str(s) | PropValue::Path(s)) => s.clone(),
        _ => String::new(),
    }
}

/// Construit un adaptateur depuis les propriétés de `org.bluez.Adapter1`.
pub fn adapter_from(path: &str, props: &Props) -> Adapter {
    Adapter {
        path: path.to_owned(),
        address: string(props, "Address"),
        name: string(props, "Alias"),
        powered: boolean(props, "Powered"),
        discoverable: boolean(props, "Discoverable"),
        pairable: boolean(props, "Pairable"),
        discovering: boolean(props, "Discovering"),
    }
}

/// Construit un appareil depuis les propriétés de `org.bluez.Device1`.
pub fn device_from(path: &str, props: &Props) -> Device {
    Device {
        path: path.to_owned(),
        adapter: string(props, "Adapter"),
        address: string(props, "Address"),
        name: string(props, "Alias"),
        icon: string(props, "Icon"),
        paired: boolean(props, "Paired"),
        trusted: boolean(props, "Trusted"),
        blocked: boolean(props, "Blocked"),
        connected: boolean(props, "Connected"),
        rssi: match props.get("RSSI") {
            Some(PropValue::I16(r)) => Some(*r),
            _ => None,
        },
        battery: None,
        named: props.contains_key("Name"),
    }
}

/// Les adaptateurs d'une réponse `GetManagedObjects`, triés par chemin.
pub fn adapters_from(objects: &ManagedObjects) -> Vec<Adapter> {
    let mut found: Vec<Adapter> = objects
        .iter()
        .filter_map(|(path, ifaces)| {
            ifaces
                .get(ADAPTER_INTERFACE)
                .map(|props| adapter_from(path, props))
        })
        .collect();
    found.sort_by(|a, b| a.path.cmp(&b.path));
    found
}

/// Les appareils d'une réponse `GetManagedObjects`, triés par chemin, avec leur batterie.
pub fn devices_from(objects: &ManagedObjects) -> Vec<Device> {
    let mut found: Vec<Device> = objects
        .iter()
        .filter_map(|(path, ifaces)| {
            let props = ifaces.get(DEVICE_INTERFACE)?;
            let mut device = device_from(path, props);
            if let Some(PropValue::U8(level)) = ifaces
                .get(BATTERY_INTERFACE)
                .and_then(|battery| battery.get("Percentage"))
            {
                device.battery = Some(*level);
            }
            Some(device)
        })
        .collect();
    found.sort_by(|a, b| a.path.cmp(&b.path));
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn props(pairs: &[(&str, PropValue)]) -> Props {
        pairs.iter().map(|(k, v)| ((*k).to_owned(), v.clone())).collect()
    }

    #[test]
    fn parses_objects() {
        let mut objects = ManagedObjects::new();
        objects.insert(
            "/org/bluez/hci0".into(),
            Interfaces::from([(
                ADAPTER_INTERFACE.into(),
                props(&[
                    ("Alias", PropValue::Str("pc".into())),
                    ("Powered", PropValue::Bool(true)),
                ]),
            )]),
        );
        objects.insert(
            "/org/bluez/hci0/dev_A".into(),
            Interfaces::from([
                (
                    DEVICE_INTERFACE.into(),
                    props(&[
                        ("Adapter", PropValue::Path("/org/bluez/hci0".into())),
                        ("Alias", PropValue::Str("Casque".into())),
                        ("Name", PropValue::Str("Casque".into())),
                        ("RSSI", PropValue::I16(-50)),
                        ("Connected", PropValue::Bool(true)),
                    ]),
                ),
                (
                    BATTERY_INTERFACE.into(),
                    props(&[("Percentage", PropValue::U8(78))]),
                ),
            ]),
        );
        let adapters = adapters_from(&objects);
        assert_eq!(adapters.len(), 1);
        assert!(adapters[0].powered && !adapters[0].discoverable);
        assert_eq!(adapters[0].name, "pc");

        let devices = devices_from(&objects);
        assert_eq!(devices.len(), 1);
        let d = &devices[0];
        assert_eq!(d.adapter, "/org/bluez/hci0");
        assert_eq!(d.rssi, Some(-50));
        assert_eq!(d.battery, Some(78));
        assert!(d.named && d.connected && !d.paired);
    }

    #[test]
    fn unnamed_device_without_rssi() {
        let d = device_from("/x", &props(&[("Alias", PropValue::Str("AA-BB".into()))]));
        assert!(!d.named);
        assert_eq!(d.rssi, None);
    }
}

//! Implémentation de [`NetworkBus`] sur le bus système avec zbus (API bloquante).

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use std::thread;

use zbus::blocking::{Connection, MessageIterator, Proxy};
use zbus::message::Type;
use zbus::proxy::MethodFlags;
use zbus::zvariant::{Array, ObjectPath, OwnedObjectPath, OwnedValue, Value as ZValue};
use zbus::{DBusError, MatchRule};

use super::model::{
    NetworkBus, NmError, NmResult, Objects, Props, Settings, Signal, Value, ACTIVE_INTERFACE,
    DEVICE_INTERFACE, MANAGER_INTERFACE, MANAGER_PATH, PROFILE_INTERFACE, SERVICE,
};

const OBJECT_MANAGER_PATH: &str = "/org/freedesktop";
const OBJECT_MANAGER_INTERFACE: &str = "org.freedesktop.DBus.ObjectManager";
const PROPERTIES_INTERFACE: &str = "org.freedesktop.DBus.Properties";
const SETTINGS_PATH: &str = "/org/freedesktop/NetworkManager/Settings";
const SETTINGS_INTERFACE: &str = "org.freedesktop.NetworkManager.Settings";

type ZSettings = HashMap<String, HashMap<String, ZValue<'static>>>;

fn map_error(error: zbus::Error) -> NmError {
    match error {
        zbus::Error::MethodError(name, description, _) => {
            NmError::new(name.as_str(), description.unwrap_or_default())
        }
        zbus::Error::FDO(error) => NmError::new(error.name().to_string(), error.to_string()),
        other => NmError::local(other.to_string()),
    }
}

// ---------------------------------------------------------------- Conversions

fn convert(value: &ZValue<'_>) -> Value {
    match value {
        ZValue::Bool(v) => Value::Bool(*v),
        ZValue::U8(v) => Value::U8(*v),
        ZValue::I16(v) => Value::I32(i32::from(*v)),
        ZValue::U16(v) => Value::U32(u32::from(*v)),
        ZValue::I32(v) => Value::I32(*v),
        ZValue::U32(v) => Value::U32(*v),
        ZValue::I64(v) => Value::I64(*v),
        ZValue::U64(v) => Value::U64(*v),
        ZValue::Str(v) => Value::Str(v.to_string()),
        ZValue::ObjectPath(v) => Value::Path(v.to_string()),
        ZValue::Value(inner) => convert(inner),
        ZValue::Array(array) => convert_array(array),
        ZValue::Dict(dict) => {
            let signature = dict.signature().to_string();
            if signature == "a{sv}" {
                let mut props = Props::new();
                for (key, value) in dict.iter() {
                    match key {
                        ZValue::Str(key) => {
                            props.insert(key.to_string(), convert(value));
                        }
                        _ => return Value::Unknown,
                    }
                }
                Value::Map(props)
            } else if signature == "a{ss}" {
                let mut map = BTreeMap::new();
                for (key, value) in dict.iter() {
                    match (key, value) {
                        (ZValue::Str(key), ZValue::Str(value)) => {
                            map.insert(key.to_string(), value.to_string());
                        }
                        _ => return Value::Unknown,
                    }
                }
                Value::StrMap(map)
            } else {
                Value::Unknown
            }
        }
        _ => Value::Unknown,
    }
}

fn convert_array(array: &Array<'_>) -> Value {
    let items = array.inner();
    let all = |f: &dyn Fn(&ZValue<'_>) -> bool| items.iter().all(f);
    match array.element_signature().to_string().as_str() {
        "y" => Value::Bytes(
            items
                .iter()
                .filter_map(|item| match item {
                    ZValue::U8(v) => Some(*v),
                    _ => None,
                })
                .collect(),
        ),
        "s" => Value::StrList(
            items
                .iter()
                .filter_map(|item| match item {
                    ZValue::Str(v) => Some(v.to_string()),
                    _ => None,
                })
                .collect(),
        ),
        "o" => Value::PathList(
            items
                .iter()
                .filter_map(|item| match item {
                    ZValue::ObjectPath(v) => Some(v.to_string()),
                    _ => None,
                })
                .collect(),
        ),
        "u" => Value::UintList(
            items
                .iter()
                .filter_map(|item| match item {
                    ZValue::U32(v) => Some(*v),
                    _ => None,
                })
                .collect(),
        ),
        "ay" => {
            if !all(&|item| matches!(item, ZValue::Array(_))) {
                return Value::Unknown;
            }
            Value::BytesList(
                items
                    .iter()
                    .map(|item| match convert(item) {
                        Value::Bytes(bytes) => bytes,
                        _ => Vec::new(),
                    })
                    .collect(),
            )
        }
        "a{sv}" => Value::MapList(
            items
                .iter()
                .filter_map(|item| match convert(item) {
                    Value::Map(map) => Some(map),
                    _ => None,
                })
                .collect(),
        ),
        _ => Value::Unknown,
    }
}

fn convert_properties(map: HashMap<String, OwnedValue>) -> Props {
    map.into_iter()
        .map(|(key, value)| (key, convert(&value)))
        .collect()
}

fn path_value(path: &str) -> NmResult<ZValue<'static>> {
    ObjectPath::try_from(path.to_owned())
        .map(ZValue::ObjectPath)
        .map_err(|_| NmError::local(format!("Chemin D-Bus invalide : {path}")))
}

fn to_z(value: &Value) -> NmResult<ZValue<'static>> {
    Ok(match value {
        Value::Bool(v) => ZValue::from(*v),
        Value::U8(v) => ZValue::from(*v),
        Value::U32(v) => ZValue::from(*v),
        Value::I32(v) => ZValue::from(*v),
        Value::U64(v) => ZValue::from(*v),
        Value::I64(v) => ZValue::from(*v),
        Value::Str(v) => ZValue::from(v.clone()),
        Value::Path(v) => path_value(v)?,
        Value::Bytes(v) => ZValue::from(v.clone()),
        Value::StrList(v) => ZValue::from(v.clone()),
        Value::PathList(v) => {
            let paths = v
                .iter()
                .map(|path| {
                    ObjectPath::try_from(path.clone())
                        .map_err(|_| NmError::local(format!("Chemin D-Bus invalide : {path}")))
                })
                .collect::<NmResult<Vec<_>>>()?;
            ZValue::from(paths)
        }
        Value::UintList(v) => ZValue::from(v.clone()),
        Value::BytesList(v) => ZValue::from(v.clone()),
        Value::StrMap(v) => ZValue::from(
            v.iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect::<HashMap<_, _>>(),
        ),
        Value::Map(v) => ZValue::from(to_z_props(v)?),
        Value::MapList(v) => {
            let maps = v.iter().map(to_z_props).collect::<NmResult<Vec<_>>>()?;
            ZValue::from(maps)
        }
        Value::Unknown => return Err(NmError::local("Valeur d'un type inconnu")),
    })
}

fn to_z_props(props: &Props) -> NmResult<HashMap<String, ZValue<'static>>> {
    props
        .iter()
        .map(|(key, value)| Ok((key.clone(), to_z(value)?)))
        .collect()
}

fn to_z_settings(settings: &Settings) -> NmResult<ZSettings> {
    settings
        .iter()
        .map(|(name, section)| Ok((name.clone(), to_z_props(section)?)))
        .collect()
}

// ---------------------------------------------------------------- Bus

/// NetworkManager sur le bus système.
pub struct SystemBus {
    connection: Connection,
}

impl SystemBus {
    /// Se connecte au bus système (NetworkManager peut ne pas tourner : les lectures échouent alors
    /// avec une erreur, sans attendre).
    pub fn connect() -> NmResult<Self> {
        let connection = Connection::system().map_err(map_error)?;
        Ok(Self { connection })
    }

    fn proxy(&self, path: &str, interface: &str) -> NmResult<Proxy<'static>> {
        zbus::blocking::proxy::Builder::new(&self.connection)
            .destination(SERVICE)
            .and_then(|b| b.path(path.to_owned()))
            .and_then(|b| b.interface(interface.to_owned()))
            .map(|b| b.cache_properties(zbus::proxy::CacheProperties::No))
            .and_then(zbus::blocking::proxy::Builder::build)
            .map_err(map_error)
    }

    /// Appel sans démarrage à la demande du service ; les actions autorisent l'authentification
    /// interactive (polkit).
    fn call<B, R>(
        &self,
        path: &str,
        interface: &str,
        method: &str,
        body: &B,
        interactive: bool,
    ) -> NmResult<R>
    where
        B: zbus::export::serde::Serialize + zbus::zvariant::DynamicType,
        R: for<'d> zbus::zvariant::DynamicDeserialize<'d>,
    {
        let proxy = self.proxy(path, interface)?;
        let flags = if interactive {
            MethodFlags::NoAutoStart | MethodFlags::AllowInteractiveAuth
        } else {
            MethodFlags::NoAutoStart.into()
        };
        proxy
            .call_with_flags::<_, _, R>(method, flags, body)
            .map_err(map_error)?
            .ok_or_else(|| NmError::local("Réponse absente de NetworkManager"))
    }

    fn act<B, R>(&self, path: &str, interface: &str, method: &str, body: &B) -> NmResult<R>
    where
        B: zbus::export::serde::Serialize + zbus::zvariant::DynamicType,
        R: for<'d> zbus::zvariant::DynamicDeserialize<'d>,
    {
        self.call(path, interface, method, body, true)
    }

    /// Lance les fils qui transmettent à `on_signal` les signaux de NetworkManager. Les fils se
    /// terminent quand `on_signal` retourne `false` ou que le bus se ferme.
    pub fn listen<F>(&self, on_signal: F) -> NmResult<()>
    where
        F: Fn(Signal) -> bool + Send + Sync + 'static,
    {
        let on_signal = Arc::new(on_signal);
        let signals = MatchRule::builder()
            .msg_type(Type::Signal)
            .sender(SERVICE)
            .map_err(map_error)?
            .build();
        let owner = MatchRule::builder()
            .msg_type(Type::Signal)
            .sender("org.freedesktop.DBus")
            .and_then(|b| b.member("NameOwnerChanged"))
            .and_then(|b| b.arg(0, SERVICE))
            .map_err(map_error)?
            .build();
        for rule in [signals, owner] {
            let iterator =
                MessageIterator::for_match_rule(rule, &self.connection, None).map_err(map_error)?;
            let on_signal = Arc::clone(&on_signal);
            thread::Builder::new()
                .name("opela-nm-signals".into())
                .spawn(move || {
                    for message in iterator.flatten() {
                        for signal in decode_signal(&message) {
                            if !on_signal(signal) {
                                return;
                            }
                        }
                    }
                })
                .map_err(|e| NmError::local(e.to_string()))?;
        }
        Ok(())
    }
}

fn decode_signal(message: &zbus::Message) -> Vec<Signal> {
    let header = message.header();
    let interface = header.interface().map(|i| i.as_str().to_owned());
    let member = header.member().map(|m| m.as_str().to_owned());
    let path = header.path().map(|p| p.as_str().to_owned()).unwrap_or_default();
    let body = message.body();
    match (interface.as_deref(), member.as_deref()) {
        (Some(OBJECT_MANAGER_INTERFACE), Some("InterfacesRemoved")) => {
            let mut signals = Vec::new();
            if let Ok((object, interfaces)) = body.deserialize::<(OwnedObjectPath, Vec<String>)>() {
                if interfaces.iter().any(|name| name == PROFILE_INTERFACE) {
                    signals.push(Signal::ProfileChanged(object.to_string()));
                }
            }
            signals.push(Signal::Changed);
            signals
        }
        (Some(DEVICE_INTERFACE), Some("StateChanged")) => body
            .deserialize::<(u32, u32, u32)>()
            .map(|(state, _old, reason)| {
                vec![Signal::DeviceState {
                    device: path,
                    state,
                    reason,
                }]
            })
            .unwrap_or_default(),
        (Some(ACTIVE_INTERFACE), Some("StateChanged")) => body
            .deserialize::<(u32, u32)>()
            .map(|(state, reason)| {
                vec![Signal::ActiveState {
                    active: path,
                    state,
                    reason,
                }]
            })
            .unwrap_or_default(),
        (Some(PROFILE_INTERFACE), Some("Updated")) => {
            vec![Signal::ProfileChanged(path), Signal::Changed]
        }
        // InterfacesAdded, PropertiesChanged, NameOwnerChanged...
        _ => vec![Signal::Changed],
    }
}

impl NetworkBus for SystemBus {
    fn objects(&self) -> NmResult<Objects> {
        type Reply = HashMap<OwnedObjectPath, HashMap<String, HashMap<String, OwnedValue>>>;
        let reply: Reply = self.call(
            OBJECT_MANAGER_PATH,
            OBJECT_MANAGER_INTERFACE,
            "GetManagedObjects",
            &(),
            false,
        )?;
        Ok(reply
            .into_iter()
            .map(|(path, interfaces)| {
                let interfaces = interfaces
                    .into_iter()
                    .map(|(name, props)| (name, convert_properties(props)))
                    .collect();
                (path.to_string(), interfaces)
            })
            .collect())
    }

    fn settings(&self, profile: &str) -> NmResult<Settings> {
        let reply: HashMap<String, HashMap<String, OwnedValue>> =
            self.call(profile, PROFILE_INTERFACE, "GetSettings", &(), false)?;
        let mut result = Settings::new();
        for (name, section) in reply {
            let mut props = convert_properties(section);
            // Anciennes formes, doublées par « address-data » et « route-data ».
            if name == "ipv4" || name == "ipv6" {
                props.remove("addresses");
                props.remove("routes");
            }
            result.insert(name, props);
        }
        Ok(result)
    }

    fn secrets(&self, profile: &str, section: &str) -> NmResult<Props> {
        let reply: HashMap<String, HashMap<String, OwnedValue>> =
            self.call(profile, PROFILE_INTERFACE, "GetSecrets", &(section,), false)?;
        Ok(reply
            .into_iter()
            .find(|(name, _)| name == section)
            .map(|(_, props)| convert_properties(props))
            .unwrap_or_default())
    }

    fn permission(&self, name: &str) -> Option<String> {
        let reply: HashMap<String, String> = self
            .call(MANAGER_PATH, MANAGER_INTERFACE, "GetPermissions", &(), false)
            .ok()?;
        reply.get(name).cloned()
    }

    fn set_wireless_enabled(&self, enabled: bool) -> NmResult<()> {
        self.act(
            MANAGER_PATH,
            PROPERTIES_INTERFACE,
            "Set",
            &(MANAGER_INTERFACE, "WirelessEnabled", ZValue::from(enabled)),
        )
    }

    fn set_networking_enabled(&self, enabled: bool) -> NmResult<()> {
        self.act(MANAGER_PATH, MANAGER_INTERFACE, "Enable", &(enabled,))
    }

    fn activate(&self, profile: &str, device: &str, specific: &str) -> NmResult<String> {
        let reply: OwnedObjectPath = self.act(
            MANAGER_PATH,
            MANAGER_INTERFACE,
            "ActivateConnection",
            &(path_value(profile)?, path_value(device)?, path_value(specific)?),
        )?;
        Ok(reply.to_string())
    }

    fn add_and_activate(&self, settings: &Settings, device: &str, specific: &str) -> NmResult<String> {
        let (_profile, active): (OwnedObjectPath, OwnedObjectPath) = self.act(
            MANAGER_PATH,
            MANAGER_INTERFACE,
            "AddAndActivateConnection",
            &(
                to_z_settings(settings)?,
                path_value(device)?,
                path_value(specific)?,
            ),
        )?;
        Ok(active.to_string())
    }

    fn add(&self, settings: &Settings) -> NmResult<String> {
        let reply: OwnedObjectPath = self.act(
            SETTINGS_PATH,
            SETTINGS_INTERFACE,
            "AddConnection",
            &(to_z_settings(settings)?,),
        )?;
        Ok(reply.to_string())
    }

    fn update(&self, profile: &str, settings: &Settings) -> NmResult<()> {
        self.act(profile, PROFILE_INTERFACE, "Update", &(to_z_settings(settings)?,))
    }

    fn remove(&self, profile: &str) -> NmResult<()> {
        self.act(profile, PROFILE_INTERFACE, "Delete", &())
    }

    fn deactivate(&self, active_connection: &str) -> NmResult<()> {
        self.act(
            MANAGER_PATH,
            MANAGER_INTERFACE,
            "DeactivateConnection",
            &(path_value(active_connection)?,),
        )
    }

    fn disconnect_device(&self, device: &str) -> NmResult<()> {
        self.act(device, DEVICE_INTERFACE, "Disconnect", &())
    }

    fn request_scan(&self, device: &str) -> NmResult<()> {
        let options: HashMap<String, ZValue<'static>> = HashMap::new();
        self.act(
            device,
            super::model::WIRELESS_INTERFACE,
            "RequestScan",
            &(options,),
        )
    }
}

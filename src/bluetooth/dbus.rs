//! Transport D-Bus (`zbus`) : implémente [`Backend`] pour BlueZ et exporte l'agent
//! `org.bluez.Agent1` sur le bus système.
//!
//! Les appels de méthode sont bloquants et faits depuis le fil de travail ; l'interface de l'agent
//! tourne sur l'exécuteur interne de `zbus` et attend, sans bloquer le bus, la réponse de
//! l'utilisateur ([`AgentCore`]).

use std::collections::HashMap;
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::thread;

use zbus::blocking::{Connection, MessageIterator, Proxy};
use zbus::fdo;
use zbus::message::Type as MessageType;
use zbus::names::BusName;
use zbus::proxy::MethodFlags;
use zbus::zvariant::{DynamicType, ObjectPath, OwnedObjectPath, OwnedValue, Value};
use zbus::{interface, DBusError, MatchRule};

use super::agent::{AgentCore, Answer, Capability, Reply};
use super::controller::{Backend, Msg, Operation};
use super::types::{
    adapters_from, devices_from, Adapter, BusError, Device, Interfaces, ManagedObjects, PropValue, Props,
    ADAPTER_INTERFACE, DEVICE_INTERFACE,
};

const SERVICE: &str = "org.bluez";
const MANAGER_PATH: &str = "/org/bluez";
const MANAGER_INTERFACE: &str = "org.bluez.AgentManager1";
const OBJECT_MANAGER: &str = "org.freedesktop.DBus.ObjectManager";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";
/// Chemin de l'agent d'Opela sur le bus.
pub const AGENT_PATH: &str = "/org/opela/agent";

type RawObjects = HashMap<OwnedObjectPath, HashMap<String, HashMap<String, OwnedValue>>>;

fn convert_error(error: zbus::Error) -> BusError {
    match error {
        zbus::Error::MethodError(name, description, _) => {
            BusError::new(name.to_string(), description.unwrap_or_default())
        }
        zbus::Error::FDO(error) => BusError::new(
            error.name().to_string(),
            error.description().unwrap_or_default().to_owned(),
        ),
        other => BusError::failed(other.to_string()),
    }
}

fn convert_value(value: &OwnedValue) -> PropValue {
    match &**value {
        Value::Bool(b) => PropValue::Bool(*b),
        Value::Str(s) => PropValue::Str(s.to_string()),
        Value::U8(n) => PropValue::U8(*n),
        Value::I16(n) => PropValue::I16(*n),
        Value::U32(n) => PropValue::U32(*n),
        Value::ObjectPath(p) => PropValue::Path(p.to_string()),
        _ => PropValue::Other,
    }
}

fn convert_objects(raw: RawObjects) -> ManagedObjects {
    raw.into_iter()
        .map(|(path, interfaces)| {
            let interfaces: Interfaces = interfaces
                .into_iter()
                .map(|(name, props)| {
                    let props: Props = props
                        .iter()
                        .map(|(key, value)| (key.clone(), convert_value(value)))
                        .collect();
                    (name, props)
                })
                .collect();
            (path.to_string(), interfaces)
        })
        .collect()
}

/// Appel d'une méthode de BlueZ. Sans adaptateur, BlueZ ne démarre pas : demander à D-Bus de le
/// lancer bloquerait l'appelant jusqu'au délai, d'où `NoAutoStart` (service absent : erreur
/// immédiate).
fn call<B, R>(conn: &Connection, path: &str, interface: &str, method: &str, body: &B) -> Result<R, BusError>
where
    B: zbus::export::serde::Serialize + DynamicType,
    R: for<'d> zbus::zvariant::DynamicDeserialize<'d>,
{
    let proxy = Proxy::new(conn, SERVICE, path, interface).map_err(convert_error)?;
    proxy
        .call_with_flags::<_, _, R>(method, MethodFlags::NoAutoStart.into(), body)
        .map_err(convert_error)?
        .ok_or_else(|| BusError::failed("Réponse absente de BlueZ"))
}

fn object_path(path: &str) -> Result<ObjectPath<'_>, BusError> {
    ObjectPath::try_from(path).map_err(|e| BusError::failed(e.to_string()))
}

// ---------------------------------------------------------------- Interface Agent1

#[derive(DBusError, Debug)]
#[zbus(prefix = "org.bluez.Error")]
enum AgentError {
    #[zbus(error)]
    ZBus(zbus::Error),
    Rejected(String),
    Canceled(String),
}

/// N'importe quel programme du bus peut appeler l'agent : seul BlueZ est écouté.
async fn from_bluez(
    connection: &zbus::Connection,
    header: &zbus::message::Header<'_>,
) -> Result<(), AgentError> {
    let reject = || AgentError::Rejected("Réservé à BlueZ".into());
    let sender = header.sender().ok_or_else(reject)?;
    let name = BusName::try_from(SERVICE).map_err(|e| AgentError::ZBus(e.into()))?;
    let owner = fdo::DBusProxy::new(connection)
        .await?
        .get_name_owner(name)
        .await
        .map_err(|_| reject())?;
    if owner.as_str() == sender.as_str() {
        Ok(())
    } else {
        Err(reject())
    }
}

async fn wait(receiver: futures_channel::oneshot::Receiver<Answer>) -> Result<Reply, AgentError> {
    match receiver.await {
        Ok(Ok(reply)) => Ok(reply),
        Ok(Err(refusal)) if refusal.name == super::agent::REJECTED_ERROR => {
            Err(AgentError::Rejected(refusal.message))
        }
        Ok(Err(refusal)) => Err(AgentError::Canceled(refusal.message)),
        Err(_) => Err(AgentError::Canceled("Demande abandonnée".into())),
    }
}

struct AgentInterface {
    core: Arc<AgentCore>,
}

#[interface(name = "org.bluez.Agent1")]
impl AgentInterface {
    async fn release(
        &self,
        #[zbus(connection)] connection: &zbus::Connection,
        #[zbus(header)] header: zbus::message::Header<'_>,
    ) -> Result<(), AgentError> {
        from_bluez(connection, &header).await?;
        self.core.release();
        Ok(())
    }

    async fn request_pin_code(
        &self,
        device: ObjectPath<'_>,
        #[zbus(connection)] connection: &zbus::Connection,
        #[zbus(header)] header: zbus::message::Header<'_>,
    ) -> Result<String, AgentError> {
        from_bluez(connection, &header).await?;
        match wait(self.core.request_pin_code(device.as_str())).await? {
            Reply::PinCode(code) => Ok(code),
            _ => Err(AgentError::Canceled("Réponse inattendue".into())),
        }
    }

    async fn display_pin_code(
        &self,
        device: ObjectPath<'_>,
        pincode: &str,
        #[zbus(connection)] connection: &zbus::Connection,
        #[zbus(header)] header: zbus::message::Header<'_>,
    ) -> Result<(), AgentError> {
        from_bluez(connection, &header).await?;
        self.core.display_pin_code(device.as_str(), pincode);
        Ok(())
    }

    async fn request_passkey(
        &self,
        device: ObjectPath<'_>,
        #[zbus(connection)] connection: &zbus::Connection,
        #[zbus(header)] header: zbus::message::Header<'_>,
    ) -> Result<u32, AgentError> {
        from_bluez(connection, &header).await?;
        match wait(self.core.request_passkey(device.as_str())).await? {
            Reply::Passkey(passkey) => Ok(passkey),
            _ => Err(AgentError::Canceled("Réponse inattendue".into())),
        }
    }

    async fn display_passkey(
        &self,
        device: ObjectPath<'_>,
        passkey: u32,
        entered: u16,
        #[zbus(connection)] connection: &zbus::Connection,
        #[zbus(header)] header: zbus::message::Header<'_>,
    ) -> Result<(), AgentError> {
        from_bluez(connection, &header).await?;
        self.core.display_passkey(device.as_str(), passkey, entered);
        Ok(())
    }

    async fn request_confirmation(
        &self,
        device: ObjectPath<'_>,
        passkey: u32,
        #[zbus(connection)] connection: &zbus::Connection,
        #[zbus(header)] header: zbus::message::Header<'_>,
    ) -> Result<(), AgentError> {
        from_bluez(connection, &header).await?;
        wait(self.core.request_confirmation(device.as_str(), passkey))
            .await
            .map(|_| ())
    }

    async fn request_authorization(
        &self,
        device: ObjectPath<'_>,
        #[zbus(connection)] connection: &zbus::Connection,
        #[zbus(header)] header: zbus::message::Header<'_>,
    ) -> Result<(), AgentError> {
        from_bluez(connection, &header).await?;
        wait(self.core.request_authorization(device.as_str()))
            .await
            .map(|_| ())
    }

    async fn authorize_service(
        &self,
        device: ObjectPath<'_>,
        uuid: &str,
        #[zbus(connection)] connection: &zbus::Connection,
        #[zbus(header)] header: zbus::message::Header<'_>,
    ) -> Result<(), AgentError> {
        from_bluez(connection, &header).await?;
        wait(self.core.authorize_service(device.as_str(), uuid))
            .await
            .map(|_| ())
    }

    async fn cancel(
        &self,
        #[zbus(connection)] connection: &zbus::Connection,
        #[zbus(header)] header: zbus::message::Header<'_>,
    ) -> Result<(), AgentError> {
        from_bluez(connection, &header).await?;
        self.core.cancel();
        Ok(())
    }
}

// ---------------------------------------------------------------- Backend

/// Accès réel à BlueZ sur le bus système. Sans bus, tous les appels échouent : l'interface
/// affiche alors « service arrêté ».
pub struct ZbusBackend {
    connection: Option<Connection>,
    messages: Sender<Msg>,
    exported: bool,
    registered: bool,
    capability: Capability,
}

impl ZbusBackend {
    /// Se connecte au bus système, exporte l'agent et écoute les signaux de BlueZ (transmis comme
    /// [`Msg::BusChanged`] sur `messages`). Les échecs sont journalisés, pas fatals.
    pub fn connect(messages: Sender<Msg>, agent: Arc<AgentCore>) -> Self {
        let connection = match Connection::system() {
            Ok(connection) => Some(connection),
            Err(error) => {
                tracing::warn!("bluetooth : bus système indisponible : {error}");
                None
            }
        };
        let mut exported = false;
        if let Some(connection) = &connection {
            match connection
                .object_server()
                .at(AGENT_PATH, AgentInterface { core: agent.clone() })
            {
                Ok(done) => exported = done,
                Err(error) => {
                    tracing::warn!("bluetooth : impossible d'exporter l'agent : {error}")
                }
            }
            watch_signals(connection.clone(), messages.clone(), agent);
        }
        Self {
            connection,
            messages,
            exported,
            registered: false,
            capability: Capability::KeyboardDisplay,
        }
    }

    fn connection(&self) -> Result<&Connection, BusError> {
        self.connection
            .as_ref()
            .ok_or_else(|| BusError::failed("Bus système indisponible"))
    }

    fn call<B, R>(&self, path: &str, interface: &str, method: &str, body: &B) -> Result<R, BusError>
    where
        B: zbus::export::serde::Serialize + DynamicType,
        R: for<'d> zbus::zvariant::DynamicDeserialize<'d>,
    {
        call(self.connection()?, path, interface, method, body)
    }

    fn manager(&self, method: &str, body: &(ObjectPath<'_>, &str)) -> Result<(), BusError> {
        self.call(MANAGER_PATH, MANAGER_INTERFACE, method, body)
    }

    fn write_property(
        &self,
        path: &str,
        interface: &str,
        name: &str,
        value: Value<'_>,
    ) -> Result<(), BusError> {
        self.call(path, PROPERTIES, "Set", &(interface, name, value))
    }

    fn managed_objects(&self) -> Result<ManagedObjects, BusError> {
        let raw: RawObjects = self.call("/", OBJECT_MANAGER, "GetManagedObjects", &())?;
        Ok(convert_objects(raw))
    }
}

/// Fils qui transforment les signaux du bus en messages pour le contrôleur. Ils s'arrêtent quand
/// le contrôleur n'écoute plus.
fn watch_signals(connection: Connection, messages: Sender<Msg>, agent: Arc<AgentCore>) {
    let bluez_rule = MatchRule::builder()
        .msg_type(MessageType::Signal)
        .sender(SERVICE)
        .map(|b| b.build());
    let owner_rule = MatchRule::builder()
        .msg_type(MessageType::Signal)
        .sender("org.freedesktop.DBus")
        .and_then(|b| b.interface("org.freedesktop.DBus"))
        .and_then(|b| b.member("NameOwnerChanged"))
        .and_then(|b| b.arg(0, SERVICE))
        .map(|b| b.build());

    if let Ok(rule) = bluez_rule {
        let (connection, messages) = (connection.clone(), messages.clone());
        thread::spawn(move || {
            let Ok(stream) = MessageIterator::for_match_rule(rule, &connection, Some(256)) else {
                return;
            };
            for message in stream.flatten() {
                let header = message.header();
                let relevant = matches!(
                    header.interface().map(|i| i.as_str()),
                    Some(OBJECT_MANAGER | PROPERTIES)
                );
                if relevant && messages.send(Msg::BusChanged).is_err() {
                    return;
                }
            }
        });
    }
    if let Ok(rule) = owner_rule {
        thread::spawn(move || {
            let Ok(stream) = MessageIterator::for_match_rule(rule, &connection, None) else {
                return;
            };
            for message in stream.flatten() {
                let body = message.body();
                let Ok((_, _, new_owner)) = body.deserialize::<(String, String, String)>() else {
                    continue;
                };
                // BlueZ s'arrête : il oublie l'agent et la demande en cours.
                if new_owner.is_empty() {
                    agent.release();
                } else if messages.send(Msg::BusChanged).is_err() {
                    return;
                }
            }
        });
    }
}

impl Backend for ZbusBackend {
    fn adapters(&mut self) -> Result<Vec<Adapter>, BusError> {
        self.managed_objects().map(|o| adapters_from(&o))
    }

    fn devices(&mut self) -> Result<Vec<Device>, BusError> {
        self.managed_objects().map(|o| devices_from(&o))
    }

    fn register_agent(&mut self) -> Result<(), BusError> {
        if !self.exported {
            return Err(BusError::failed("L'agent n'est pas exporté sur le bus"));
        }
        let path = object_path(AGENT_PATH)?;
        if !self.registered {
            self.manager("RegisterAgent", &(path.clone(), self.capability.as_str()))?;
            self.registered = true;
        }
        self.call::<_, ()>(MANAGER_PATH, MANAGER_INTERFACE, "RequestDefaultAgent", &(path,))
    }

    fn set_powered(&mut self, adapter: &str, powered: bool) -> Result<(), BusError> {
        self.write_property(adapter, ADAPTER_INTERFACE, "Powered", Value::from(powered))
    }

    fn set_discoverable(
        &mut self,
        adapter: &str,
        discoverable: bool,
        timeout_seconds: u32,
    ) -> Result<(), BusError> {
        if discoverable {
            self.write_property(
                adapter,
                ADAPTER_INTERFACE,
                "DiscoverableTimeout",
                Value::from(timeout_seconds),
            )?;
        }
        self.write_property(
            adapter,
            ADAPTER_INTERFACE,
            "Discoverable",
            Value::from(discoverable),
        )
    }

    fn start_discovery(&mut self, adapter: &str) -> Result<(), BusError> {
        self.call(adapter, ADAPTER_INTERFACE, "StartDiscovery", &())
    }

    fn stop_discovery(&mut self, adapter: &str) -> Result<(), BusError> {
        self.call(adapter, ADAPTER_INTERFACE, "StopDiscovery", &())
    }

    fn start_operation(&mut self, device: &str, operation: Operation) {
        let messages = self.messages.clone();
        let device = device.to_owned();
        let connection = match self.connection() {
            Ok(connection) => connection.clone(),
            Err(error) => {
                let _ = messages.send(Msg::OperationFinished {
                    device,
                    operation,
                    result: Err(error),
                });
                return;
            }
        };
        // L'appairage attend l'utilisateur, ici et sur l'autre appareil : BlueZ borne l'attente.
        thread::spawn(move || {
            let result = call::<_, ()>(&connection, &device, DEVICE_INTERFACE, operation.as_str(), &());
            let _ = messages.send(Msg::OperationFinished {
                device,
                operation,
                result,
            });
        });
    }

    fn cancel_pairing(&mut self, device: &str) -> Result<(), BusError> {
        self.call(device, DEVICE_INTERFACE, "CancelPairing", &())
    }

    fn set_trusted(&mut self, device: &str, trusted: bool) -> Result<(), BusError> {
        self.write_property(device, DEVICE_INTERFACE, "Trusted", Value::from(trusted))
    }

    fn remove_device(&mut self, adapter: &str, device: &str) -> Result<(), BusError> {
        self.call(
            adapter,
            ADAPTER_INTERFACE,
            "RemoveDevice",
            &(object_path(device)?,),
        )
    }

    fn shutdown(&mut self) {
        let Ok(connection) = self.connection() else {
            return;
        };
        if self.registered {
            // Sans conséquence en cas d'échec : BlueZ oublie l'agent à la fermeture de la connexion.
            if let Ok(path) = object_path(AGENT_PATH) {
                let _ = self.call::<_, ()>(MANAGER_PATH, MANAGER_INTERFACE, "UnregisterAgent", &(path,));
            }
        }
        let _ = connection.object_server().remove::<AgentInterface, _>(AGENT_PATH);
    }
}

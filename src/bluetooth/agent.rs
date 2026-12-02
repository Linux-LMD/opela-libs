//! Cœur de l'agent d'appairage `org.bluez.Agent1`, sans D-Bus : port de la partie « demande en
//! attente » de `BluezAgent`.
//!
//! BlueZ appelle l'agent et attend la réponse : chaque demande ouvre un canal que l'interface
//! D-Bus ([`crate::bluetooth::dbus`]) attend, et que l'utilisateur ferme avec [`AgentCore::confirm`],
//! [`AgentCore::provide_pin_code`], [`AgentCore::provide_passkey`] ou [`AgentCore::reject`].
//! Une seule demande est en attente à la fois : une nouvelle demande annule la précédente.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use futures_channel::oneshot;

pub const REJECTED_ERROR: &str = "org.bluez.Error.Rejected";
pub const CANCELED_ERROR: &str = "org.bluez.Error.Canceled";

const MAX_PIN_CODE_LENGTH: usize = 16;
const MAX_PASSKEY: u32 = 999_999;

/// Moyens de saisie et d'affichage de la machine : ils déterminent la méthode d'appairage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Capability {
    DisplayOnly,
    DisplayYesNo,
    KeyboardOnly,
    NoInputNoOutput,
    #[default]
    KeyboardDisplay,
}

impl Capability {
    /// Nom attendu par `AgentManager1.RegisterAgent`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::DisplayOnly => "DisplayOnly",
            Self::DisplayYesNo => "DisplayYesNo",
            Self::KeyboardOnly => "KeyboardOnly",
            Self::NoInputNoOutput => "NoInputNoOutput",
            Self::KeyboardDisplay => "KeyboardDisplay",
        }
    }
}

/// Ce que l'agent signale à l'application.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgentEvent {
    PinCodeRequested {
        device: String,
    },
    PasskeyRequested {
        device: String,
    },
    /// Le code (à six chiffres, zéros de tête compris) doit être le même sur les deux appareils.
    ConfirmationRequested {
        device: String,
        passkey: u32,
    },
    AuthorizationRequested {
        device: String,
    },
    ServiceAuthorizationRequested {
        device: String,
        uuid: String,
    },
    /// Code à montrer à l'utilisateur, pour qu'il le tape sur l'autre appareil.
    PinCodeDisplayed {
        device: String,
        pin_code: String,
    },
    PasskeyDisplayed {
        device: String,
        passkey: u32,
        entered: u16,
    },
    /// La demande n'est plus valable : fermer la boîte de dialogue.
    RequestCanceled,
    /// BlueZ a libéré l'agent ou s'est arrêté : le déclarer de nouveau si besoin.
    Released,
}

/// Réponse positive à une demande de BlueZ.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reply {
    Unit,
    PinCode(String),
    Passkey(u32),
}

/// Réponse négative : erreur D-Bus `org.bluez.Error.Rejected` ou `.Canceled`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub name: &'static str,
    pub message: String,
}

impl Refusal {
    fn rejected(message: &str) -> Self {
        Self {
            name: REJECTED_ERROR,
            message: message.to_owned(),
        }
    }
    fn canceled(message: &str) -> Self {
        Self {
            name: CANCELED_ERROR,
            message: message.to_owned(),
        }
    }
}

pub type Answer = Result<Reply, Refusal>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Awaited {
    Confirmation,
    Authorization,
    Service,
    PinCode,
    Passkey,
}

struct Pending {
    kind: Awaited,
    reply: oneshot::Sender<Answer>,
}

type Sink = Box<dyn Fn(AgentEvent) + Send + Sync>;

/// État de l'agent : demande en attente et enregistrement auprès de BlueZ.
pub struct AgentCore {
    pending: Mutex<Option<Pending>>,
    registered: AtomicBool,
    sink: Sink,
}

impl AgentCore {
    /// `sink` reçoit les événements ; il ne doit pas rappeler l'agent (verrou interne).
    pub fn new(sink: impl Fn(AgentEvent) + Send + Sync + 'static) -> Self {
        Self {
            pending: Mutex::new(None),
            registered: AtomicBool::new(false),
            sink: Box::new(sink),
        }
    }

    pub fn is_registered(&self) -> bool {
        self.registered.load(Ordering::SeqCst)
    }

    pub fn set_registered(&self, registered: bool) {
        self.registered.store(registered, Ordering::SeqCst);
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Option<Pending>> {
        self.pending.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Met la demande de côté ; l'éventuelle précédente est annulée.
    fn hold(&self, kind: Awaited) -> oneshot::Receiver<Answer> {
        let (reply, receiver) = oneshot::channel();
        let previous = self.lock().replace(Pending { kind, reply });
        if let Some(previous) = previous {
            let _ = previous
                .reply
                .send(Err(Refusal::canceled("Remplacée par une autre demande")));
        }
        receiver
    }

    fn take_if(&self, accepts: impl Fn(Awaited) -> bool) -> Option<Pending> {
        let mut pending = self.lock();
        if pending.as_ref().is_some_and(|p| accepts(p.kind)) {
            pending.take()
        } else {
            None
        }
    }

    // ---- Méthodes d'org.bluez.Agent1 (l'appelant a déjà été vérifié) ----

    pub fn request_pin_code(&self, device: &str) -> oneshot::Receiver<Answer> {
        let receiver = self.hold(Awaited::PinCode);
        (self.sink)(AgentEvent::PinCodeRequested {
            device: device.to_owned(),
        });
        receiver
    }

    pub fn request_passkey(&self, device: &str) -> oneshot::Receiver<Answer> {
        let receiver = self.hold(Awaited::Passkey);
        (self.sink)(AgentEvent::PasskeyRequested {
            device: device.to_owned(),
        });
        receiver
    }

    pub fn request_confirmation(&self, device: &str, passkey: u32) -> oneshot::Receiver<Answer> {
        let receiver = self.hold(Awaited::Confirmation);
        (self.sink)(AgentEvent::ConfirmationRequested {
            device: device.to_owned(),
            passkey,
        });
        receiver
    }

    pub fn request_authorization(&self, device: &str) -> oneshot::Receiver<Answer> {
        let receiver = self.hold(Awaited::Authorization);
        (self.sink)(AgentEvent::AuthorizationRequested {
            device: device.to_owned(),
        });
        receiver
    }

    pub fn authorize_service(&self, device: &str, uuid: &str) -> oneshot::Receiver<Answer> {
        let receiver = self.hold(Awaited::Service);
        (self.sink)(AgentEvent::ServiceAuthorizationRequested {
            device: device.to_owned(),
            uuid: uuid.to_owned(),
        });
        receiver
    }

    pub fn display_pin_code(&self, device: &str, pin_code: &str) {
        (self.sink)(AgentEvent::PinCodeDisplayed {
            device: device.to_owned(),
            pin_code: pin_code.to_owned(),
        });
    }

    pub fn display_passkey(&self, device: &str, passkey: u32, entered: u16) {
        (self.sink)(AgentEvent::PasskeyDisplayed {
            device: device.to_owned(),
            passkey,
            entered,
        });
    }

    /// `Cancel` : BlueZ ou l'appareil abandonne.
    pub fn cancel(&self) {
        if let Some(pending) = self.lock().take() {
            let _ = pending.reply.send(Err(Refusal::canceled("Demande annulée")));
        }
        (self.sink)(AgentEvent::RequestCanceled);
    }

    /// `Release` ou arrêt de BlueZ : il oublie l'agent et la demande en cours.
    pub fn release(&self) {
        self.set_registered(false);
        if let Some(pending) = self.lock().take() {
            let _ = pending.reply.send(Err(Refusal::canceled("Agent libéré")));
            (self.sink)(AgentEvent::RequestCanceled);
        }
        (self.sink)(AgentEvent::Released);
    }

    /// Arrêt de l'application : la demande en attente est refusée, sans événement.
    pub fn shutdown(&self) {
        if let Some(pending) = self.lock().take() {
            let _ = pending.reply.send(Err(Refusal::canceled("Agent arrêté")));
        }
    }

    // ---- Réponses de l'utilisateur ; faux si la demande n'attend pas ce type de réponse ----

    /// Confirmation, autorisation ou autorisation de service.
    pub fn confirm(&self) -> bool {
        let taken = self.take_if(|k| {
            matches!(
                k,
                Awaited::Confirmation | Awaited::Authorization | Awaited::Service
            )
        });
        match taken {
            Some(pending) => {
                let _ = pending.reply.send(Ok(Reply::Unit));
                true
            }
            None => false,
        }
    }

    /// Code PIN de 1 à 16 caractères.
    pub fn provide_pin_code(&self, pin_code: &str) -> bool {
        let valid = !pin_code.is_empty() && pin_code.chars().count() <= MAX_PIN_CODE_LENGTH;
        if !valid {
            return false;
        }
        match self.take_if(|k| k == Awaited::PinCode) {
            Some(pending) => {
                let _ = pending.reply.send(Ok(Reply::PinCode(pin_code.to_owned())));
                true
            }
            None => false,
        }
    }

    /// Passkey de 0 à 999999.
    pub fn provide_passkey(&self, passkey: u32) -> bool {
        if passkey > MAX_PASSKEY {
            return false;
        }
        match self.take_if(|k| k == Awaited::Passkey) {
            Some(pending) => {
                let _ = pending.reply.send(Ok(Reply::Passkey(passkey)));
                true
            }
            None => false,
        }
    }

    /// Refuse n'importe quelle demande en attente.
    pub fn reject(&self) -> bool {
        match self.lock().take() {
            Some(pending) => {
                let _ = pending
                    .reply
                    .send(Err(Refusal::rejected("Refusé par l'utilisateur")));
                true
            }
            None => false,
        }
    }

    /// Vrai si une demande attend une réponse.
    pub fn has_pending(&self) -> bool {
        self.lock().is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;
    use std::sync::Arc;

    fn agent() -> (Arc<AgentCore>, mpsc::Receiver<AgentEvent>) {
        let (tx, rx) = mpsc::channel();
        let tx = Mutex::new(tx);
        let core = AgentCore::new(move |e| {
            let _ = tx.lock().unwrap().send(e);
        });
        (Arc::new(core), rx)
    }

    fn answer(mut rx: oneshot::Receiver<Answer>) -> Option<Answer> {
        rx.try_recv().ok().flatten()
    }

    #[test]
    fn confirmation_roundtrip() {
        let (agent, events) = agent();
        let rx = agent.request_confirmation("/dev", 42);
        assert_eq!(
            events.try_recv().unwrap(),
            AgentEvent::ConfirmationRequested {
                device: "/dev".into(),
                passkey: 42
            }
        );
        assert!(!agent.provide_pin_code("1234"), "mauvais type de réponse");
        assert!(agent.confirm());
        assert_eq!(answer(rx), Some(Ok(Reply::Unit)));
        assert!(!agent.confirm(), "plus rien en attente");
    }

    #[test]
    fn pin_code_validation() {
        let (agent, _events) = agent();
        let rx = agent.request_pin_code("/dev");
        assert!(!agent.provide_pin_code(""));
        assert!(!agent.provide_pin_code("12345678901234567"));
        assert!(!agent.confirm());
        assert!(agent.has_pending());
        assert!(agent.provide_pin_code("0000"));
        assert_eq!(answer(rx), Some(Ok(Reply::PinCode("0000".into()))));
    }

    #[test]
    fn passkey_range() {
        let (agent, _events) = agent();
        let rx = agent.request_passkey("/dev");
        assert!(!agent.provide_passkey(1_000_000));
        assert!(agent.provide_passkey(999_999));
        assert_eq!(answer(rx), Some(Ok(Reply::Passkey(999_999))));
    }

    #[test]
    fn reject_and_replace() {
        let (agent, _events) = agent();
        let first = agent.request_authorization("/a");
        let second = agent.authorize_service("/a", "uuid");
        assert_eq!(
            answer(first).unwrap().unwrap_err().name,
            CANCELED_ERROR,
            "remplacée"
        );
        assert!(agent.reject());
        assert_eq!(answer(second).unwrap().unwrap_err().name, REJECTED_ERROR);
        assert!(!agent.reject());
    }

    #[test]
    fn cancel_and_release_notify() {
        let (agent, events) = agent();
        let rx = agent.request_passkey("/dev");
        events.try_recv().unwrap();
        agent.cancel();
        assert_eq!(answer(rx).unwrap().unwrap_err().name, CANCELED_ERROR);
        assert_eq!(events.try_recv().unwrap(), AgentEvent::RequestCanceled);

        agent.set_registered(true);
        let rx = agent.request_pin_code("/dev");
        events.try_recv().unwrap();
        agent.release();
        assert!(!agent.is_registered());
        assert!(answer(rx).is_some());
        assert_eq!(events.try_recv().unwrap(), AgentEvent::RequestCanceled);
        assert_eq!(events.try_recv().unwrap(), AgentEvent::Released);
    }

    #[test]
    fn display_events() {
        let (agent, events) = agent();
        agent.display_passkey("/d", 123, 2);
        agent.display_pin_code("/d", "0042");
        assert_eq!(
            events.try_recv().unwrap(),
            AgentEvent::PasskeyDisplayed {
                device: "/d".into(),
                passkey: 123,
                entered: 2
            }
        );
        assert!(matches!(
            events.try_recv().unwrap(),
            AgentEvent::PinCodeDisplayed { .. }
        ));
        assert!(!agent.has_pending());
    }
}

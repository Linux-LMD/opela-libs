//! Client Bluetooth prêt à brancher sur une interface : un fil de travail fait tourner le
//! [`Controller`] et publie des instantanés [`State`].

use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use super::agent::{AgentCore, AgentEvent};
use super::controller::{Backend, Command, Controller, Msg, State};
use super::dbus::ZbusBackend;

/// Attente maximale de la réponse du fil de travail à [`BluetoothClient::accept`].
const ACCEPT_TIMEOUT: Duration = Duration::from_secs(5);

struct Inner {
    messages: Sender<Msg>,
    state: Mutex<Arc<State>>,
    subscribers: Mutex<Vec<Sender<Arc<State>>>>,
    worker: Mutex<Option<JoinHandle<()>>>,
}

impl Drop for Inner {
    fn drop(&mut self) {
        // Arrête la recherche, retire la visibilité et libère l'agent.
        let _ = self.messages.send(Msg::Shutdown);
        let worker = self.worker.get_mut().unwrap_or_else(|e| e.into_inner());
        if let Some(handle) = worker.take() {
            let _ = handle.join();
        }
    }
}

/// Accès au Bluetooth de la machine. Clonable et partageable entre fils : toutes les copies
/// pilotent le même contrôleur. Tant qu'une copie existe, la machine recherche des appareils, est
/// visible et répond aux demandes d'appairage ; la dernière copie détruite remet tout en ordre.
///
/// Les commandes ne bloquent pas (sauf [`accept`](Self::accept), brièvement) : leur effet arrive
/// dans un nouvel instantané, reçu par [`subscribe`](Self::subscribe).
#[derive(Clone)]
pub struct BluetoothClient {
    inner: Arc<Inner>,
}

impl BluetoothClient {
    /// Démarre le client sur le bus système. Sans bus ou sans BlueZ, il démarre quand même :
    /// [`State::service_running`] est alors faux.
    pub fn start() -> Self {
        Self::start_with(ZbusBackend::connect)
    }

    /// Démarre avec un [`Backend`] particulier (tests, simulation). `make` s'exécute sur le fil de
    /// travail avec l'émetteur des messages et l'agent à brancher.
    pub fn start_with<B, F>(make: F) -> Self
    where
        B: Backend + 'static,
        F: FnOnce(Sender<Msg>, Arc<AgentCore>) -> B + Send + 'static,
    {
        let (messages, receiver) = mpsc::channel();
        let inner = Arc::new(Inner {
            messages: messages.clone(),
            state: Mutex::new(Arc::new(State::default())),
            subscribers: Mutex::new(Vec::new()),
            worker: Mutex::new(None),
        });

        let weak = Arc::downgrade(&inner);
        let sink = Mutex::new(messages.clone());
        let handle = thread::Builder::new()
            .name("opela-bluetooth".into())
            .spawn(move || {
                let agent = Arc::new(AgentCore::new(move |event: AgentEvent| {
                    let sender = sink.lock().unwrap_or_else(|e| e.into_inner());
                    let _ = sender.send(Msg::Agent(event));
                }));
                let backend = make(messages, agent.clone());
                run(Controller::new(backend, agent), &receiver, &weak);
            });
        match handle {
            Ok(handle) => {
                *inner.worker.lock().unwrap_or_else(|e| e.into_inner()) = Some(handle);
            }
            Err(error) => tracing::error!("bluetooth : fil de travail non démarré : {error}"),
        }
        Self { inner }
    }

    /// Dernier instantané publié.
    pub fn state(&self) -> Arc<State> {
        self.inner.state.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    /// Flux des instantanés : un nouveau à chaque changement d'état (le premier est l'état
    /// courant). À relayer vers le fil de l'interface avec `slint::invoke_from_event_loop`.
    /// Plusieurs abonnés sont possibles ; un récepteur abandonné est oublié.
    pub fn subscribe(&self) -> Receiver<Arc<State>> {
        let (sender, receiver) = mpsc::channel();
        let _ = sender.send(self.state());
        self.inner
            .subscribers
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(sender);
        receiver
    }

    fn send(&self, command: Command) {
        let _ = self.inner.messages.send(Msg::Command(command));
    }

    /// Allume ou éteint l'adaptateur.
    pub fn set_powered(&self, powered: bool) {
        self.send(Command::SetPowered(powered));
    }

    /// Affiche ou masque les appareils détectés sans nom.
    pub fn set_show_unnamed(&self, show: bool) {
        self.send(Command::SetShowUnnamed(show));
    }

    /// Rend la machine visible et relance la recherche.
    pub fn search(&self) {
        self.send(Command::Search);
    }

    /// Appaire l'appareil (chemin D-Bus), puis lui fait confiance et le connecte.
    pub fn pair(&self, device: &str) {
        self.send(Command::Pair(device.to_owned()));
    }

    pub fn cancel_pairing(&self, device: &str) {
        self.send(Command::CancelPairing(device.to_owned()));
    }

    pub fn connect(&self, device: &str) {
        self.send(Command::Connect(device.to_owned()));
    }

    pub fn disconnect(&self, device: &str) {
        self.send(Command::Disconnect(device.to_owned()));
    }

    /// Connexion automatique : un appareil de confiance se reconnecte sans autorisation.
    pub fn set_trusted(&self, device: &str, trusted: bool) {
        self.send(Command::SetTrusted(device.to_owned(), trusted));
    }

    /// Oublie l'appareil et son appairage.
    pub fn remove(&self, device: &str) {
        self.send(Command::Remove(device.to_owned()));
    }

    /// Répond à la demande d'appairage affichée (`State::request`). `code` ne sert qu'aux demandes
    /// `Pin` (1 à 16 caractères) et `Passkey` (0 à 999999) ; faux s'il est invalide, la demande
    /// reste alors affichée.
    pub fn accept(&self, code: &str) -> bool {
        let (reply, answer) = mpsc::channel();
        self.send(Command::Accept {
            code: code.to_owned(),
            reply,
        });
        answer.recv_timeout(ACCEPT_TIMEOUT).unwrap_or_default()
    }

    /// Refuse la demande d'appairage affichée, ou la ferme (« Display », « Abandoned »).
    pub fn refuse(&self) {
        self.send(Command::Refuse);
    }

    pub fn clear_error(&self) {
        self.send(Command::ClearError);
    }
}

fn publish<B: Backend>(controller: &Controller<B>, inner: &Arc<Inner>) {
    let mut current = inner.state.lock().unwrap_or_else(|e| e.into_inner());
    if **current == *controller.state() {
        return;
    }
    let snapshot = Arc::new(controller.state().clone());
    *current = snapshot.clone();
    drop(current);
    inner
        .subscribers
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .retain(|subscriber| subscriber.send(snapshot.clone()).is_ok());
}

fn run<B: Backend>(mut controller: Controller<B>, receiver: &Receiver<Msg>, inner: &std::sync::Weak<Inner>) {
    controller.refresh();
    let publish_now = |controller: &Controller<B>| {
        if let Some(inner) = inner.upgrade() {
            publish(controller, &inner);
        }
    };
    publish_now(&controller);

    loop {
        let received = match controller.next_deadline() {
            Some(deadline) => {
                receiver.recv_timeout(deadline.saturating_duration_since(std::time::Instant::now()))
            }
            None => receiver.recv().map_err(|_| RecvTimeoutError::Disconnected),
        };
        match received {
            Ok(Msg::Shutdown) | Err(RecvTimeoutError::Disconnected) => break,
            Ok(msg) => controller.handle(msg),
            Err(RecvTimeoutError::Timeout) => controller.on_timer(std::time::Instant::now()),
        }
        publish_now(&controller);
    }
    controller.shutdown();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bluetooth::controller::Operation;
    use crate::bluetooth::types::{Adapter, BusError, Device};

    struct Quiet;
    impl Backend for Quiet {
        fn adapters(&mut self) -> Result<Vec<Adapter>, BusError> {
            Ok(vec![Adapter {
                path: "/a".into(),
                name: "pc".into(),
                powered: true,
                ..Adapter::default()
            }])
        }
        fn devices(&mut self) -> Result<Vec<Device>, BusError> {
            Ok(vec![])
        }
        fn register_agent(&mut self) -> Result<(), BusError> {
            Ok(())
        }
        fn set_powered(&mut self, _: &str, _: bool) -> Result<(), BusError> {
            Ok(())
        }
        fn set_discoverable(&mut self, _: &str, _: bool, _: u32) -> Result<(), BusError> {
            Ok(())
        }
        fn start_discovery(&mut self, _: &str) -> Result<(), BusError> {
            Ok(())
        }
        fn stop_discovery(&mut self, _: &str) -> Result<(), BusError> {
            Ok(())
        }
        fn start_operation(&mut self, _: &str, _: Operation) {}
        fn cancel_pairing(&mut self, _: &str) -> Result<(), BusError> {
            Ok(())
        }
        fn set_trusted(&mut self, _: &str, _: bool) -> Result<(), BusError> {
            Ok(())
        }
        fn remove_device(&mut self, _: &str, _: &str) -> Result<(), BusError> {
            Ok(())
        }
    }

    #[test]
    fn publishes_the_initial_state_and_updates() {
        let client = BluetoothClient::start_with(|_, _| Quiet);
        let updates = client.subscribe();
        let first = updates.recv_timeout(Duration::from_secs(5)).unwrap();
        // Le premier instantané peut être l'état vide, avant la première actualisation.
        let state = if first.service_running {
            first
        } else {
            updates.recv_timeout(Duration::from_secs(5)).unwrap()
        };
        assert!(state.powered && state.adapter_name == "pc");

        client.set_show_unnamed(true);
        let next = updates.recv_timeout(Duration::from_secs(5)).unwrap();
        assert!(next.show_unnamed);
        assert!(client.state().show_unnamed);
        assert!(!client.accept("1234") || client.state().request.is_none());
    }

    #[test]
    fn dropping_the_last_client_stops_the_worker() {
        let client = BluetoothClient::start_with(|_, _| Quiet);
        let copy = client.clone();
        drop(client);
        drop(copy); // join du fil : ne doit pas bloquer
    }
}

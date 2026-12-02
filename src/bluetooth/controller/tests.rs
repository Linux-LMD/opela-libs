use std::sync::mpsc;
use std::sync::Mutex;

use super::*;
use crate::bluetooth::agent::Reply;

const ADAPTER: &str = "/org/bluez/hci0";

struct Fake {
    adapters: Result<Vec<Adapter>, BusError>,
    devices: Vec<Device>,
    calls: Vec<String>,
    failing: HashMap<&'static str, BusError>,
}

#[derive(Clone)]
struct FakeBackend(Arc<Mutex<Fake>>);

impl FakeBackend {
    fn fake(&self) -> std::sync::MutexGuard<'_, Fake> {
        self.0.lock().unwrap()
    }

    fn record(&self, call: String, key: &'static str) -> Result<(), BusError> {
        let mut fake = self.fake();
        fake.calls.push(call);
        match fake.failing.get(key) {
            Some(error) => Err(error.clone()),
            None => Ok(()),
        }
    }
}

impl Backend for FakeBackend {
    fn adapters(&mut self) -> Result<Vec<Adapter>, BusError> {
        self.fake().adapters.clone()
    }
    fn devices(&mut self) -> Result<Vec<Device>, BusError> {
        Ok(self.fake().devices.clone())
    }
    fn register_agent(&mut self) -> Result<(), BusError> {
        self.record("register".into(), "register")
    }
    fn set_powered(&mut self, _: &str, powered: bool) -> Result<(), BusError> {
        self.record(format!("powered {powered}"), "powered")
    }
    fn set_discoverable(&mut self, _: &str, on: bool, _: u32) -> Result<(), BusError> {
        self.record(format!("discoverable {on}"), "discoverable")
    }
    fn start_discovery(&mut self, _: &str) -> Result<(), BusError> {
        self.record("discovery start".into(), "discovery")
    }
    fn stop_discovery(&mut self, _: &str) -> Result<(), BusError> {
        self.record("discovery stop".into(), "stop")
    }
    fn start_operation(&mut self, device: &str, operation: Operation) {
        self.fake().calls.push(format!("{} {device}", operation.as_str()));
    }
    fn cancel_pairing(&mut self, device: &str) -> Result<(), BusError> {
        self.record(format!("cancel {device}"), "cancel")
    }
    fn set_trusted(&mut self, device: &str, trusted: bool) -> Result<(), BusError> {
        self.record(format!("trusted {device} {trusted}"), "trusted")
    }
    fn remove_device(&mut self, _: &str, device: &str) -> Result<(), BusError> {
        self.record(format!("remove {device}"), "remove")
    }
}

fn adapter(powered: bool) -> Adapter {
    Adapter {
        path: ADAPTER.into(),
        name: "pc".into(),
        powered,
        ..Adapter::default()
    }
}

fn device(id: &str, name: &str) -> Device {
    Device {
        path: format!("{ADAPTER}/dev_{id}"),
        adapter: ADAPTER.into(),
        address: id.into(),
        name: name.into(),
        named: true,
        ..Device::default()
    }
}

fn path(id: &str) -> String {
    format!("{ADAPTER}/dev_{id}")
}

struct Rig {
    controller: Controller<FakeBackend>,
    backend: FakeBackend,
    agent: Arc<AgentCore>,
    events: mpsc::Receiver<AgentEvent>,
}

impl Rig {
    fn new(powered: bool, devices: Vec<Device>) -> Self {
        let backend = FakeBackend(Arc::new(Mutex::new(Fake {
            adapters: Ok(vec![adapter(powered)]),
            devices,
            calls: Vec::new(),
            failing: HashMap::new(),
        })));
        let (tx, events) = mpsc::channel();
        let tx = Mutex::new(tx);
        let agent = Arc::new(AgentCore::new(move |e| {
            let _ = tx.lock().unwrap().send(e);
        }));
        let mut controller = Controller::new(backend.clone(), agent.clone());
        controller.refresh();
        Self {
            controller,
            backend,
            agent,
            events,
        }
    }

    /// Transmet au contrôleur les événements émis par l'agent.
    fn pump(&mut self) {
        while let Ok(event) = self.events.try_recv() {
            self.controller.handle(Msg::Agent(event));
        }
    }

    fn calls(&self) -> Vec<String> {
        self.backend.fake().calls.clone()
    }

    fn state(&self) -> &State {
        self.controller.state()
    }
}

#[test]
fn lists_are_split_and_sorted() {
    let mut connected = device("c", "Casque");
    connected.connected = true;
    connected.paired = true;
    connected.battery = Some(78);
    let mut paired_b = device("b", "souris");
    paired_b.paired = true;
    let mut paired_a = device("a", "Clavier");
    paired_a.paired = true;
    let mut near = device("n", "Montre");
    near.rssi = Some(-70);
    let mut old = device("o", "Ancien");
    old.rssi = None;
    let mut blocked = device("x", "Bloqué");
    blocked.rssi = Some(-40);
    blocked.blocked = true;

    let rig = Rig::new(true, vec![paired_b, near, connected, old, paired_a, blocked]);
    let state = rig.state();
    assert!(state.service_running && state.available && state.powered);
    assert_eq!(state.adapter_name, "pc");
    assert_eq!(state.connected.len(), 1);
    assert_eq!(state.connected[0].battery, Some(78));
    let names: Vec<_> = state.paired.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names, ["Clavier", "souris"]);
    assert_eq!(state.nearby.len(), 1);
    assert_eq!(state.nearby[0].strength, 2);
    assert_eq!(rig.calls(), ["register", "discoverable true", "discovery start"]);
    assert!(rig.agent.is_registered());
}

#[test]
fn unnamed_devices_are_hidden_until_asked() {
    let mut unnamed = device("u", "AA-BB-CC");
    unnamed.named = false;
    unnamed.rssi = Some(-50);
    let mut rig = Rig::new(true, vec![unnamed]);
    assert!(rig.state().nearby.is_empty());
    assert_eq!(rig.state().unnamed_count, 1);
    rig.controller.set_show_unnamed(true);
    assert_eq!(rig.state().nearby.len(), 1);
    assert_eq!(rig.state().nearby[0].strength, 3);
}

#[test]
fn powered_off_hides_devices_and_skips_session() {
    let mut paired = device("a", "Clavier");
    paired.paired = true;
    let rig = Rig::new(false, vec![paired]);
    assert!(rig.state().paired.is_empty());
    assert!(!rig.calls().contains(&"discovery start".to_owned()));
}

#[test]
fn service_down_is_reported() {
    let mut rig = Rig::new(true, vec![]);
    rig.backend.fake().adapters = Err(BusError::failed("absent"));
    rig.controller.refresh();
    let state = rig.state();
    assert!(!state.service_running && !state.available);
}

#[test]
fn power_failure_sets_error_and_clear_works() {
    let mut rig = Rig::new(true, vec![]);
    rig.backend
        .fake()
        .failing
        .insert("powered", BusError::failed("rfkill"));
    rig.controller.set_powered(false);
    assert_eq!(
        rig.state().error.as_deref(),
        Some("Impossible de désactiver le Bluetooth : rfkill")
    );
    rig.controller.clear_error();
    assert_eq!(rig.state().error, None);
}

#[test]
fn already_scanning_is_not_an_error() {
    let mut rig = Rig::new(true, vec![]);
    rig.backend.fake().failing.insert(
        "discovery",
        BusError::new(ERROR_IN_PROGRESS, "Operation already in progress"),
    );
    rig.controller.search();
    assert_eq!(rig.state().error, None);
    rig.backend
        .fake()
        .failing
        .insert("discovery", BusError::failed("boom"));
    rig.controller.search();
    assert!(rig.state().error.as_deref().unwrap().contains("boom"));
}

#[test]
fn incoming_confirmation_roundtrip() {
    let mut rig = Rig::new(true, vec![device("a", "Téléphone")]);
    let mut answer = rig.agent.request_confirmation(&path("a"), 42);
    rig.pump();
    let request = rig.state().request.clone().unwrap();
    assert_eq!(request.kind, RequestKind::Confirm);
    assert_eq!(request.code, "000042");
    assert_eq!(request.device_name, "Téléphone");

    assert!(rig.controller.accept(""));
    assert_eq!(rig.state().request, None);
    assert_eq!(answer.try_recv().unwrap(), Some(Ok(Reply::Unit)));
}

#[test]
fn unknown_device_gets_a_placeholder_name() {
    let mut rig = Rig::new(true, vec![]);
    let _answer = rig.agent.request_authorization("/org/bluez/hci0/dev_new");
    rig.pump();
    assert_eq!(
        rig.state().request.as_ref().unwrap().device_name,
        "Appareil inconnu"
    );
}

#[test]
fn pin_and_passkey_validation() {
    let mut rig = Rig::new(true, vec![device("a", "Clavier")]);
    let mut pin = rig.agent.request_pin_code(&path("a"));
    rig.pump();
    assert!(!rig.controller.accept(""));
    assert!(rig.state().request.is_some(), "reste affichée");
    assert!(rig.controller.accept("1234"));
    assert_eq!(pin.try_recv().unwrap(), Some(Ok(Reply::PinCode("1234".into()))));

    let mut key = rig.agent.request_passkey(&path("a"));
    rig.pump();
    assert!(!rig.controller.accept("abc"));
    assert!(!rig.controller.accept("1000000"));
    assert!(rig.controller.accept("000123"));
    assert_eq!(key.try_recv().unwrap(), Some(Ok(Reply::Passkey(123))));
}

#[test]
fn refuse_rejects_and_marks_local_pairing() {
    let mut rig = Rig::new(true, vec![device("a", "Casque")]);
    rig.controller.pair(&path("a"));
    let mut answer = rig.agent.request_confirmation(&path("a"), 1);
    rig.pump();
    rig.controller.refuse();
    assert_eq!(rig.state().request, None);
    assert!(answer.try_recv().unwrap().unwrap().is_err());

    // L'échec attendu de Pair ne produit ni erreur ni demande « abandonnée ».
    let failure = BusError::new("org.bluez.Error.AuthenticationRejected", "rejeté");
    rig.controller.handle(Msg::OperationFinished {
        device: path("a"),
        operation: Operation::Pair,
        result: Err(failure),
    });
    assert_eq!(rig.state().error, None);
    assert_eq!(rig.state().request, None);
}

#[test]
fn refuse_on_displayed_code_cancels_pairing() {
    let mut rig = Rig::new(true, vec![device("a", "Casque")]);
    rig.agent.display_passkey(&path("a"), 7, 0);
    rig.pump();
    assert_eq!(rig.state().request.as_ref().unwrap().code, "000007");
    rig.controller.refuse();
    assert!(rig.calls().contains(&format!("cancel {}", path("a"))));
    assert_eq!(rig.state().request, None);
}

#[test]
fn displayed_code_closes_when_device_connects() {
    let mut near = device("a", "Casque");
    near.rssi = Some(-50);
    let mut rig = Rig::new(true, vec![near.clone()]);
    rig.agent.display_pin_code(&path("a"), "1234");
    rig.pump();
    assert!(rig.state().request.is_some());
    near.paired = true;
    rig.backend.fake().devices = vec![near];
    rig.controller.refresh();
    assert_eq!(rig.state().request, None);
}

#[test]
fn pair_success_trusts_then_connects() {
    let mut near = device("a", "Casque");
    near.rssi = Some(-50);
    let mut rig = Rig::new(true, vec![near]);
    rig.controller.pair(&path("a"));
    assert_eq!(rig.state().nearby[0].operation, Some(Operation::Pair));

    rig.controller.handle(Msg::OperationFinished {
        device: path("a"),
        operation: Operation::Pair,
        result: Ok(()),
    });
    let calls = rig.calls();
    let n = calls.len();
    assert_eq!(calls[n - 2], format!("trusted {} true", path("a")));
    assert_eq!(calls[n - 1], format!("Connect {}", path("a")));
    assert_eq!(rig.state().nearby[0].operation, Some(Operation::Connect));
}

#[test]
fn connect_failure_names_the_device() {
    let mut paired = device("a", "Enceinte");
    paired.paired = true;
    let mut rig = Rig::new(true, vec![paired]);
    rig.controller.handle(Msg::Command(Command::Connect(path("a"))));
    rig.controller.handle(Msg::OperationFinished {
        device: path("a"),
        operation: Operation::Connect,
        result: Err(BusError::failed("hors de portée")),
    });
    assert_eq!(
        rig.state().error.as_deref(),
        Some("Impossible de connecter « Enceinte » : hors de portée")
    );
    assert_eq!(rig.state().paired[0].operation, None);
}

#[test]
fn remote_cancel_shows_abandoned_unless_local() {
    let mut rig = Rig::new(true, vec![device("a", "Casque")]);
    let _answer = rig.agent.request_confirmation(&path("a"), 5);
    rig.pump();
    rig.agent.cancel();
    rig.pump();
    assert_eq!(rig.state().request.as_ref().unwrap().kind, RequestKind::Abandoned);
    assert!(rig.controller.accept(""));
    assert_eq!(rig.state().request, None);
}

#[test]
fn release_clears_everything_and_reschedules() {
    let mut rig = Rig::new(true, vec![device("a", "Casque")]);
    let _answer = rig.agent.request_pin_code(&path("a"));
    rig.pump();
    rig.agent.release();
    rig.pump();
    assert_eq!(rig.state().request, None);
    assert!(!rig.agent.is_registered());
    assert!(rig.controller.next_deadline().is_some());
    // L'actualisation suivante déclare de nouveau l'agent.
    rig.controller.on_timer(Instant::now() + Duration::from_secs(1));
    assert!(rig.agent.is_registered());
    let registers = rig.calls().iter().filter(|c| *c == "register").count();
    assert_eq!(registers, 2);
}

#[test]
fn refresh_is_debounced() {
    let mut rig = Rig::new(true, vec![]);
    rig.controller.handle(Msg::BusChanged);
    let first = rig.controller.next_deadline().unwrap();
    rig.controller.handle(Msg::BusChanged);
    assert_eq!(rig.controller.next_deadline(), Some(first));
    rig.controller.on_timer(first - Duration::from_millis(1));
    assert!(rig.controller.next_deadline().is_some());
    rig.controller.on_timer(first);
    assert_eq!(rig.controller.next_deadline(), None);
}

#[test]
fn shutdown_undoes_what_this_session_did() {
    let mut rig = Rig::new(true, vec![]);
    rig.controller.shutdown();
    let calls = rig.calls();
    assert!(calls.contains(&"discovery stop".to_owned()));
    assert!(calls.contains(&"discoverable false".to_owned()));
}

#[test]
fn remove_and_trust_call_the_backend() {
    let mut rig = Rig::new(true, vec![]);
    rig.controller.remove(&path("a"));
    rig.controller.set_trusted(&path("a"), false);
    let calls = rig.calls();
    assert!(calls.contains(&format!("remove {}", path("a"))));
    assert!(calls.contains(&format!("trusted {} false", path("a"))));
}

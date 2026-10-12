//! The link to `ork daemon`, kept by a background thread: it connects (starting the daemon
//! through the app's [`Starter`] when nothing answers), subscribes, asks for the first state and
//! then forwards every push to the window as a [`LinkEvent`], waking it with
//! `ctx.request_repaint()`. When the daemon goes away it says so and tries again.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use orkestar_ipc::{Client, IpcError};
use orkestar_proto::ipc::HelloReply;
use serde_json::{Value, json};

use crate::state::LinkEvent;

/// How long a hello may take.
const HELLO_TIMEOUT: Duration = Duration::from_secs(5);
/// Requests once connected.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(60);
/// `doctor` asks both agent CLIs, which can take a while.
const DOCTOR_TIMEOUT: Duration = Duration::from_secs(90);
/// How long the daemon may take to answer after it was started.
const START_WAIT: Duration = Duration::from_secs(8);
/// How many tasks the window keeps.
const TASKS_LIMIT: u32 = 200;

/// Starts `ork daemon` (the desktop app knows where `ork` is; the UI does not). Returns once
/// it was asked to start; the link then waits for it to answer.
pub type Starter = Box<dyn FnMut() -> Result<(), String> + Send>;

pub struct LinkConfig {
    /// `~/.orkestar/ork.sock`.
    pub socket: PathBuf,
    /// The name this client gives in `hello`.
    pub client: String,
    /// `None`: never start the daemon, only wait for one.
    pub starter: Option<Starter>,
    /// Pause before trying again.
    pub retry: Duration,
}

type SharedClient = Arc<Mutex<Option<Arc<Client>>>>;

/// The window's end of the link.
pub struct DaemonLink {
    events: Receiver<LinkEvent>,
    sender: Sender<LinkEvent>,
    client: SharedClient,
    ctx: egui::Context,
}

impl DaemonLink {
    /// Start the background thread.
    pub fn spawn(config: LinkConfig, ctx: egui::Context) -> Self {
        let (tx, rx) = channel();
        let client: SharedClient = Arc::default();
        let (thread_tx, thread_client, thread_ctx) = (tx.clone(), Arc::clone(&client), ctx.clone());
        let spawned =
            std::thread::Builder::new().name("orkestar-daemon-link".into()).spawn(move || run(config, &thread_tx, &thread_client, &thread_ctx));
        if let Err(e) = spawned {
            let _ = tx.send(LinkEvent::Unavailable(format!("ne mogu da pokrenem nit za vezu sa daemon-om: {e}")));
        }
        Self { events: rx, sender: tx, client, ctx }
    }

    /// Everything the daemon said since the last frame.
    pub fn drain(&self) -> Vec<LinkEvent> {
        self.events.try_iter().collect()
    }

    pub fn is_connected(&self) -> bool {
        self.client.lock().unwrap_or_else(PoisonError::into_inner).is_some()
    }

    /// Send `method` without waiting; a failure comes back as [`LinkEvent::Failed`]. The result
    /// itself comes back through the daemon's pushes.
    pub fn request(&self, method: &str, params: Value) {
        let client = self.client.lock().unwrap_or_else(PoisonError::into_inner).clone();
        let (tx, ctx, method) = (self.sender.clone(), self.ctx.clone(), method.to_owned());
        let Some(client) = client else {
            let _ = tx.send(LinkEvent::Failed { method, error: "daemon nije povezan".into() });
            return;
        };
        std::thread::spawn(move || {
            if let Err(e) = client.request(&method, params) {
                let _ = tx.send(LinkEvent::Failed { method, error: e.to_string() });
                ctx.request_repaint();
            }
        });
    }
}

/// Whether the window is still there to listen.
fn send(tx: &Sender<LinkEvent>, ctx: &egui::Context, event: LinkEvent) -> bool {
    let sent = tx.send(event).is_ok();
    ctx.request_repaint();
    sent
}

fn connect(config: &LinkConfig) -> Result<(Client, HelloReply), String> {
    let client = Client::connect(&config.socket).map_err(|e| e.to_string())?.with_timeout(HELLO_TIMEOUT);
    let hello = client.hello(&config.client).map_err(|e| e.to_string())?;
    Ok((client.with_timeout(REQUEST_TIMEOUT), hello))
}

/// Connect, or start the daemon and wait for it.
fn reach(config: &mut LinkConfig, tx: &Sender<LinkEvent>, ctx: &egui::Context) -> Result<(Client, HelloReply), String> {
    let first = match connect(config) {
        Ok(ok) => return Ok(ok),
        Err(e) => e,
    };
    let Some(starter) = config.starter.as_mut() else { return Err(first) };
    send(tx, ctx, LinkEvent::Starting);
    starter()?;
    let deadline = Instant::now() + START_WAIT;
    loop {
        match connect(config) {
            Ok(ok) => return Ok(ok),
            Err(e) if Instant::now() >= deadline => return Err(format!("pokrenut je, ali se ne javlja: {e}")),
            Err(_) => std::thread::sleep(Duration::from_millis(100)),
        }
    }
}

fn run(mut config: LinkConfig, tx: &Sender<LinkEvent>, shared: &SharedClient, ctx: &egui::Context) {
    loop {
        if !send(tx, ctx, LinkEvent::Connecting) {
            return;
        }
        let (client, hello) = match reach(&mut config, tx, ctx) {
            Ok(ok) => ok,
            Err(why) => {
                if !send(tx, ctx, LinkEvent::Unavailable(why)) {
                    return;
                }
                std::thread::sleep(config.retry);
                continue;
            }
        };
        let client = Arc::new(client);
        // Subscribed before the first state is asked for: nothing in between is missed.
        let pushes = match client.subscribe() {
            Ok(p) => p,
            Err(e) => {
                send(tx, ctx, LinkEvent::Unavailable(e.to_string()));
                std::thread::sleep(config.retry);
                continue;
            }
        };
        *shared.lock().unwrap_or_else(PoisonError::into_inner) = Some(Arc::clone(&client));
        if !send(tx, ctx, LinkEvent::Connected(hello)) {
            return;
        }
        first_state(&config, &client, tx, ctx);
        for push in pushes.iter() {
            if !send(tx, ctx, LinkEvent::Push(push)) {
                return;
            }
        }
        shared.lock().unwrap_or_else(PoisonError::into_inner).take();
        if !send(tx, ctx, LinkEvent::Unavailable(IpcError::Closed.to_string())) {
            return;
        }
        std::thread::sleep(config.retry);
    }
}

/// Tasks and apps right away; `doctor` (the subscription badges) on its own connection and
/// thread, as the agent CLIs can take a while to answer.
fn first_state(config: &LinkConfig, client: &Client, tx: &Sender<LinkEvent>, ctx: &egui::Context) {
    let fail = |method: &str, e: IpcError| send(tx, ctx, LinkEvent::Failed { method: method.into(), error: e.to_string() });
    match client.call("tasks.list", &json!({"limit": TASKS_LIMIT})) {
        Ok(tasks) => send(tx, ctx, LinkEvent::Tasks(tasks)),
        Err(e) => fail("tasks.list", e),
    };
    match client.call("apps.list", &Value::Null) {
        Ok(apps) => send(tx, ctx, LinkEvent::Apps(apps)),
        Err(e) => fail("apps.list", e),
    };
    let (socket, name, tx, ctx) = (config.socket.clone(), config.client.clone(), tx.clone(), ctx.clone());
    std::thread::spawn(move || {
        let report = Client::connect(&socket).and_then(|c| {
            let c = c.with_timeout(HELLO_TIMEOUT);
            c.hello(&name)?;
            c.with_timeout(DOCTOR_TIMEOUT).request("doctor", Value::Null).and_then(|v| Ok(serde_json::from_value(v)?))
        });
        let event = match report {
            Ok(report) => LinkEvent::Doctor(report),
            Err(e) => LinkEvent::Failed { method: "doctor".into(), error: e.to_string() },
        };
        send(&tx, &ctx, event);
    });
}

//! The link to `craftcrew daemon`, kept by a background thread: it connects (starting the daemon
//! through the app's [`Starter`] when nothing answers), subscribes, asks for the first state and
//! then forwards every push to the window as a [`LinkEvent`], waking it with
//! `ctx.request_repaint()`. When the daemon goes away it says so and tries again.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use craftcrew_ipc::{Client, IpcError};
use craftcrew_proto::CraftApp;
use craftcrew_proto::ipc::{ApprovalInfo, HelloReply, TaskEvent, TaskInfo, TaskSummary};
use craftcrew_proto::results::SessionResults;
use serde_json::{Value, json};

use crate::files::{self, Listing};
use crate::state::{AppOp, Defaults, LinkEvent};
use crate::task_detail::TaskDetail;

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
/// An app action (`updates.prepare` downloads a DMG; a restart waits for the app to quit).
const APP_OP_TIMEOUT: Duration = Duration::from_secs(15 * 60);
/// How often the apps are asked for again: the user may quit or open one on their own.
const APPS_REFRESH: Duration = Duration::from_secs(10);

/// Starts `craftcrew daemon` (the desktop app knows where `craftcrew` is; the UI does not). Returns once
/// it was asked to start; the link then waits for it to answer.
pub type Starter = Box<dyn FnMut() -> Result<(), String> + Send>;

pub struct LinkConfig {
    /// `~/.craftcrew/craftcrew.sock`.
    pub socket: PathBuf,
    /// The name this client gives in `hello`.
    pub client: String,
    /// `None`: never start the daemon, only wait for one.
    pub starter: Option<Starter>,
    /// Pause before trying again.
    pub retry: Duration,
}

type SharedClient = Arc<Mutex<Option<Arc<Client>>>>;

/// One save of the Settings screen, waiting for its turn (see [`DaemonLink::save`]).
struct Save {
    client: Arc<Client>,
    key: String,
    method: String,
    params: Value,
    done: fn(&Value) -> String,
}

/// The window's end of the link.
pub struct DaemonLink {
    events: Receiver<LinkEvent>,
    sender: Sender<LinkEvent>,
    /// The saves, in the order the window made them: one thread sends them one after the other.
    saves: Sender<Save>,
    client: SharedClient,
    ctx: egui::Context,
    socket: PathBuf,
    name: String,
}

impl DaemonLink {
    /// Start the background thread.
    pub fn spawn(config: LinkConfig, ctx: egui::Context) -> Self {
        let (tx, rx) = channel();
        let client: SharedClient = Arc::default();
        let (socket, name) = (config.socket.clone(), config.client.clone());
        let (thread_tx, thread_client, thread_ctx) = (tx.clone(), Arc::clone(&client), ctx.clone());
        let spawned =
            std::thread::Builder::new().name("craftcrew-daemon-link".into()).spawn(move || run(config, &thread_tx, &thread_client, &thread_ctx));
        if let Err(e) = spawned {
            let _ = tx.send(LinkEvent::Unavailable(format!("cannot start the thread for the daemon link: {e}")));
        }
        let (saves, waiting) = channel();
        let (save_tx, save_ctx) = (tx.clone(), ctx.clone());
        // Without this thread every save answers "cannot be sent" (the receiver is gone).
        let _ = std::thread::Builder::new().name("craftcrew-daemon-saves".into()).spawn(move || run_saves(&waiting, &save_tx, &save_ctx));
        Self { events: rx, sender: tx, saves, client, ctx, socket, name }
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
            let _ = tx.send(LinkEvent::Failed { method, error: "the daemon is not connected".into() });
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

impl DaemonLink {
    /// Send `method` on a thread; `done` makes the answer (or the error) a [`LinkEvent`], or
    /// nothing (when a push says it anyway).
    pub fn call(&self, method: &str, params: Value, done: impl FnOnce(Result<Value, String>) -> Option<LinkEvent> + Send + 'static) {
        let client = self.client.lock().unwrap_or_else(PoisonError::into_inner).clone();
        let (tx, ctx, method) = (self.sender.clone(), self.ctx.clone(), method.to_owned());
        let Some(client) = client else {
            if let Some(event) = done(Err("the daemon is not connected".into())) {
                send(&tx, &ctx, event);
            }
            return;
        };
        std::thread::spawn(move || {
            let result = client.request(&method, params).map_err(|e| e.to_string());
            if let Some(event) = done(result) {
                send(&tx, &ctx, event);
            }
        });
    }

    /// `method` on a connection of its own that waits up to `timeout` for the answer (an install
    /// that takes long); `done` as for [`Self::call`]. What is pushed meanwhile comes over the
    /// link's own connection.
    pub fn call_patiently(
        &self,
        method: &str,
        params: Value,
        timeout: Duration,
        done: impl FnOnce(Result<Value, String>) -> Option<LinkEvent> + Send + 'static,
    ) {
        let (socket, name, tx, ctx, method) = (self.socket.clone(), self.name.clone(), self.sender.clone(), self.ctx.clone(), method.to_owned());
        std::thread::spawn(move || {
            let answer = open(&socket, &name, timeout).and_then(|c| c.call::<_, Value>(&method, &params)).map_err(|e| e.to_string());
            if let Some(event) = done(answer) {
                send(&tx, &ctx, event);
            }
        });
    }

    /// Load task `id` in full (its info, every event, the approvals still waiting):
    /// [`LinkEvent::TaskLoaded`], or [`LinkEvent::TaskError`].
    pub fn load_task(&self, id: &str) {
        let client = self.client.lock().unwrap_or_else(PoisonError::into_inner).clone();
        let (tx, ctx, id) = (self.sender.clone(), self.ctx.clone(), id.to_owned());
        let Some(client) = client else {
            send(&tx, &ctx, LinkEvent::TaskError { task_id: id, error: "the daemon is not connected".into() });
            return;
        };
        std::thread::spawn(move || {
            let loaded = (|| -> Result<TaskDetail, IpcError> {
                let info: TaskInfo = client.call("tasks.get", &json!({"id": id}))?;
                let events: Vec<TaskEvent> = client.call("tasks.events", &json!({"id": id}))?;
                let approvals: Vec<ApprovalInfo> = client.call("approvals.list", &json!({"task_id": id}))?;
                // The folder is read here, on this thread, with the task.
                let found = task_files(Some(&client), &id, info.summary.session.as_deref(), &info.workdir);
                let mut detail = TaskDetail::new(info, events.into_iter().map(|e| e.event).collect(), approvals);
                detail.scanned(found);
                detail.stale = false;
                Ok(detail)
            })();
            let event = match loaded {
                Ok(detail) => LinkEvent::TaskLoaded(Box::new(detail)),
                Err(e) => LinkEvent::TaskError { task_id: id, error: e.to_string() },
            };
            send(&tx, &ctx, event);
        });
    }

    /// What task `id` made, or what is in its folder `workdir` (read on a thread of its own):
    /// [`LinkEvent::TaskFiles`]. `session`: the session it is a message of, whose manifests say
    /// what it made.
    pub fn scan_task(&self, id: &str, session: Option<&str>, workdir: &str) {
        let client = self.client.lock().unwrap_or_else(PoisonError::into_inner).clone();
        let (tx, ctx) = (self.sender.clone(), self.ctx.clone());
        let (id, session, workdir) = (id.to_owned(), session.map(str::to_owned), workdir.to_owned());
        std::thread::spawn(move || {
            let found = task_files(client.as_deref(), &id, session.as_deref(), &workdir);
            send(&tx, &ctx, LinkEvent::TaskFiles { task_id: id, found });
        });
    }

    /// What the messages of `session` made (`sessions.results`; none from a daemon without it)
    /// and what else is in its folder `workdir`, read on a thread of its own:
    /// [`LinkEvent::SessionFiles`].
    pub fn scan_session(&self, session: &str, workdir: &str) {
        let client = self.client.lock().unwrap_or_else(PoisonError::into_inner).clone();
        let (tx, ctx, session, workdir) = (self.sender.clone(), self.ctx.clone(), session.to_owned(), workdir.to_owned());
        std::thread::spawn(move || {
            let manifests = client
                .and_then(|c| c.call::<_, SessionResults>("sessions.results", &json!({"id": session})).ok())
                .map(|r| r.manifests)
                .unwrap_or_default();
            let listing = Listing::new(&workdir, &manifests, files::scan(std::path::Path::new(&workdir)));
            send(&tx, &ctx, LinkEvent::SessionFiles { session, listing: Box::new(listing) });
        });
    }

    /// The approvals of `task_id` still waiting: [`LinkEvent::Approvals`].
    pub fn load_approvals(&self, task_id: &str) {
        let task = task_id.to_owned();
        self.call("approvals.list", json!({"task_id": task_id}), move |r| {
            Some(match r.and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string())) {
                Ok(list) => LinkEvent::Approvals { task_id: task, list },
                Err(error) => LinkEvent::TaskError { task_id: task, error },
            })
        });
    }

    /// The Settings screen's data: [`LinkEvent::Settings`].
    pub fn settings(&self) {
        let client = self.client.lock().unwrap_or_else(PoisonError::into_inner).clone();
        let (tx, ctx) = (self.sender.clone(), self.ctx.clone());
        let Some(client) = client else { return };
        std::thread::spawn(move || {
            send(&tx, &ctx, settings_event(&client));
        });
    }

    /// Save something of the Settings screen: `method` with `params`; [`LinkEvent::Saved`] for
    /// `key`, then the settings again. Saves reach the daemon in the order they were made here,
    /// one after the other: of two saves of one key the later one stays.
    pub fn save(&self, key: &str, method: &str, params: Value, done: fn(&Value) -> String) {
        let client = self.client.lock().unwrap_or_else(PoisonError::into_inner).clone();
        let (tx, ctx, key, method) = (&self.sender, &self.ctx, key.to_owned(), method.to_owned());
        let Some(client) = client else {
            send(tx, ctx, LinkEvent::Saved { key, result: Err("the daemon is not connected".into()) });
            return;
        };
        if let Err(unsent) = self.saves.send(Save { client, key, method, params, done }) {
            send(tx, ctx, LinkEvent::Saved { key: unsent.0.key, result: Err("the save cannot be sent: its thread is not running".into()) });
        }
    }

    /// `updates.list`, asking GitHub again with `refresh` (else as the cache and `check_every_hours`
    /// say): [`LinkEvent::Updates`].
    /// `updates.self` (how far an update is), or with `apply` `updates.self_apply` (the user asked
    /// to update; it answers when the new app is in place): [`LinkEvent::SelfUpdate`].
    pub fn self_update(&self, apply: bool) {
        let (socket, name, tx, ctx) = (self.socket.clone(), self.name.clone(), self.sender.clone(), self.ctx.clone());
        std::thread::spawn(move || {
            let method = if apply { "updates.self_apply" } else { "updates.self" };
            let answer = open(&socket, &name, APP_OP_TIMEOUT).and_then(|c| c.call(method, &Value::Null)).map_err(|e| e.to_string());
            send(&tx, &ctx, LinkEvent::SelfUpdate(answer));
        });
    }

    /// `agents.install {agent}` for each of `agents`, one after the other (installers may take
    /// minutes and edit the same shell profile), on a connection of their own:
    /// [`LinkEvent::AgentInstalled`] for each.
    pub fn install_agents(&self, agents: Vec<craftcrew_proto::AgentKind>) {
        let (socket, name, tx, ctx) = (self.socket.clone(), self.name.clone(), self.sender.clone(), self.ctx.clone());
        std::thread::spawn(move || {
            for agent in agents {
                let answer =
                    open(&socket, &name, APP_OP_TIMEOUT).and_then(|c| c.call("agents.install", &json!({"agent": agent}))).map_err(|e| e.to_string());
                send(&tx, &ctx, LinkEvent::AgentInstalled(agent, answer));
            }
        });
    }

    /// `doctor` on a connection of its own: [`LinkEvent::Doctor`].
    pub fn doctor(&self) {
        let (socket, name, tx, ctx) = (self.socket.clone(), self.name.clone(), self.sender.clone(), self.ctx.clone());
        std::thread::spawn(move || {
            let report = open(&socket, &name, DOCTOR_TIMEOUT).and_then(|c| Ok(serde_json::from_value(c.request("doctor", Value::Null)?)?));
            let event = match report {
                Ok(report) => LinkEvent::Doctor(report),
                Err(e) => LinkEvent::Failed { method: "doctor".into(), error: e.to_string() },
            };
            send(&tx, &ctx, event);
        });
    }

    pub fn updates(&self, refresh: bool) {
        let (socket, name, tx, ctx) = (self.socket.clone(), self.name.clone(), self.sender.clone(), self.ctx.clone());
        std::thread::spawn(move || {
            let event = match open(&socket, &name, APP_OP_TIMEOUT).and_then(|c| c.call("updates.list", &json!({"refresh": refresh}))) {
                Ok(list) => LinkEvent::Updates(list),
                Err(e) => LinkEvent::Failed { method: "updates.list".into(), error: e.to_string() },
            };
            send(&tx, &ctx, event);
        });
    }

    /// Ask the daemon to do `op` with `app` on a connection of its own (it may take minutes);
    /// the answer comes back as [`LinkEvent::AppOp`], then the apps as they are now.
    pub fn app_op(&self, app: CraftApp, op: AppOp) {
        let (tx, ctx, socket, name) = (self.sender.clone(), self.ctx.clone(), self.socket.clone(), self.name.clone());
        if !self.is_connected() {
            send(&tx, &ctx, LinkEvent::AppOp { app, op, result: Err("the daemon is not connected".into()) });
            return;
        }
        std::thread::spawn(move || {
            let (method, params) = op.request(app);
            let client = open(&socket, &name, APP_OP_TIMEOUT);
            let result = client.as_ref().map_err(ToString::to_string).and_then(|c| c.request(method, params).map_err(|e| e.to_string()));
            let refresh = !matches!(op, AppOp::Prepare(_));
            let installs = matches!(op, AppOp::Apply { .. });
            send(&tx, &ctx, LinkEvent::AppOp { app, op, result });
            if refresh
                && let Ok(c) = &client
                && let Ok(apps) = c.call("apps.list", &Value::Null)
            {
                send(&tx, &ctx, LinkEvent::Apps(apps));
            }
            // Installed versions changed: the Updates screen and the menu's count.
            if installs
                && let Ok(c) = &client
                && let Ok(updates) = c.call("updates.list", &json!({}))
            {
                send(&tx, &ctx, LinkEvent::Updates(updates));
            }
        });
    }
}

/// The saves, one after the other in the order they were made, until the window is gone. The
/// settings are read again once nothing more waits, so a save in between does not show old values.
fn run_saves(waiting: &Receiver<Save>, tx: &Sender<LinkEvent>, ctx: &egui::Context) {
    while let Ok(first) = waiting.recv() {
        let mut next = Some(first);
        let mut last_client = None;
        while let Some(save) = next {
            let result = save.client.request(&save.method, save.params).map(|v| (save.done)(&v)).map_err(|e| e.to_string());
            if !send(tx, ctx, LinkEvent::Saved { key: save.key, result }) {
                return;
            }
            last_client = Some(save.client);
            next = waiting.try_recv().ok();
        }
        if let Some(client) = last_client
            && !send(tx, ctx, settings_event(&client))
        {
            return;
        }
    }
}

/// A connection of its own, introduced, waiting up to `timeout` for answers.
fn open(socket: &std::path::Path, name: &str, timeout: Duration) -> Result<Client, IpcError> {
    let c = Client::connect(socket)?.with_timeout(HELLO_TIMEOUT);
    c.hello(name)?;
    Ok(c.with_timeout(timeout))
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
            Err(e) if Instant::now() >= deadline => return Err(format!("it started but does not answer: {e}")),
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
        loop {
            match pushes.recv_timeout(APPS_REFRESH) {
                Ok(push) => {
                    if !send(tx, ctx, LinkEvent::Push(push)) {
                        return;
                    }
                }
                // Quiet: the apps may have changed without CraftCrew (quit or opened by hand).
                Err(RecvTimeoutError::Timeout) => {
                    if let Ok(apps) = client.call("apps.list", &Value::Null)
                        && !send(tx, ctx, LinkEvent::Apps(apps))
                    {
                        return;
                    }
                }
                Err(RecvTimeoutError::Disconnected) => break,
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
    match client.call::<_, Vec<TaskSummary>>("tasks.list", &json!({"limit": TASKS_LIMIT})) {
        Ok(tasks) => {
            find_shots(config, &tasks, tx, ctx);
            send(tx, ctx, LinkEvent::Tasks(tasks))
        }
        Err(e) => fail("tasks.list", e),
    };
    match client.call("apps.list", &Value::Null) {
        Ok(apps) => send(tx, ctx, LinkEvent::Apps(apps)),
        Err(e) => fail("apps.list", e),
    };
    send(tx, ctx, LinkEvent::Config(defaults(client)));
    send(tx, ctx, LinkEvent::AgentDefaults(agent_defaults(client)));
    // CraftCrew's own newest release (it may ask GitHub): on its own connection.
    let (socket, name, update_tx, update_ctx) = (config.socket.clone(), config.client.clone(), tx.clone(), ctx.clone());
    std::thread::spawn(move || {
        let answer = open(&socket, &name, APP_OP_TIMEOUT).and_then(|c| c.call("updates.self", &Value::Null)).map_err(|e| e.to_string());
        send(&update_tx, &update_ctx, LinkEvent::SelfUpdate(answer));
    });
    let (socket, name, tx, ctx) = (config.socket.clone(), config.client.clone(), tx.clone(), ctx.clone());
    std::thread::spawn(move || {
        let report = open(&socket, &name, DOCTOR_TIMEOUT).and_then(|c| Ok(serde_json::from_value(c.request("doctor", Value::Null)?)?));
        let event = match report {
            Ok(report) => LinkEvent::Doctor(report),
            Err(e) => LinkEvent::Failed { method: "doctor".into(), error: e.to_string() },
        };
        send(&tx, &ctx, event);
    });
}

/// The newest screenshot of each app, from the folder of its newest task (`screenshots/NN-<app>.png`),
/// on a thread of its own.
fn find_shots(config: &LinkConfig, tasks: &[TaskSummary], tx: &Sender<LinkEvent>, ctx: &egui::Context) {
    // Newest first: the first task of each app.
    let mut newest: Vec<(CraftApp, String)> = Vec::new();
    for t in tasks {
        for app in &t.apps {
            if !newest.iter().any(|(a, _)| a == app) {
                newest.push((*app, t.id.clone()));
            }
        }
    }
    if newest.is_empty() {
        return;
    }
    let (socket, name, tx, ctx) = (config.socket.clone(), config.client.clone(), tx.clone(), ctx.clone());
    std::thread::spawn(move || {
        let Ok(client) = open(&socket, &name, HELLO_TIMEOUT) else { return };
        for (app, id) in newest {
            let Ok(info) = client.call::<_, TaskInfo>("tasks.get", &json!({"id": id})) else { continue };
            if let Some(path) = newest_shot(&PathBuf::from(info.workdir).join("screenshots"), app)
                && !send(&tx, &ctx, LinkEvent::Shot { app, path: path.display().to_string() })
            {
                return;
            }
        }
    });
}

/// What task `id` made: its message's manifest when it is a session's (and the daemon keeps
/// them), else its folder.
fn task_files(client: Option<&Client>, id: &str, session: Option<&str>, workdir: &str) -> files::Scan {
    let manifest = session
        .zip(client)
        .and_then(|(session, c)| c.call::<_, SessionResults>("sessions.results", &json!({"id": session, "message": id})).ok())
        .and_then(|r| r.manifests.into_iter().next());
    files::of_task(id, workdir, manifest.as_ref())
}

/// The last `NN-<app>.png` in `dir` (the names sort by their number).
pub fn newest_shot(dir: &std::path::Path, app: CraftApp) -> Option<PathBuf> {
    let suffix = format!("-{}.png", app.as_str());
    let mut shots: Vec<PathBuf> = std::fs::read_dir(dir)
        .ok()?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.ends_with(&suffix)))
        .collect();
    shots.sort();
    shots.pop()
}

/// The prompt bar's defaults from `config.toml`; a key that cannot be read keeps its default.
fn defaults(client: &Client) -> Defaults {
    let get = |key: &str| -> Option<String> {
        client.request("config.get", json!({"key": key})).ok().and_then(|v| v.get("value").and_then(Value::as_str).map(str::to_owned))
    };
    let d = Defaults::default();
    Defaults {
        agent: get("default_agent").and_then(|v| v.parse().ok()).unwrap_or(d.agent),
        permission: get("default_permission").and_then(|v| v.parse().ok()).unwrap_or(d.permission),
        confirm_dangerous: get("confirm_dangerous").and_then(|v| v.parse().ok()).unwrap_or(d.confirm_dangerous),
        notifications: get("ui.notifications").and_then(|v| v.parse().ok()).unwrap_or(d.notifications),
        fresh_after_tokens: get("sessions.fresh_after_tokens").and_then(|v| v.parse().ok()).unwrap_or(d.fresh_after_tokens),
        session_mode: get("sessions.default_mode").and_then(|v| v.parse().ok()).unwrap_or(d.session_mode),
        auto_accept: get("sessions.auto_accept").and_then(|v| v.parse().ok()).unwrap_or(d.auto_accept),
        auto_next: get("sessions.auto_next").and_then(|v| v.parse().ok()).unwrap_or(d.auto_next),
        generate_images: get("images.generate").and_then(|v| v.parse().ok()).unwrap_or(d.generate_images),
        images_per_message: get("images.max_per_message").and_then(|v| v.parse().ok()).unwrap_or(d.images_per_message),
    }
}

/// `[agents.<agent>] model` / `effort` of each agent (empty when unset, or from a daemon without
/// them).
fn agent_defaults(client: &Client) -> std::collections::BTreeMap<craftcrew_proto::AgentKind, crate::state::AgentChoice> {
    let get = |key: String| -> String {
        client
            .request("config.get", json!({"key": key}))
            .ok()
            .and_then(|v| v.get("value").and_then(Value::as_str).map(str::to_owned))
            .unwrap_or_default()
    };
    craftcrew_proto::AgentKind::ALL
        .iter()
        .map(|a| (*a, crate::state::AgentChoice { model: get(format!("agents.{a}.model")), effort: get(format!("agents.{a}.effort")) }))
        .collect()
}

/// `config.all`, `agents.limits` and `skills.list` as [`LinkEvent::Settings`] (no skills from a
/// daemon without `skills.list`).
fn settings_event(client: &Client) -> LinkEvent {
    let loaded = (|| -> Result<LinkEvent, IpcError> {
        let all = client.request("config.all", Value::Null)?;
        let limits: Vec<Value> = client.call("agents.limits", &Value::Null)?;
        let limits =
            limits.iter().filter_map(|l| Some((l.get("agent")?.as_str()?.parse().ok()?, l.get("limited_until").and_then(Value::as_i64)))).collect();
        let path = all.get("path").and_then(Value::as_str).unwrap_or_default().to_owned();
        let skills = client.call("skills.list", &Value::Null).unwrap_or_default();
        Ok(LinkEvent::Settings { path, config: all.get("config").cloned().unwrap_or(Value::Null), limits, skills })
    })();
    loaded.unwrap_or_else(|e| LinkEvent::Failed { method: "config.all".into(), error: e.to_string() })
}

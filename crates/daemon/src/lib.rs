//! `craftcrew-daemon` (L4): `craftcrew daemon`, the one background process that holds the connections
//! to the apps, the task queue and the history. Clients (`craftcrew`, the desktop app, `craftcrew mcp`) talk
//! to it over `~/.craftcrew/craftcrew.sock` (0600) with [`craftcrew_ipc`].
//!
//! - One daemon per `~/.craftcrew`: it holds an exclusive lock on `craftcrew.lock` (with its pid) for
//!   as long as it runs, so a second one refuses to start and a leftover socket is known to be
//!   stale and is removed.
//! - Methods live in a [`Registry`]; later tasks add theirs.
//! - The log is `~/.craftcrew/logs/daemon.log` ([`init_logging`]).

mod agent_install;
mod agent_models;
mod app_calls;
mod approvals;
mod attachments;
mod commands;
mod crew;
pub mod deps;
mod doctor;
mod fetch;
mod generate;
mod history;
mod hub;
mod images;
mod install;
mod media;
mod media_info;
mod media_play;
mod methods;
mod narration;
mod official;
mod origin;
mod phases;
mod probe;
mod recipes;
mod render;
mod reviews;
mod runner;
mod self_update;
mod sessions;
mod settings;
mod shrink;
mod skills;
mod started;
mod templates;
mod transcribe;
mod transfer;
mod updates;
mod watch;

use std::collections::{BTreeMap, HashMap};
use std::fs::{File, OpenOptions};
use std::io::{IsTerminal, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use craftcrew_core::db::{Db, DbError, now_ms};
use craftcrew_core::paths::{Dir, Paths, PathsError};
use craftcrew_craft::control::ControlClient;
use craftcrew_ipc::{Ctx, Handler, IpcError, Server, ServerHandle};
use craftcrew_proto::CraftApp;
use serde_json::Value;

pub use methods::builtin;

/// The daemon's version (the workspace version).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Which build of the daemon's code this is (`build.rs`): the version and a hash of the source
/// the daemon is built from. The same in `craftcrew` and `craftcrew-app` built together.
pub const BUILD_ID: &str = env!("CRAFTCREW_BUILD_ID");

/// [`BUILD_ID`], or `CRAFTCREW_BUILD_ID` from the environment (tests stand in for another build).
pub fn build_id() -> String {
    std::env::var("CRAFTCREW_BUILD_ID").ok().filter(|v| !v.is_empty()).unwrap_or_else(|| BUILD_ID.to_owned())
}

/// How often the daemon checks that its socket is still there.
const WATCHDOG_INTERVAL: Duration = Duration::from_secs(1);

#[derive(Debug, thiserror::Error)]
pub enum DaemonError {
    #[error(transparent)]
    Paths(#[from] PathsError),
    #[error(transparent)]
    Ipc(#[from] IpcError),
    #[error(transparent)]
    Db(#[from] DbError),
    #[error("daemon is already running{}", .pid.map(|p| format!(" (pid {p})")).unwrap_or_default())]
    AlreadyRunning { pid: Option<u32> },
    #[error("{path}: {source}")]
    Io { path: PathBuf, source: std::io::Error },
}

/// `~/.craftcrew/craftcrew.lock`: held by the running daemon, holds its pid.
pub fn lock_file(paths: &Paths) -> PathBuf {
    paths.home().join("craftcrew.lock")
}

/// `~/.craftcrew/logs/daemon.log`.
pub fn log_file(paths: &Paths) -> PathBuf {
    paths.dir(Dir::Logs).join("daemon.log")
}

/// Whether a daemon holds the lock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockState {
    Free,
    Held { pid: Option<u32> },
}

/// Is a daemon running for `paths` (whether or not it answers)?
pub fn lock_state(paths: &Paths) -> LockState {
    let path = lock_file(paths);
    let Ok(file) = File::open(&path) else { return LockState::Free };
    // A shared lock is refused while the daemon holds its exclusive one; it is released when
    // `file` is dropped. (`std`'s file locks: `flock` on Unix, `LockFileEx` on Windows.)
    match file.try_lock_shared() {
        Ok(()) => LockState::Free,
        Err(_) => LockState::Held { pid: read_pid(&path) },
    }
}

fn read_pid(path: &Path) -> Option<u32> {
    let mut text = String::new();
    File::open(path).ok()?.read_to_string(&mut text).ok()?;
    text.trim().parse().ok()
}

/// Take the lock and write our pid into it; the lock goes with the process.
fn acquire_lock(path: &Path) -> Result<File, DaemonError> {
    let io = |source| DaemonError::Io { path: path.to_owned(), source };
    let mut options = OpenOptions::new();
    options.read(true).write(true).create(true).truncate(false);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        options.mode(0o600);
    }
    let mut file = options.open(path).map_err(io)?;
    if file.try_lock().is_err() {
        return Err(DaemonError::AlreadyRunning { pid: read_pid(path) });
    }
    file.set_len(0).map_err(io)?;
    writeln!(file, "{}", std::process::id()).map_err(io)?;
    Ok(file)
}

/// What every method can use.
pub struct Daemon {
    pub paths: Paths,
    /// `~/.craftcrew/craftcrew.db`.
    pub db: Db,
    pub started_at: i64,
    pub server: ServerHandle,
    /// Serializes read-modify-write of `config.toml` between clients.
    pub config_lock: Mutex<()>,
    /// One start/stop/restart at a time.
    pub apps_lock: Mutex<()>,
    /// A crew's message goes on one step at a time (`crew::advance`), however many end at once.
    crew_lock: Mutex<()>,
    /// Work in phases goes one move at a time (`phases::advance`, the user's decisions).
    phases_lock: Mutex<()>,
    /// One sender at a time per session ([`Daemon::session_lock`]).
    session_locks: Mutex<HashMap<String, Arc<Mutex<()>>>>,
    /// One writer at a time of a message's results manifest (`sessions::journal`): a crew's steps
    /// end at once and share one.
    results_lock: Mutex<()>,
    /// The crew messages that were cancelled (their coordinators' ids): nothing more of them
    /// starts, whatever ends afterwards (`crew::cancel_message`).
    crew_cancelled: Mutex<std::collections::HashSet<String>>,
    /// CraftCrew's own newest release and an update the user asked for (`self_update`).
    self_update: Mutex<self_update::State>,
    /// One control-channel connection per running app; requests to one app go one at a time.
    pub clients: Mutex<HashMap<CraftApp, Arc<Mutex<ControlClient>>>>,
    /// Each app's status as it was last read, for the calls of the next moment
    /// (`app_calls::status`): one hub call asks for it several times.
    statuses: Mutex<HashMap<CraftApp, (std::time::Instant, craftcrew_proto::ipc::AppStatus)>>,
    /// The CLIs already said to be from another release than their app (`official::cli`):
    /// `(app, app version, CLI version)`, so the log says it once, not on every call.
    stale_clis: Mutex<std::collections::HashSet<(CraftApp, String, String)>>,
    /// Wakes calls waiting for an approval when one is decided.
    approvals: (Mutex<()>, std::sync::Condvar),
    /// The task queue.
    runner: runner::Runner,
    /// One official MCP server (`<app>-cli mcp`) per app, shared by its tasks.
    official: Mutex<official::Servers>,
    /// Headless sessions of the official CLIs, per (task, app) (`official::headless_*`).
    headless: Mutex<official::Headless>,
    /// The narrator's credits, last Edge call and preview playing (`narration`).
    narration: narration::State,
    /// What the dependency registry last found on this machine (`deps`).
    deps: deps::State,
    /// The media engine's server per task (`media`).
    media: media::State,
    /// Whose user was told that speech to text is not installed (`transcribe`).
    transcribe: transcribe::State,
    /// What was last said about `config.toml` (`settings`).
    settings: settings::State,
    /// When the daily cleanup of old history is looked at next (`history`).
    history: history::State,
    methods: Vec<String>,
    /// The daemon itself, for work that outlives the request that started it (a background
    /// media job); set once it is shared.
    me: std::sync::OnceLock<std::sync::Weak<Daemon>>,
}

impl Daemon {
    /// The methods the daemon answers, sorted.
    pub fn methods(&self) -> &[String] {
        &self.methods
    }

    /// The daemon as something a thread can keep, once it serves.
    pub(crate) fn shared(&self) -> Option<Arc<Daemon>> {
        self.me.get().and_then(std::sync::Weak::upgrade)
    }

    /// The lock of session `id`: whoever adds a message to a session (`sessions.send`, a task
    /// resumed, a decision on its work in phases) holds it from the check that the session is free
    /// to the new task, so two clients at once cannot both find it free. The server answers each
    /// connection on a thread of its own.
    pub(crate) fn session_lock(&self, id: &str) -> Arc<Mutex<()>> {
        Arc::clone(self.session_locks.lock().unwrap_or_else(std::sync::PoisonError::into_inner).entry(id.to_owned()).or_default())
    }
}

/// A method: params in, result or error message out.
pub type Method = Box<dyn Fn(&Daemon, &mut Ctx, Value) -> Result<Value, String> + Send + Sync>;

/// The daemon's methods by name.
#[derive(Default)]
pub struct Registry {
    methods: BTreeMap<&'static str, Method>,
}

impl Registry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add (or replace) `name`.
    pub fn add(&mut self, name: &'static str, method: impl Fn(&Daemon, &mut Ctx, Value) -> Result<Value, String> + Send + Sync + 'static) {
        self.methods.insert(name, Box::new(method));
    }

    pub fn names(&self) -> Vec<String> {
        self.methods.keys().map(|n| (*n).to_owned()).collect()
    }
}

struct Service {
    daemon: Arc<Daemon>,
    registry: Registry,
}

impl Handler for Service {
    fn handle(&self, ctx: &mut Ctx, method: &str, params: Value) -> Result<Value, String> {
        use craftcrew_proto::ipc::{ANY_VERSION_METHODS, PROTOCOL_VERSION};
        // A client of another version may see what runs and stop it, nothing else: every other
        // message could mean something different to it.
        if let Some(theirs) = ctx.protocol.filter(|p| *p != PROTOCOL_VERSION)
            && !ANY_VERSION_METHODS.contains(&method)
        {
            return Err(format!(
                "this client speaks protocol {theirs} and the daemon (CraftCrew {VERSION}) protocol {PROTOCOL_VERSION}: they are different versions of CraftCrew. \
                 The daemon answers it only `status` and `shutdown`; stop the daemon with `craftcrew daemon --stop` and run the command again"
            ));
        }
        let Some(m) = self.registry.methods.get(method) else {
            return Err(format!("unknown method \"{method}\""));
        };
        // An agent does not give itself, or work it starts, the mode that asks nothing. (A hub
        // tool's params are an app's own: they are not read here.)
        if ctx.task.is_some() && !method.starts_with("hub.") && origin::asks_for_dangerous(&params) {
            origin::not_a_task_s_own(
                &self.daemon,
                ctx,
                "ask for Dangerous mode",
                "The user chooses that mode, in the window or with `--dangerously-skip-permissions` in a terminal.",
            )?;
        }
        let result = m(&self.daemon, ctx, params);
        if let Err(e) = &result {
            log::debug!("{method}: {e}");
        }
        result
    }
}

/// How long the daemon, stopping, gives the apps it started to quit (they are asked at once).
pub const APPS_QUIT_TIMEOUT: std::time::Duration = craftcrew_craft::manage::STOP_TIMEOUT;

/// Run the daemon for `paths` with `registry` until a client asks it to stop (`shutdown`) or its
/// socket disappears. Refuses to start while another daemon runs for the same `~/.craftcrew`.
pub fn run(paths: Paths, registry: Registry) -> Result<(), DaemonError> {
    paths.ensure_home()?;
    paths.ensure(Dir::Logs)?;
    let _lock = acquire_lock(&lock_file(&paths))?;

    let socket = paths.socket();
    if std::fs::symlink_metadata(&socket).is_ok() {
        // We hold the lock, so no daemon is behind it.
        log::info!("removing stale socket {}", socket.display());
        std::fs::remove_file(&socket).map_err(|source| DaemonError::Io { path: socket.clone(), source })?;
    }
    let server = Server::bind(&socket)?;
    // Windows: no inode to watch.
    let inode = socket_id(&socket);
    if let Some(inode) = inode {
        spawn_watchdog(socket.clone(), inode, server.handle());
    }

    let db = Db::open(paths.db_file())?;
    let daemon = Daemon {
        paths,
        db,
        started_at: now_ms(),
        server: server.handle(),
        config_lock: Mutex::new(()),
        apps_lock: Mutex::new(()),
        crew_lock: Mutex::new(()),
        phases_lock: Mutex::new(()),
        session_locks: Mutex::new(HashMap::new()),
        results_lock: Mutex::new(()),
        crew_cancelled: Mutex::new(std::collections::HashSet::new()),
        self_update: Mutex::new(self_update::State::default()),
        clients: Mutex::new(HashMap::new()),
        statuses: Mutex::new(HashMap::new()),
        stale_clis: Mutex::new(std::collections::HashSet::new()),
        approvals: (Mutex::new(()), std::sync::Condvar::new()),
        official: Mutex::new(HashMap::new()),
        headless: Mutex::new(HashMap::new()),
        runner: runner::Runner::default(),
        narration: narration::State::default(),
        deps: deps::State::default(),
        media: media::State::default(),
        transcribe: transcribe::State::default(),
        settings: settings::State::default(),
        history: history::State::default(),
        methods: registry.names(),
        me: std::sync::OnceLock::new(),
    };
    // `launchctl setenv` does not outlive a logout or restart: apply always-on again.
    methods::reapply_always_on(&daemon);
    // Tasks the daemon went down under; then the queue.
    runner::recover(&daemon);
    recipes::recover(&daemon);
    let daemon = Arc::new(daemon);
    let _ = daemon.me.set(Arc::downgrade(&daemon));
    let scheduler = runner::spawn_scheduler(Arc::clone(&daemon));
    log::info!("daemon started: pid {}, version {VERSION}, socket {}", std::process::id(), socket.display());
    let served = server.run(Service { daemon: Arc::clone(&daemon), registry });
    daemon.runner.wake();
    narration::stop_preview(&daemon);
    media::stop_all(&daemon);
    if let Some(s) = scheduler {
        let _ = s.join();
    }
    // After the tasks: what CraftCrew started goes with it (`[apps_lifecycle]`).
    started::quit_on_daemon_stop(&daemon);
    served?;

    // Windows can't tell a replaced file, but no other daemon got the lock we still hold.
    if cfg!(windows) || (inode.is_some() && socket_id(&socket) == inode) {
        let _ = std::fs::remove_file(&socket);
    }
    log::info!("daemon stopped");
    Ok(())
}

/// The socket file's inode (`None` without a file, and on Windows).
fn socket_id(socket: &Path) -> Option<u64> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt as _;
        std::fs::metadata(socket).ok().map(|m| m.ino())
    }
    #[cfg(windows)]
    {
        let _ = socket;
        None
    }
}

/// Stop the daemon when its socket is removed or replaced (e.g. `~/.craftcrew` was deleted):
/// nobody can reach it any more.
fn spawn_watchdog(socket: PathBuf, inode: u64, server: ServerHandle) {
    std::thread::spawn(move || {
        while !server.is_stopping() {
            std::thread::sleep(WATCHDOG_INTERVAL);
            if socket_id(&socket) != Some(inode) {
                log::warn!("socket {} no longer exists; daemon is shutting down", socket.display());
                server.stop();
            }
        }
    });
}

/// The variable the log level is read from: `CRAFTCREW_LOG`, or `ORK_LOG` (its old name) when
/// only that one is set.
fn log_variable(is_set: impl Fn(&str) -> bool) -> &'static str {
    if is_set("CRAFTCREW_LOG") || !is_set("ORK_LOG") { "CRAFTCREW_LOG" } else { "ORK_LOG" }
}

/// Log to `~/.craftcrew/logs/daemon.log`, and to stderr too when it is a terminal
/// (`craftcrew daemon --foreground` by hand). The level comes from `CRAFTCREW_LOG` (default
/// `info`; the syntax of `env_logger`, e.g. `debug` or `craftcrew_daemon=debug`), or from `ORK_LOG`,
/// the name it had before, when that one is not set.
pub fn init_logging(paths: &Paths) -> Result<PathBuf, DaemonError> {
    paths.ensure(Dir::Logs)?;
    let path = log_file(paths);
    rotate_log(&path, LOG_MAX_BYTES);
    let file = OpenOptions::new().create(true).append(true).open(&path).map_err(|source| DaemonError::Io { path: path.clone(), source })?;
    let written = file.metadata().map_or(0, |m| m.len());
    let tee = Tee { file, stderr: std::io::stderr().is_terminal(), path: path.clone(), written, max: LOG_MAX_BYTES };
    // Already set up in this process (tests): keep the first logger.
    let variable = log_variable(|name| std::env::var_os(name).is_some_and(|v| !v.is_empty()));
    let _ = env_logger::Builder::from_env(env_logger::Env::default().filter_or(variable, "info"))
        .target(env_logger::Target::Pipe(Box::new(tee)))
        .format_timestamp_millis()
        .try_init();
    Ok(path)
}

/// `daemon.log` is put aside as `daemon.log.1` (over the one before) when it reaches this size:
/// the log takes at most twice this on disk.
pub const LOG_MAX_BYTES: u64 = 10 * 1024 * 1024;

/// The log put aside: `daemon.log.1`.
pub fn old_log_file(log: &Path) -> PathBuf {
    let mut name = log.as_os_str().to_owned();
    name.push(".1");
    PathBuf::from(name)
}

/// Put `log` aside when it has reached `max` bytes; `true` when it was. Whoever opens the log to
/// append (the daemon, and the CLI that starts it and gives it the file as stderr) calls it first.
pub fn rotate_log(log: &Path, max: u64) -> bool {
    if std::fs::metadata(log).map_or(0, |m| m.len()) < max {
        return false;
    }
    std::fs::rename(log, old_log_file(log)).is_ok()
}

struct Tee {
    file: File,
    stderr: bool,
    path: PathBuf,
    /// The size of the file as this process knows it (what was there and what it wrote).
    written: u64,
    max: u64,
}

impl Write for Tee {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        if self.stderr {
            let _ = std::io::stderr().write_all(buf);
        }
        // A record is written whole, so a file is put aside between records. What the process
        // itself prints to stderr (a panic) still goes to the file it was started with.
        if self.written >= self.max
            && rotate_log(&self.path, self.max)
            && let Ok(file) = OpenOptions::new().create(true).append(true).open(&self.path)
        {
            self.file = file;
            self.written = 0;
        }
        self.file.write_all(buf)?;
        self.written += buf.len() as u64;
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.file.flush()
    }
}

#[cfg(test)]
mod log_tests {
    use std::io::Write as _;

    use super::{Tee, log_variable, old_log_file, rotate_log};

    #[test]
    fn a_full_log_is_put_aside_and_a_new_one_started() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("daemon.log");
        // Below the size nothing happens; a log that is not there is not put aside either.
        assert!(!rotate_log(&path, 100));
        std::fs::write(&path, "x".repeat(99)).unwrap();
        assert!(!rotate_log(&path, 100));
        assert!(!old_log_file(&path).exists());

        let file = std::fs::OpenOptions::new().append(true).open(&path).unwrap();
        let mut tee = Tee { file, stderr: false, path: path.clone(), written: 99, max: 100 };
        tee.write_all(b"first record\n").unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), format!("{}first record\n", "x".repeat(99)), "a record is never cut");
        tee.write_all(b"second record\n").unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "second record\n");
        assert_eq!(std::fs::read_to_string(old_log_file(&path)).unwrap(), format!("{}first record\n", "x".repeat(99)));
        // The next full one replaces the one put aside: two files at most.
        tee.write_all("y".repeat(120).as_bytes()).unwrap();
        tee.write_all(b"third record\n").unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "third record\n");
        assert!(std::fs::read_to_string(old_log_file(&path)).unwrap().starts_with("second record\nyyy"));
        let files: Vec<_> = std::fs::read_dir(tmp.path()).unwrap().collect();
        assert_eq!(files.len(), 2);
    }

    #[test]
    fn the_log_level_comes_from_craftcrew_log_and_the_old_name_still_works() {
        assert_eq!(log_variable(|_| false), "CRAFTCREW_LOG");
        assert_eq!(log_variable(|name| name == "CRAFTCREW_LOG"), "CRAFTCREW_LOG");
        assert_eq!(log_variable(|name| name == "ORK_LOG"), "ORK_LOG");
        assert_eq!(log_variable(|_| true), "CRAFTCREW_LOG", "the new name wins");
    }
}

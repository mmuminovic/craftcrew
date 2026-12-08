//! Reaching `craftcrew daemon`: connect to it, or start it in the background and wait for `hello`;
//! and [`Link`], a connection for a long-lived client that connects again when the daemon restarts.

use std::fs::OpenOptions;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use craftcrew_core::paths::{Dir, Paths};
use craftcrew_daemon::log_file;
use craftcrew_ipc::{Client, IpcError};
use craftcrew_proto::ipc::HelloReply;
use serde_json::Value;

/// How long `craftcrew` waits for a daemon to say `hello`.
pub const HELLO_TIMEOUT: Duration = Duration::from_secs(5);
/// How long requests wait once connected.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(60);

/// What this program is, when it is not `craftcrew` the command: `craftcrew-mcp` for the MCP
/// server, `hub:<task>` for a task's hub bridge.
static CLIENT: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// Say who this program is in every `hello` from now on (once, before the first connection).
pub fn set_client(name: &str) {
    let _ = CLIENT.set(name.to_owned());
}

/// The name the daemon keeps for this connection (the first word), and the version.
fn client_name() -> String {
    format!("{} {}", CLIENT.get().map_or("craftcrew", String::as_str), env!("CARGO_PKG_VERSION"))
}

/// A daemon found on the socket.
pub enum Found {
    /// It speaks this program's protocol.
    Ours(Client, HelloReply),
    /// Another version of CraftCrew (it speaks protocol `daemon`): it answers only `status` and
    /// `shutdown`.
    Other { client: Client, daemon: u32 },
}

/// The daemon that listens on the socket, whatever version it is; `None` when nothing listens.
pub fn find(paths: &Paths) -> Result<Option<Found>, String> {
    let client = match Client::connect(&paths.socket()) {
        Ok(c) => c.with_timeout(HELLO_TIMEOUT),
        Err(IpcError::PathTooLong { .. }) => return Err(format!("the socket path is too long: {}", paths.socket().display())),
        Err(_) => return Ok(None),
    };
    match client.hello(&client_name()) {
        Ok(reply) => Ok(Some(Found::Ours(client.with_timeout(REQUEST_TIMEOUT), reply))),
        Err(IpcError::Protocol { daemon, .. }) => Ok(Some(Found::Other { client, daemon })),
        // It listens and refuses for a reason of its own: starting a second daemon would not help.
        Err(IpcError::Remote(why)) => Err(format!("the daemon refused this program: {why}")),
        // Closed while it starts or stops, or it does not answer: as if nothing listened.
        Err(_) => Ok(None),
    }
}

/// The running daemon, introduced with `hello`; `None` when nothing listens on the socket. A
/// daemon of another version of CraftCrew is an error that says how to stop it.
pub fn connect(paths: &Paths) -> Result<Option<(Client, HelloReply)>, String> {
    match find(paths)? {
        Some(Found::Ours(client, hello)) => Ok(Some((client, hello))),
        Some(Found::Other { daemon, .. }) => Err(IpcError::Protocol { daemon, client: craftcrew_proto::ipc::PROTOCOL_VERSION }.to_string()),
        None => Ok(None),
    }
}

/// Connect to the daemon, starting it first when it is not running. Second element: whether
/// this call started it.
pub fn connect_or_start(paths: &Paths) -> Result<(Client, HelloReply, bool), String> {
    if let Some((client, hello)) = connect(paths)? {
        return Ok((client, hello, false));
    }
    let mut child = start(paths)?;
    let deadline = Instant::now() + HELLO_TIMEOUT;
    while Instant::now() < deadline {
        if let Some((client, hello)) = connect(paths)? {
            return Ok((client, hello, true));
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    let exited = match child.try_wait() {
        Ok(Some(status)) => format!(" (exited with {status})"),
        _ => String::new(),
    };
    Err(format!("the daemon did not answer within {} s{exited}; see {}", HELLO_TIMEOUT.as_secs(), log_file(paths).display()))
}

/// A connection to the daemon for a client that lives long (`craftcrew mcp` runs for as long as
/// its MCP client does): when the daemon went away since the last request (it was stopped,
/// replaced by another build, or crashed), the next request connects again, starting the daemon
/// when none runs, says `hello`, and is sent once more.
///
/// A request is repeated only when the daemon cannot have carried it out: the connection was
/// already gone, or writing the request failed. When the daemon goes away while it answers, a
/// request that only reads is asked again; for any other the caller is told that its outcome is
/// not known, because asking again could do the work twice (start a second task).
pub struct Link {
    paths: Paths,
    client: Mutex<Arc<Client>>,
    timeout: Duration,
    /// One reconnect at a time.
    reconnecting: Mutex<()>,
}

impl Link {
    /// Connect to the daemon of this environment's `~/.craftcrew`, starting it when it is not
    /// running. Requests wait up to `timeout` for their answer.
    pub fn open(timeout: Duration) -> Result<Self, String> {
        let paths = Paths::from_env().map_err(|e| e.to_string())?;
        let (client, _, _) = connect_or_start(&paths).map_err(|e| crate::exit::with(crate::exit::Exit::NoDaemon, e))?;
        Ok(Self { paths, client: Mutex::new(Arc::new(client.with_timeout(timeout))), timeout, reconnecting: Mutex::new(()) })
    }

    fn current(&self) -> Arc<Client> {
        Arc::clone(&self.client.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// A connection that is not `gone`: the one another thread already made, or a new one.
    fn reconnect(&self, gone: &Arc<Client>) -> Result<Arc<Client>, String> {
        let _one = self.reconnecting.lock().unwrap_or_else(PoisonError::into_inner);
        let now = self.current();
        if !Arc::ptr_eq(&now, gone) && !now.is_closed() {
            return Ok(now);
        }
        let (client, _, _) = connect_or_start(&self.paths)
            .map_err(|e| format!("the connection to the CraftCrew daemon was lost and it could not be reached again: {e}"))?;
        let fresh = Arc::new(client.with_timeout(self.timeout));
        *self.client.lock().unwrap_or_else(PoisonError::into_inner) = Arc::clone(&fresh);
        Ok(fresh)
    }

    /// Send a request and wait for its result, connecting again when the daemon went away.
    pub fn request(&self, method: &str, params: Value) -> Result<Value, String> {
        let mut client = self.current();
        // Known to be gone before anything is sent: nothing can be done twice.
        if client.is_closed() {
            client = self.reconnect(&client)?;
        }
        match client.request(method, params.clone()) {
            Ok(value) => Ok(value),
            // Writing it failed: the daemon never got it.
            Err(IpcError::Io(_)) => self.reconnect(&client)?.request(method, params).map_err(|e| e.to_string()),
            // It was sent, and the daemon went away before answering.
            Err(IpcError::Closed) => {
                let fresh = self.reconnect(&client)?;
                if only_reads(method) {
                    fresh.request(method, params).map_err(|e| e.to_string())
                } else {
                    Err(format!(
                        "the CraftCrew daemon stopped while it was answering `{method}`. It runs again, but whether the request was carried out is not known: \
                         look at the state first (the task, recipe or session it was about), then ask again if it was not"
                    ))
                }
            }
            Err(e) => Err(e.to_string()),
        }
    }
}

/// Whether `method` only reads, so that asking it a second time changes nothing.
fn only_reads(method: &str) -> bool {
    const READS: [&str; 5] = ["status", "doctor", "hub.list", "permissions.resolve", "transfer.options"];
    const SUFFIXES: [&str; 14] = [
        ".list",
        ".get",
        ".events",
        ".status",
        ".history",
        ".stats",
        ".runs",
        ".preview",
        ".validate",
        ".problems",
        ".path",
        ".all",
        ".voices",
        ".limits",
    ];
    READS.contains(&method) || SUFFIXES.iter().any(|s| method.ends_with(s))
}

/// `craftcrew daemon --foreground` in its own process group, so it outlives this terminal command;
/// its stderr goes to the daemon log.
fn start(paths: &Paths) -> Result<std::process::Child, String> {
    paths.ensure(Dir::Logs).map_err(|e| e.to_string())?;
    let log = log_file(paths);
    craftcrew_daemon::rotate_log(&log, craftcrew_daemon::LOG_MAX_BYTES);
    let stderr = OpenOptions::new().create(true).append(true).open(&log).map_err(|e| format!("{}: {e}", log.display()))?;
    let exe = std::env::current_exe().map_err(|e| format!("cannot tell where craftcrew is: {e}"))?;
    let mut command = Command::new(exe);
    command.args(["daemon", "--foreground"]);
    // The daemon is nobody's: started by `craftcrew` that an agent ran, it does not carry that
    // task into everything it starts later.
    command.env_remove(craftcrew_proto::ipc::TASK_VAR);
    // A group of its own: Ctrl-C in this terminal does not reach the daemon.
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt as _;
        command.process_group(0);
    }
    // On Windows a console of its own that is never shown, not none (`DETACHED_PROCESS`): the
    // console programs it runs share it. Started from `craftcrew-app.exe` (a window program) it has
    // none; each program it runs is then started without a window (`craftcrew_proto::process`).
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW);
    }
    command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(stderr).spawn().map_err(|e| format!("cannot start the daemon: {e}"))
}

#[cfg(test)]
mod tests {
    use super::only_reads;

    #[test]
    fn only_requests_that_read_are_asked_twice() {
        for reads in [
            "status",
            "tasks.get",
            "tasks.list",
            "tasks.events",
            "approvals.list",
            "apps.list",
            "recipes.get",
            "phases.get",
            "sessions.list",
            "hub.list",
        ] {
            assert!(only_reads(reads), "{reads}");
        }
        for acts in [
            "tasks.enqueue",
            "tasks.continue",
            "tasks.cancel",
            "tasks.resume",
            "recipes.run",
            "transfer",
            "approvals.decide",
            "sessions.send",
            "sessions.answer",
            "phases.decide",
            "phases.start_next",
            "hub.call",
            "config.set",
            "shutdown",
            "apps.start",
        ] {
            assert!(!only_reads(acts), "{acts}");
        }
    }
}

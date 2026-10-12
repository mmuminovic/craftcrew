//! Reaching `ork daemon`: connect to it, or start it in the background and wait for `hello`.

use std::fs::OpenOptions;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use orkestar_core::paths::{Dir, Paths};
use orkestar_daemon::log_file;
use orkestar_ipc::{Client, IpcError};
use orkestar_proto::ipc::HelloReply;

/// How long `ork` waits for a daemon to say `hello`.
pub const HELLO_TIMEOUT: Duration = Duration::from_secs(5);
/// How long requests wait once connected.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(60);

fn client_name() -> String {
    format!("ork {}", env!("CARGO_PKG_VERSION"))
}

/// The running daemon, introduced with `hello`; `None` when nothing listens on the socket.
pub fn connect(paths: &Paths) -> Result<Option<(Client, HelloReply)>, String> {
    let client = match Client::connect(&paths.socket()) {
        Ok(c) => c.with_timeout(HELLO_TIMEOUT),
        Err(IpcError::PathTooLong { .. }) => return Err(format!("putanja do socket-a je predugačka: {}", paths.socket().display())),
        Err(_) => return Ok(None),
    };
    match client.hello(&client_name()) {
        Ok(reply) => Ok(Some((client.with_timeout(REQUEST_TIMEOUT), reply))),
        Err(e @ IpcError::Protocol { .. }) => Err(e.to_string()),
        Err(_) => Ok(None),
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
        Ok(Some(status)) => format!(" (izašao sa {status})"),
        _ => String::new(),
    };
    Err(format!("daemon se nije javio za {} s{exited}; vidi {}", HELLO_TIMEOUT.as_secs(), log_file(paths).display()))
}

/// `ork daemon --foreground` in its own process group, so it outlives this terminal command;
/// its stderr goes to the daemon log.
fn start(paths: &Paths) -> Result<std::process::Child, String> {
    paths.ensure(Dir::Logs).map_err(|e| e.to_string())?;
    let log = log_file(paths);
    let stderr = OpenOptions::new().create(true).append(true).open(&log).map_err(|e| format!("{}: {e}", log.display()))?;
    let exe = std::env::current_exe().map_err(|e| format!("ne znam gde je ork: {e}"))?;
    Command::new(exe)
        .args(["daemon", "--foreground"])
        .process_group(0)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(stderr)
        .spawn()
        .map_err(|e| format!("ne mogu da pokrenem daemon: {e}"))
}

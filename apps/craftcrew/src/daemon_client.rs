//! Reaching `craftcrew daemon`: connect to it, or start it in the background and wait for `hello`.

use std::fs::OpenOptions;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use craftcrew_core::paths::{Dir, Paths};
use craftcrew_daemon::log_file;
use craftcrew_ipc::{Client, IpcError};
use craftcrew_proto::ipc::HelloReply;

/// How long `craftcrew` waits for a daemon to say `hello`.
pub const HELLO_TIMEOUT: Duration = Duration::from_secs(5);
/// How long requests wait once connected.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(60);

fn client_name() -> String {
    format!("craftcrew {}", env!("CARGO_PKG_VERSION"))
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

/// `craftcrew daemon --foreground` in its own process group, so it outlives this terminal command;
/// its stderr goes to the daemon log.
fn start(paths: &Paths) -> Result<std::process::Child, String> {
    paths.ensure(Dir::Logs).map_err(|e| e.to_string())?;
    let log = log_file(paths);
    let stderr = OpenOptions::new().create(true).append(true).open(&log).map_err(|e| format!("{}: {e}", log.display()))?;
    let exe = std::env::current_exe().map_err(|e| format!("cannot tell where craftcrew is: {e}"))?;
    let mut command = Command::new(exe);
    command.args(["daemon", "--foreground"]);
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

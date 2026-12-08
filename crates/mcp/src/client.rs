//! An MCP client over a child process's stdio.
//!
//! - The server runs in a process group of its own, and stopping it stops the group: a server
//!   that started a script that started `ffmpeg` does not leave `ffmpeg` encoding.
//! - A call may take longer than the server's usual timeout ([`CallOptions::timeout`]), can be
//!   given up while it runs ([`CallOptions::cancelled`]) and can report how far it is
//!   ([`CallOptions::progress`], MCP's `progressToken`).
//! - A call that is given up (cancelled, or out of time) is told to the server
//!   (`notifications/cancelled`). A server that still answers a `ping` after that is kept; one
//!   that does not is stopped with its group and started again on the next call.

use std::ffi::OsStr;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::server::{PROTOCOL_VERSION, ToolResult};

#[derive(Debug)]
pub enum McpError {
    Start(String),
    Io(std::io::Error),
    /// The server closed its output.
    Closed,
    Timeout(Duration),
    /// The call was given up because its caller asked ([`CallOptions::cancelled`]).
    Cancelled,
    /// A JSON-RPC error reply.
    Rpc {
        code: i64,
        message: String,
    },
}

impl std::fmt::Display for McpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Start(e) => write!(f, "the MCP server did not start: {e}"),
            Self::Io(e) => write!(f, "MCP server: {e}"),
            Self::Closed => f.write_str("the MCP server closed its output"),
            Self::Timeout(d) => write!(f, "the MCP server did not answer within {} s", d.as_secs()),
            Self::Cancelled => f.write_str("the call was cancelled"),
            Self::Rpc { code, message } => write!(f, "MCP error {code}: {message}"),
        }
    }
}

impl std::error::Error for McpError {}

/// How far a long call is, as its server says (`notifications/progress`).
#[derive(Debug, Clone, PartialEq)]
pub struct Progress {
    pub progress: f64,
    pub total: Option<f64>,
    pub message: Option<String>,
}

/// How one call is watched. The default is the server's usual timeout and nothing else.
#[derive(Default)]
pub struct CallOptions<'a> {
    /// How long the call may take; `None`: the server's usual timeout.
    pub timeout: Option<Duration>,
    /// Asked several times a second while the call runs; `true` gives the call up.
    pub cancelled: Option<&'a dyn Fn() -> bool>,
    /// Called for each progress notification of this call. With it the call carries a
    /// `progressToken`, which is what makes a server report at all.
    pub progress: Option<&'a mut dyn FnMut(Progress)>,
}

/// How often [`CallOptions::cancelled`] is asked.
const CANCEL_POLL: Duration = Duration::from_millis(100);
/// How long a server has to answer a `ping` after a call was given up, to be kept.
const GIVE_UP_GRACE: Duration = Duration::from_secs(3);
/// How long a server has to end by itself once its input is closed.
const CLOSE_GRACE: Duration = Duration::from_secs(2);

/// A running MCP server and the session with it.
pub struct StdioClient {
    child: Child,
    /// `None` once closed.
    stdin: Option<ChildStdin>,
    lines: Receiver<String>,
    next_id: u64,
    timeout: Duration,
    /// A call was given up and the server did not answer afterwards: it is stuck in that call
    /// and must be stopped, not asked again.
    stuck: bool,
    /// The `initialize` result.
    pub server: Value,
}

impl std::fmt::Debug for StdioClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StdioClient").field("pid", &self.child.id()).finish_non_exhaustive()
    }
}

/// Start `command` in a process group of its own, so the whole group can be stopped with it
/// (Unix `setpgid`; Windows `CREATE_NEW_PROCESS_GROUP`, without a console window).
fn own_process_group(command: &mut std::process::Command) -> &mut std::process::Command {
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt as _;
        command.process_group(0)
    }
    #[cfg(windows)]
    {
        use craftcrew_proto::process::{CREATE_NEW_PROCESS_GROUP, CREATE_NO_WINDOW};
        use std::os::windows::process::CommandExt as _;
        command.creation_flags(CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW)
    }
}

/// End every process of the group `pid` leads (the server and whatever it started). Windows:
/// `taskkill /T /F`, the process with its tree.
fn kill_group(pid: u32) {
    #[cfg(unix)]
    {
        if let Some(group) = i32::try_from(pid).ok().and_then(rustix::process::Pid::from_raw) {
            let _ = rustix::process::kill_process_group(group, rustix::process::Signal::KILL);
        }
    }
    #[cfg(windows)]
    {
        let _ = craftcrew_proto::process::command("taskkill")
            .args(["/T", "/F", "/PID", &pid.to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}

impl StdioClient {
    /// Start `command args` with `envs` and `initialize` it.
    pub fn start<I, S>(command: &Path, args: I, envs: &[(String, String)], timeout: Duration) -> Result<Self, McpError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        Self::start_in(command, args, envs, None, timeout)
    }

    /// [`Self::start`] with `cwd` as the server's working folder (`None`: the caller's).
    pub fn start_in<I, S>(command: &Path, args: I, envs: &[(String, String)], cwd: Option<&Path>, timeout: Duration) -> Result<Self, McpError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        Self::spawn(command, args, envs, cwd, false, timeout)
    }

    /// The server `spec` describes.
    pub fn start_spec(spec: &ServerSpec) -> Result<Self, McpError> {
        Self::spawn(&spec.command, &spec.args, &spec.envs, spec.cwd.as_deref(), spec.clean_env, spec.timeout)
    }

    fn spawn<I, S>(
        command: &Path,
        args: I,
        envs: &[(String, String)],
        cwd: Option<&Path>,
        clean_env: bool,
        timeout: Duration,
    ) -> Result<Self, McpError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        let mut process = craftcrew_proto::process::command(command);
        if clean_env {
            process.env_clear();
        }
        process
            .args(args)
            .envs(envs.iter().map(|(k, v)| (k.as_str(), v.as_str())))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit());
        if let Some(cwd) = cwd {
            process.current_dir(cwd);
        }
        let mut child = own_process_group(&mut process).spawn().map_err(|e| McpError::Start(format!("{}: {e}", command.display())))?;
        let (Some(stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
            kill_group(child.id());
            let _ = child.kill();
            return Err(McpError::Start("no pipes".into()));
        };
        let lines = read_lines(stdout);
        // From here on, dropping the client (also when `initialize` fails) ends the process.
        let mut client = Self { child, stdin: Some(stdin), lines, next_id: 1, timeout, stuck: false, server: Value::Null };
        let init = client.request(
            "initialize",
            json!({"protocolVersion": PROTOCOL_VERSION, "capabilities": {}, "clientInfo": {"name": "craftcrew", "version": env!("CARGO_PKG_VERSION")}}),
        )?;
        client.server = init;
        client.notify("notifications/initialized", json!({}))?;
        Ok(client)
    }

    fn send(&mut self, message: &Value) -> Result<(), McpError> {
        let Some(stdin) = self.stdin.as_mut() else { return Err(McpError::Closed) };
        writeln!(stdin, "{message}").and_then(|()| stdin.flush()).map_err(McpError::Io)
    }

    pub fn notify(&mut self, method: &str, params: Value) -> Result<(), McpError> {
        self.send(&json!({"jsonrpc": "2.0", "method": method, "params": params}))
    }

    /// A request and its `result` (skipping notifications and other replies).
    pub fn request(&mut self, method: &str, params: Value) -> Result<Value, McpError> {
        self.request_with(method, params, CallOptions::default())
    }

    /// [`Self::request`], watched as `options` say.
    pub fn request_with(&mut self, method: &str, mut params: Value, mut options: CallOptions<'_>) -> Result<Value, McpError> {
        let id = self.next_id;
        self.next_id += 1;
        // A server reports progress only for a call that carries a token.
        let token = options.progress.is_some().then(|| Value::String(format!("craftcrew-{id}")));
        if let (Some(token), Some(map)) = (&token, params.as_object_mut()) {
            let meta = map.entry("_meta").or_insert_with(|| json!({}));
            if let Some(meta) = meta.as_object_mut() {
                meta.insert("progressToken".to_owned(), token.clone());
            }
        }
        self.send(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))?;
        let timeout = options.timeout.unwrap_or(self.timeout);
        let deadline = Instant::now() + timeout;
        loop {
            if options.cancelled.is_some_and(|cancelled| cancelled()) {
                self.give_up(id, "cancelled");
                return Err(McpError::Cancelled);
            }
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                self.give_up(id, "timed out");
                return Err(McpError::Timeout(timeout));
            }
            // Without someone to ask, one wait to the deadline: no waking up for nothing.
            let wait = if options.cancelled.is_some() { left.min(CANCEL_POLL) } else { left };
            let line = match self.lines.recv_timeout(wait) {
                Ok(line) => line,
                Err(RecvTimeoutError::Timeout) => continue,
                Err(RecvTimeoutError::Disconnected) => return Err(McpError::Closed),
            };
            let Ok(reply) = serde_json::from_str::<Value>(&line) else { continue };
            if reply.get("method").and_then(Value::as_str) == Some("notifications/progress") {
                let said = reply.get("params");
                if let (Some(report), Some(said)) = (options.progress.as_mut(), said)
                    && token.is_some()
                    && said.get("progressToken") == token.as_ref()
                {
                    report(Progress {
                        progress: said.get("progress").and_then(Value::as_f64).unwrap_or(0.0),
                        total: said.get("total").and_then(Value::as_f64),
                        message: said.get("message").and_then(Value::as_str).map(str::to_owned),
                    });
                }
                continue;
            }
            if reply.get("id").and_then(Value::as_u64) != Some(id) {
                continue;
            }
            if let Some(e) = reply.get("error") {
                return Err(McpError::Rpc {
                    code: e.get("code").and_then(Value::as_i64).unwrap_or(0),
                    message: e.get("message").and_then(Value::as_str).unwrap_or_default().to_owned(),
                });
            }
            return Ok(reply.get("result").cloned().unwrap_or(Value::Null));
        }
    }

    /// Tell the server the call `id` is no longer wanted, then see whether it still answers: a
    /// server that honours the notice (or runs calls beside each other) answers a `ping` and is
    /// kept; one that is stuck in the call does not, and is marked to be stopped.
    fn give_up(&mut self, id: u64, reason: &str) {
        let told = self.notify("notifications/cancelled", json!({"requestId": id, "reason": reason}));
        let ping = self.next_id;
        self.next_id += 1;
        if told.is_err() || self.send(&json!({"jsonrpc": "2.0", "id": ping, "method": "ping", "params": {}})).is_err() {
            self.stuck = true;
            return;
        }
        let deadline = Instant::now() + GIVE_UP_GRACE;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            let Ok(line) = self.lines.recv_timeout(left) else {
                self.stuck = true;
                return;
            };
            let answered = serde_json::from_str::<Value>(&line).is_ok_and(|reply| reply.get("id").and_then(Value::as_u64) == Some(ping));
            if answered {
                return;
            }
        }
    }

    /// Whether a call was given up and the server did not answer afterwards.
    pub fn is_stuck(&self) -> bool {
        self.stuck
    }

    /// `tools/list`.
    pub fn list_tools(&mut self) -> Result<Vec<Value>, McpError> {
        Ok(self.request("tools/list", json!({}))?.get("tools").and_then(Value::as_array).cloned().unwrap_or_default())
    }

    /// `tools/call`.
    pub fn call_tool(&mut self, name: &str, arguments: Value) -> Result<ToolResult, McpError> {
        self.call_tool_with(name, arguments, CallOptions::default())
    }

    /// `tools/call`, watched as `options` say (a longer timeout, giving up, progress).
    pub fn call_tool_with(&mut self, name: &str, arguments: Value, options: CallOptions<'_>) -> Result<ToolResult, McpError> {
        Ok(ToolResult::from_value(&self.request_with("tools/call", json!({"name": name, "arguments": arguments}), options)?))
    }

    /// The server's process id (also its process group's).
    pub fn pid(&self) -> u32 {
        self.child.id()
    }

    /// Close stdin and wait for the server (stopping its group after a moment), as dropping it does.
    pub fn close(self) {
        drop(self);
    }

    /// Stop the server and everything it started at once, without waiting for it to end by itself.
    pub fn kill(mut self) {
        self.stuck = true;
        drop(self);
    }
}

impl Drop for StdioClient {
    fn drop(&mut self) {
        drop(self.stdin.take());
        let pid = self.child.id();
        // A server that is not stuck ends by itself once its input closes.
        let deadline = Instant::now() + if self.stuck { Duration::ZERO } else { CLOSE_GRACE };
        let mut ended = false;
        while !ended && Instant::now() < deadline {
            ended = matches!(self.child.try_wait(), Ok(Some(_)));
            if !ended {
                std::thread::sleep(Duration::from_millis(20));
            }
        }
        // The group in either case: what the server started may outlive it.
        kill_group(pid);
        if !ended {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

fn read_lines(stdout: ChildStdout) -> Receiver<String> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        let mut buf = Vec::new();
        loop {
            buf.clear();
            match reader.read_until(b'\n', &mut buf) {
                Ok(0) | Err(_) => return,
                Ok(_) => {
                    if tx.send(String::from_utf8_lossy(&buf).trim().to_owned()).is_err() {
                        return;
                    }
                }
            }
        }
    });
    rx
}

/// How to start an MCP server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerSpec {
    pub command: PathBuf,
    pub args: Vec<String>,
    pub envs: Vec<(String, String)>,
    /// How long a request may take unless a call says otherwise ([`CallOptions::timeout`]).
    pub timeout: Duration,
    /// The server's working folder; `None`: the caller's.
    pub cwd: Option<PathBuf>,
    /// The server gets `envs` and nothing else: no variable of this process reaches it.
    pub clean_env: bool,
}

/// An MCP server process kept running: started on first use, and started again when it has
/// died. A server that dies while a call is under way is not asked again (the call may have
/// been done): that call fails, the next one starts it anew. Listing tools is retried once.
#[derive(Debug)]
pub struct McpProcess {
    spec: ServerSpec,
    client: Option<StdioClient>,
    /// How many times it was started.
    pub starts: u32,
}

impl McpProcess {
    pub fn new(spec: ServerSpec) -> Self {
        Self { spec, client: None, starts: 0 }
    }

    pub fn spec(&self) -> &ServerSpec {
        &self.spec
    }

    /// The running client, started (again) if there is none or it has exited.
    fn client(&mut self) -> Result<&mut StdioClient, McpError> {
        let alive = self.client.as_mut().is_some_and(|c| matches!(c.child.try_wait(), Ok(None)));
        if !alive {
            if let Some(dead) = self.client.take() {
                log::warn!("MCP server {} crashed; starting it again", self.spec.command.display());
                dead.close();
            }
            let started = StdioClient::start_spec(&self.spec)?;
            self.starts += 1;
            self.client = Some(started);
        }
        self.client.as_mut().ok_or(McpError::Closed)
    }

    /// After a failed request: a server that closed, or is stuck in a call that was given up, is
    /// let go (the stuck one stopped with its group at once); the next request starts a new one.
    /// A server that answered after a call was given up is kept.
    fn lost(&mut self, e: &McpError) {
        let stuck = self.client.as_ref().is_some_and(StdioClient::is_stuck);
        if !(stuck || matches!(e, McpError::Closed | McpError::Io(_))) {
            return;
        }
        if let Some(c) = self.client.take() {
            if stuck { c.kill() } else { c.close() }
        }
    }

    /// `tools/list`, once more on a fresh process if the server was lost meanwhile.
    pub fn list_tools(&mut self) -> Result<Vec<Value>, McpError> {
        match self.client()?.list_tools() {
            Ok(tools) => Ok(tools),
            Err(e @ McpError::Rpc { .. }) => Err(e),
            Err(e) => {
                self.lost(&e);
                self.client()?.list_tools()
            }
        }
    }

    /// `tools/call`. A server lost during the call is not asked again.
    pub fn call_tool(&mut self, name: &str, arguments: Value) -> Result<ToolResult, McpError> {
        self.call_tool_with(name, arguments, CallOptions::default())
    }

    /// `tools/call`, watched as `options` say. A call that is given up (cancelled or out of
    /// time) leaves the server running only if it still answers; otherwise it is stopped with
    /// everything it started.
    pub fn call_tool_with(&mut self, name: &str, arguments: Value, options: CallOptions<'_>) -> Result<ToolResult, McpError> {
        let result = self.client()?.call_tool_with(name, arguments, options);
        if let Err(e) = &result {
            self.lost(e);
        }
        result
    }

    /// The server's process id, while it runs.
    pub fn pid(&self) -> Option<u32> {
        self.client.as_ref().map(StdioClient::pid)
    }

    /// Let the server end (its input closes; after a moment its group is stopped).
    pub fn stop(&mut self) {
        if let Some(c) = self.client.take() {
            c.close();
        }
    }

    /// Stop the server and everything it started at once (a cancelled task).
    pub fn kill(&mut self) {
        if let Some(c) = self.client.take() {
            c.kill();
        }
    }
}

impl Drop for McpProcess {
    fn drop(&mut self) {
        self.stop();
    }
}

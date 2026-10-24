//! An MCP client over a child process's stdio.

use std::ffi::OsStr;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::Duration;

use serde_json::{Value, json};

use crate::server::{PROTOCOL_VERSION, ToolResult};

#[derive(Debug)]
pub enum McpError {
    Start(String),
    Io(std::io::Error),
    /// The server closed its output.
    Closed,
    Timeout(Duration),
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
            Self::Rpc { code, message } => write!(f, "MCP error {code}: {message}"),
        }
    }
}

impl std::error::Error for McpError {}

/// A running MCP server and the session with it.
pub struct StdioClient {
    child: Child,
    /// `None` once closed.
    stdin: Option<ChildStdin>,
    lines: Receiver<String>,
    next_id: u64,
    timeout: Duration,
    /// The `initialize` result.
    pub server: Value,
}

impl std::fmt::Debug for StdioClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StdioClient").field("pid", &self.child.id()).finish_non_exhaustive()
    }
}

impl StdioClient {
    /// Start `command args` with `envs` and `initialize` it.
    pub fn start<I, S>(command: &Path, args: I, envs: &[(String, String)], timeout: Duration) -> Result<Self, McpError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        let mut child = craftcrew_proto::process::command(command)
            .args(args)
            .envs(envs.iter().map(|(k, v)| (k.as_str(), v.as_str())))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(|e| McpError::Start(format!("{}: {e}", command.display())))?;
        let (Some(stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
            let _ = child.kill();
            return Err(McpError::Start("no pipes".into()));
        };
        let lines = read_lines(stdout);
        // From here on, dropping the client (also when `initialize` fails) ends the process.
        let mut client = Self { child, stdin: Some(stdin), lines, next_id: 1, timeout, server: Value::Null };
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
        let id = self.next_id;
        self.next_id += 1;
        self.send(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))?;
        loop {
            let line = match self.lines.recv_timeout(self.timeout) {
                Ok(line) => line,
                Err(RecvTimeoutError::Timeout) => return Err(McpError::Timeout(self.timeout)),
                Err(RecvTimeoutError::Disconnected) => return Err(McpError::Closed),
            };
            let Ok(reply) = serde_json::from_str::<Value>(&line) else { continue };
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

    /// `tools/list`.
    pub fn list_tools(&mut self) -> Result<Vec<Value>, McpError> {
        Ok(self.request("tools/list", json!({}))?.get("tools").and_then(Value::as_array).cloned().unwrap_or_default())
    }

    /// `tools/call`.
    pub fn call_tool(&mut self, name: &str, arguments: Value) -> Result<ToolResult, McpError> {
        Ok(ToolResult::from_value(&self.request("tools/call", json!({"name": name, "arguments": arguments}))?))
    }

    /// Close stdin and wait for the server (killing it after a moment), as dropping it does.
    pub fn close(self) {
        drop(self);
    }
}

impl Drop for StdioClient {
    fn drop(&mut self) {
        drop(self.stdin.take());
        for _ in 0..100 {
            if matches!(self.child.try_wait(), Ok(Some(_))) {
                return;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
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
    pub command: std::path::PathBuf,
    pub args: Vec<String>,
    pub envs: Vec<(String, String)>,
    pub timeout: Duration,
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
            let started = StdioClient::start(&self.spec.command, &self.spec.args, &self.spec.envs, self.spec.timeout)?;
            self.starts += 1;
            self.client = Some(started);
        }
        self.client.as_mut().ok_or(McpError::Closed)
    }

    fn lost(&mut self, e: &McpError) {
        if matches!(e, McpError::Closed | McpError::Io(_) | McpError::Timeout(_))
            && let Some(c) = self.client.take()
        {
            c.close();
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
        let result = self.client()?.call_tool(name, arguments);
        if let Err(e) = &result {
            self.lost(e);
        }
        result
    }

    /// The server's process id, while it runs.
    pub fn pid(&self) -> Option<u32> {
        self.client.as_ref().map(|c| c.child.id())
    }

    pub fn stop(&mut self) {
        if let Some(c) = self.client.take() {
            c.close();
        }
    }
}

impl Drop for McpProcess {
    fn drop(&mut self) {
        self.stop();
    }
}

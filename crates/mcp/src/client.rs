//! An MCP client over a child process's stdio.

use std::ffi::OsStr;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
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
            Self::Start(e) => write!(f, "MCP server nije pokrenut: {e}"),
            Self::Io(e) => write!(f, "MCP server: {e}"),
            Self::Closed => f.write_str("MCP server je zatvorio izlaz"),
            Self::Timeout(d) => write!(f, "MCP server nije odgovorio za {} s", d.as_secs()),
            Self::Rpc { code, message } => write!(f, "MCP greška {code}: {message}"),
        }
    }
}

impl std::error::Error for McpError {}

/// A running MCP server and the session with it.
pub struct StdioClient {
    child: Child,
    stdin: ChildStdin,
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
        let mut child = Command::new(command)
            .args(args)
            .envs(envs.iter().map(|(k, v)| (k.as_str(), v.as_str())))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(|e| McpError::Start(format!("{}: {e}", command.display())))?;
        let (Some(stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
            let _ = child.kill();
            return Err(McpError::Start("bez cevi".into()));
        };
        let lines = read_lines(stdout);
        let mut client = Self { child, stdin, lines, next_id: 1, timeout, server: Value::Null };
        let init = client.request(
            "initialize",
            json!({"protocolVersion": PROTOCOL_VERSION, "capabilities": {}, "clientInfo": {"name": "orkestar", "version": env!("CARGO_PKG_VERSION")}}),
        )?;
        client.server = init;
        client.notify("notifications/initialized", json!({}))?;
        Ok(client)
    }

    fn send(&mut self, message: &Value) -> Result<(), McpError> {
        writeln!(self.stdin, "{message}").and_then(|()| self.stdin.flush()).map_err(McpError::Io)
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

    /// Close stdin and wait for the server (killing it after a moment).
    pub fn close(mut self) {
        drop(self.stdin);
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

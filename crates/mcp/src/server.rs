//! The MCP server: JSON-RPC 2.0 framing and the lifecycle and tools methods.
//!
//! [`Server::serve`] reads on the calling thread and runs every `tools/call` on a thread of its
//! own, so a tool that waits (up to ten minutes for a task) does not stop the rest: `ping` is
//! answered meanwhile, `notifications/cancelled` ends the wait, and a request that carries a
//! progress token gets `notifications/progress` every few seconds.

use std::collections::HashMap;
use std::io::{BufRead, ErrorKind, Write};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::Duration;

use serde_json::{Value, json};

/// The MCP revision answered when the client asks for one we do not know.
pub const PROTOCOL_VERSION: &str = "2025-06-18";
/// The newest revision (as `vectorcraft-mcp`).
pub const MODERN_VERSION: &str = "2026-07-28";
/// The revisions a client may ask for, as `vectorcraft-mcp` accepts them.
pub const SUPPORTED_VERSIONS: &[&str] = &[MODERN_VERSION, "2025-11-25", PROTOCOL_VERSION, "2025-03-26", "2024-11-05"];
/// The longest line read: a longer one is skipped and answered with an error, instead of filling
/// the memory (the same limit as the daemon's own protocol).
pub const MAX_LINE: usize = 32 << 20;
/// How often a waiting call that carries a progress token says that it still works.
pub const PROGRESS_EVERY: Duration = Duration::from_secs(5);

pub const PARSE_ERROR: i64 = -32700;
pub const INVALID_REQUEST: i64 = -32600;
pub const METHOD_NOT_FOUND: i64 = -32601;
pub const INVALID_PARAMS: i64 = -32602;
pub const INTERNAL_ERROR: i64 = -32603;

/// The result of `tools/call`: content blocks and whether it is an error the model should read.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolResult {
    pub content: Vec<Value>,
    pub is_error: bool,
}

impl ToolResult {
    pub fn text(text: impl Into<String>) -> Self {
        Self { content: vec![json!({"type": "text", "text": text.into()})], is_error: false }
    }

    pub fn error(text: impl Into<String>) -> Self {
        Self { content: vec![json!({"type": "text", "text": text.into()})], is_error: true }
    }

    pub fn to_value(&self) -> Value {
        json!({"content": self.content, "isError": self.is_error})
    }

    /// From a `{content, isError}` object (as another server or the daemon sends it).
    pub fn from_value(v: &Value) -> Self {
        let content = v.get("content").and_then(Value::as_array).cloned().unwrap_or_default();
        Self { content, is_error: v.get("isError").and_then(Value::as_bool).unwrap_or(false) }
    }
}

/// Why `tools/call` has no result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CallError {
    /// No tool of that name: the client's mistake (`-32602`, as the specification says).
    UnknownTool(String),
    /// The tool could not be reached at all (`-32603`).
    Failed(String),
}

impl From<String> for CallError {
    fn from(message: String) -> Self {
        Self::Failed(message)
    }
}

impl From<&str> for CallError {
    fn from(message: &str) -> Self {
        Self::Failed(message.to_owned())
    }
}

/// One `tools/call` in flight.
struct Flight {
    /// `progressToken` of the request, when it carries one.
    token: Option<Value>,
    state: Mutex<FlightState>,
    changed: Condvar,
    /// The number of the next progress notification (it must grow).
    progress: AtomicU64,
}

#[derive(Default)]
struct FlightState {
    /// The call should end now: the client cancelled it, or the client is gone.
    cancelled: bool,
    /// The client cancelled it: no response is sent.
    by_client: bool,
    /// What the tool last said it is doing.
    message: Option<String>,
}

impl Flight {
    fn new(token: Option<Value>) -> Self {
        Self { token, state: Mutex::new(FlightState::default()), changed: Condvar::new(), progress: AtomicU64::new(0) }
    }

    fn state(&self) -> std::sync::MutexGuard<'_, FlightState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn cancel(&self, by_client: bool) {
        let mut state = self.state();
        state.cancelled = true;
        state.by_client |= by_client;
        self.changed.notify_all();
    }
}

/// What a tool knows about the request it runs for: whether it was cancelled, and a way to say
/// what it is doing while it waits.
#[derive(Clone, Default)]
pub struct Call {
    flight: Option<Arc<Flight>>,
}

impl Call {
    /// A call nobody can cancel and nobody follows (a tool run directly, as in tests).
    pub fn none() -> Self {
        Self::default()
    }

    /// The client cancelled the request or went away: stop waiting and answer with what there is.
    pub fn is_cancelled(&self) -> bool {
        self.flight.as_ref().is_some_and(|f| f.state().cancelled)
    }

    /// Wait `time`, or less when the request is cancelled meanwhile. `false`: it was cancelled.
    pub fn sleep(&self, time: Duration) -> bool {
        let Some(flight) = &self.flight else {
            std::thread::sleep(time);
            return true;
        };
        let state = flight.state();
        let (state, _) = flight.changed.wait_timeout_while(state, time, |s| !s.cancelled).unwrap_or_else(PoisonError::into_inner);
        !state.cancelled
    }

    /// Say what the work is doing now. It goes out with the next `notifications/progress` (every
    /// [`PROGRESS_EVERY`]) when the request carries a progress token; otherwise nowhere.
    pub fn progress(&self, message: impl Into<String>) {
        if let Some(flight) = self.flight.as_ref().filter(|f| f.token.is_some()) {
            flight.state().message = Some(message.into());
        }
    }
}

/// What the server offers. Tools are called from several threads at once.
pub trait Tools: Sync {
    /// `serverInfo.name`.
    fn name(&self) -> String;
    /// `instructions` for the model.
    fn instructions(&self) -> String;
    /// The tool definitions (`{name, description, inputSchema, …}`); an error is a JSON-RPC error.
    fn list(&self) -> Result<Vec<Value>, String>;
    /// Run one tool. A failure the model should see is `ToolResult { is_error: true }`; `Err`
    /// is a JSON-RPC error: no such tool, or the tool could not be reached at all. A tool that
    /// waits does it with [`Call::sleep`], so a cancelled request ends at once.
    fn call(&self, name: &str, arguments: &Value, call: &Call) -> Result<ToolResult, CallError>;
}

pub struct Server<T: Tools> {
    tools: T,
    initialized: AtomicBool,
    progress_every: Duration,
}

fn response(id: Value, result: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "result": result})
}

fn error(id: Value, code: i64, message: impl Into<String>) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message.into()}})
}

/// The protocol stream out: one message per line, from whichever thread has one.
struct Output<W: Write> {
    stream: Mutex<W>,
}

impl<W: Write> Output<W> {
    /// A message that cannot be written (the client is gone) is dropped: reading ends next.
    fn send(&self, message: &Value) {
        let mut line = message.to_string();
        line.push('\n');
        let mut stream = self.stream.lock().unwrap_or_else(PoisonError::into_inner);
        if let Err(e) = stream.write_all(line.as_bytes()).and_then(|()| stream.flush()) {
            log::debug!("mcp: a message was not written: {e}");
        }
    }
}

/// The calls in flight, by the request's id as JSON text (`1` and `"1"` are different ids).
type Flights = Mutex<HashMap<String, Arc<Flight>>>;

/// A line of input.
enum Line {
    Eof,
    Whole,
    /// Longer than [`MAX_LINE`]: skipped to its end.
    TooLong,
}

/// The next line into `buf` (with its newline), never holding more than `max` bytes of it.
fn read_line(input: &mut impl BufRead, buf: &mut Vec<u8>, max: usize) -> std::io::Result<Line> {
    buf.clear();
    let mut too_long = false;
    let mut any = false;
    loop {
        let available = match input.fill_buf() {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        if available.is_empty() {
            return Ok(match (any, too_long) {
                (false, _) => Line::Eof,
                (true, true) => Line::TooLong,
                (true, false) => Line::Whole,
            });
        }
        any = true;
        let (take, ended) = match available.iter().position(|b| *b == b'\n') {
            Some(at) => (at + 1, true),
            None => (available.len(), false),
        };
        if !too_long {
            if buf.len() + take > max {
                too_long = true;
                buf.clear();
            } else {
                buf.extend_from_slice(available.get(..take).unwrap_or_default());
            }
        }
        input.consume(take);
        if ended {
            return Ok(if too_long { Line::TooLong } else { Line::Whole });
        }
    }
}

impl<T: Tools> Server<T> {
    pub fn new(tools: T) -> Self {
        Self { tools, initialized: AtomicBool::new(false), progress_every: PROGRESS_EVERY }
    }

    /// Progress notifications this often instead of every [`PROGRESS_EVERY`] (tests).
    #[must_use]
    pub fn with_progress_every(mut self, every: Duration) -> Self {
        self.progress_every = every;
        self
    }

    /// Whether the client sent `notifications/initialized`.
    pub fn initialized(&self) -> bool {
        self.initialized.load(Ordering::Relaxed)
    }

    pub fn tools(&self) -> &T {
        &self.tools
    }

    /// Serve newline-delimited JSON-RPC until `input` closes. stdout is the protocol stream:
    /// logs go elsewhere. Each `tools/call` runs on its own thread; when the input closes, the
    /// calls still waiting are told to end and their answers are written before this returns.
    pub fn serve(&self, input: impl BufRead, output: impl Write + Send) -> std::io::Result<()> {
        let output = Output { stream: Mutex::new(output) };
        let flights: Flights = Mutex::new(HashMap::new());
        let closing = (Mutex::new(false), Condvar::new());
        std::thread::scope(|scope| {
            let ticker = std::thread::Builder::new().name("mcp-progress".into()).spawn_scoped(scope, || self.tick(&output, &flights, &closing));
            if let Err(e) = ticker {
                log::warn!("mcp: no progress notifications: the thread was not started: {e}");
            }
            let read = self.read(scope, input, &output, &flights);
            // The client is gone (or reading failed): calls that wait end now.
            for flight in flights.lock().unwrap_or_else(PoisonError::into_inner).values() {
                flight.cancel(false);
            }
            *closing.0.lock().unwrap_or_else(PoisonError::into_inner) = true;
            closing.1.notify_all();
            read
        })
    }

    fn read<'scope, 'env, W: Write + Send>(
        &'env self,
        scope: &'scope std::thread::Scope<'scope, 'env>,
        mut input: impl BufRead,
        output: &'env Output<W>,
        flights: &'env Flights,
    ) -> std::io::Result<()> {
        let mut buf = Vec::new();
        loop {
            match read_line(&mut input, &mut buf, MAX_LINE)? {
                Line::Eof => return Ok(()),
                Line::TooLong => {
                    // Its id was not read: the answer cannot name the request.
                    output.send(&error(Value::Null, INVALID_REQUEST, format!("the message is longer than {} MiB and was not read", MAX_LINE >> 20)));
                    continue;
                }
                Line::Whole => {}
            }
            // Bytes that are not UTF-8 give a parse error, not a crash.
            let text = String::from_utf8_lossy(&buf);
            let line = text.trim();
            if line.is_empty() {
                continue;
            }
            let message = match serde_json::from_str::<Value>(line) {
                Ok(message) => message,
                Err(e) => {
                    output.send(&error(Value::Null, PARSE_ERROR, format!("parse error: {e}")));
                    continue;
                }
            };
            match Job::of(&message) {
                Some(Job::Cancel(id)) => {
                    if let Some(flight) = flights.lock().unwrap_or_else(PoisonError::into_inner).get(&id) {
                        flight.cancel(true);
                    }
                }
                Some(Job::Call { id, name, arguments, token }) => {
                    let key = id.to_string();
                    let flight = Arc::new(Flight::new(token));
                    flights.lock().unwrap_or_else(PoisonError::into_inner).insert(key.clone(), Arc::clone(&flight));
                    let worker_id = id.clone();
                    let worker_flight = Arc::clone(&flight);
                    let worker_key = key.clone();
                    let spawned = std::thread::Builder::new().name("mcp-call".into()).spawn_scoped(scope, move || {
                        let call = Call { flight: Some(Arc::clone(&worker_flight)) };
                        let result = self.call_tool(&name, &arguments, &call);
                        // Out of the list first: no progress notification follows the answer.
                        let mut in_flight = flights.lock().unwrap_or_else(PoisonError::into_inner);
                        if in_flight.get(&worker_key).is_some_and(|f| Arc::ptr_eq(f, &worker_flight)) {
                            in_flight.remove(&worker_key);
                        }
                        drop(in_flight);
                        // A request the client cancelled gets no response.
                        if !worker_flight.state().by_client {
                            output.send(&match result {
                                Ok(result) => response(worker_id, result),
                                Err((code, message)) => error(worker_id, code, message),
                            });
                        }
                    });
                    if let Err(e) = spawned {
                        flights.lock().unwrap_or_else(PoisonError::into_inner).remove(&key);
                        output.send(&error(id, INTERNAL_ERROR, format!("the tool was not started: {e}")));
                    }
                }
                None => {
                    if let Some(reply) = self.handle_message(message) {
                        output.send(&reply);
                    }
                }
            }
        }
    }

    /// Every [`Self::progress_every`]: a progress notification for each call in flight that
    /// carries a token.
    fn tick<W: Write>(&self, output: &Output<W>, flights: &Flights, closing: &(Mutex<bool>, Condvar)) {
        loop {
            let closed = closing.0.lock().unwrap_or_else(PoisonError::into_inner);
            let (closed, _) = closing.1.wait_timeout_while(closed, self.progress_every, |closed| !*closed).unwrap_or_else(PoisonError::into_inner);
            if *closed {
                return;
            }
            drop(closed);
            // Sent while the list is held: a call's answer never comes before its last notification.
            let in_flight = flights.lock().unwrap_or_else(PoisonError::into_inner);
            for flight in in_flight.values() {
                let Some(token) = &flight.token else { continue };
                let state = flight.state();
                if state.cancelled {
                    continue;
                }
                let mut params = json!({"progressToken": token, "progress": flight.progress.fetch_add(1, Ordering::Relaxed) + 1});
                if let Some(message) = &state.message {
                    params["message"] = json!(message);
                }
                drop(state);
                output.send(&json!({"jsonrpc": "2.0", "method": "notifications/progress", "params": params}));
            }
        }
    }

    /// One line in, the reply line out (`None` for notifications, responses and blank lines).
    /// Everything runs here, one after the other: [`Self::serve`] is the way that does not wait
    /// for a tool.
    pub fn handle_line(&self, line: &str) -> Option<String> {
        let line = line.trim();
        if line.is_empty() {
            return None;
        }
        let reply = match serde_json::from_str::<Value>(line) {
            Ok(message) => self.handle_message(message),
            Err(e) => Some(error(Value::Null, PARSE_ERROR, format!("parse error: {e}"))),
        };
        reply.map(|r| r.to_string())
    }

    /// A message or a batch of them.
    fn handle_message(&self, message: Value) -> Option<Value> {
        match message {
            // Batches were removed in 2025-06-18; older clients still get answers.
            Value::Array(batch) if batch.is_empty() => Some(error(Value::Null, INVALID_REQUEST, "empty batch")),
            Value::Array(batch) => {
                let replies: Vec<Value> = batch.into_iter().filter_map(|m| self.handle(m)).collect();
                (!replies.is_empty()).then_some(Value::Array(replies))
            }
            message => self.handle(message),
        }
    }

    /// One message; `None` for notifications and responses.
    pub fn handle(&self, msg: Value) -> Option<Value> {
        let Value::Object(o) = &msg else { return Some(error(Value::Null, INVALID_REQUEST, "message must be an object")) };
        let id = o.get("id").cloned();
        let Some(method) = o.get("method").and_then(Value::as_str) else {
            if o.contains_key("result") || o.contains_key("error") {
                return None; // a response to a request we never send
            }
            return Some(error(id.unwrap_or(Value::Null), INVALID_REQUEST, "missing `method`"));
        };
        let params = o.get("params").cloned().unwrap_or(Value::Null);
        let Some(id) = id else {
            self.notification(method);
            return None;
        };
        if !(id.is_string() || id.is_number()) {
            return Some(error(Value::Null, INVALID_REQUEST, "`id` must be a string or number"));
        }
        Some(match self.request(method, &params) {
            Ok(result) => response(id, result),
            Err((code, message)) => error(id, code, message),
        })
    }

    fn notification(&self, method: &str) {
        match method {
            "notifications/initialized" => self.initialized.store(true, Ordering::Relaxed),
            // A cancellation is acted on in `serve`, where calls are in flight; here every call
            // has ended by the time the next message is read.
            "notifications/cancelled" | "notifications/progress" | "notifications/roots/list_changed" => {}
            other => log::debug!("mcp: notification {other} is ignored"),
        }
    }

    fn request(&self, method: &str, params: &Value) -> Result<Value, (i64, String)> {
        match method {
            "initialize" => {
                let asked = params.get("protocolVersion").and_then(Value::as_str).unwrap_or(PROTOCOL_VERSION);
                let version = if SUPPORTED_VERSIONS.contains(&asked) { asked } else { PROTOCOL_VERSION };
                Ok(json!({
                    "protocolVersion": version,
                    "capabilities": {"tools": {"listChanged": false}},
                    "serverInfo": {"name": self.tools.name(), "version": env!("CARGO_PKG_VERSION")},
                    "instructions": self.tools.instructions(),
                }))
            }
            "ping" => Ok(json!({})),
            "tools/list" => self.tools.list().map(|tools| json!({"tools": tools})).map_err(|e| (INTERNAL_ERROR, e)),
            "tools/call" => {
                let (name, arguments) = call_params(params)?;
                self.call_tool(name, &arguments, &Call::none())
            }
            other => Err((METHOD_NOT_FOUND, format!("method not found: {other}"))),
        }
    }

    fn call_tool(&self, name: &str, arguments: &Value, call: &Call) -> Result<Value, (i64, String)> {
        self.tools.call(name, arguments, call).map(|r| r.to_value()).map_err(|e| match e {
            CallError::UnknownTool(message) => (INVALID_PARAMS, message),
            CallError::Failed(message) => (INTERNAL_ERROR, message),
        })
    }
}

/// The tool and its arguments in the params of `tools/call`.
fn call_params(params: &Value) -> Result<(&str, Value), (i64, String)> {
    let name = params.get("name").and_then(Value::as_str).ok_or((INVALID_PARAMS, "missing tool `name`".to_owned()))?;
    let arguments = match params.get("arguments") {
        None | Some(Value::Null) => json!({}),
        Some(a @ Value::Object(_)) => a.clone(),
        Some(_) => return Err((INVALID_PARAMS, "`arguments` must be an object".to_owned())),
    };
    Ok((name, arguments))
}

/// What `serve` does itself instead of answering in line.
enum Job {
    /// A well-formed `tools/call`: on a thread of its own.
    Call { id: Value, name: String, arguments: Value, token: Option<Value> },
    /// `notifications/cancelled` for the request with this id (as JSON text).
    Cancel(String),
}

impl Job {
    /// `None`: everything else, answered in line (also a `tools/call` that is not well formed,
    /// which gets its error there).
    fn of(message: &Value) -> Option<Self> {
        let o = message.as_object()?;
        let params = o.get("params").unwrap_or(&Value::Null);
        match (o.get("method").and_then(Value::as_str)?, o.get("id")) {
            ("notifications/cancelled", None) => params.get("requestId").map(|id| Self::Cancel(id.to_string())),
            ("tools/call", Some(id)) if id.is_string() || id.is_number() => {
                let (name, arguments) = call_params(params).ok()?;
                // A token is a string or a number; anything else is not one.
                let token = params.get("_meta").and_then(|m| m.get("progressToken")).filter(|t| t.is_string() || t.is_number()).cloned();
                Some(Self::Call { id: id.clone(), name: name.to_owned(), arguments, token })
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    struct Echo;

    impl Tools for Echo {
        fn name(&self) -> String {
            "echo".into()
        }
        fn instructions(&self) -> String {
            "Echo tools.".into()
        }
        fn list(&self) -> Result<Vec<Value>, String> {
            Ok(vec![json!({"name": "echo", "description": "Echo", "inputSchema": {"type": "object"}})])
        }
        fn call(&self, name: &str, arguments: &Value, call: &Call) -> Result<ToolResult, CallError> {
            match name {
                "echo" => Ok(ToolResult::text(arguments.to_string())),
                "down" => Err("the daemon is not running".into()),
                // Waits until it is cancelled (at most ten seconds), saying what it does.
                "wait" => {
                    call.progress("waiting");
                    let started = std::time::Instant::now();
                    while started.elapsed() < Duration::from_secs(10) {
                        if !call.sleep(Duration::from_millis(20)) {
                            return Ok(ToolResult::text("cancelled"));
                        }
                    }
                    Ok(ToolResult::text("waited"))
                }
                "refused" => Ok(ToolResult::error("not allowed")),
                other => Err(CallError::UnknownTool(format!("unknown tool `{other}`"))),
            }
        }
    }

    fn reply(server: &Server<Echo>, line: &str) -> Value {
        serde_json::from_str(&server.handle_line(line).unwrap()).unwrap()
    }

    #[test]
    fn lifecycle_and_tools() {
        let s = Server::new(Echo);
        let init = reply(&s, r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26"}}"#);
        assert_eq!(init["result"]["protocolVersion"], "2025-03-26");
        assert_eq!(init["result"]["serverInfo"]["name"], "echo");
        assert_eq!(init["result"]["instructions"], "Echo tools.");
        let unknown = reply(&s, r#"{"jsonrpc":"2.0","id":2,"method":"initialize","params":{"protocolVersion":"1999-01-01"}}"#);
        assert_eq!(unknown["result"]["protocolVersion"], PROTOCOL_VERSION);
        // Every revision in use is answered with itself, the one of November 2025 too.
        for version in ["2024-11-05", "2025-03-26", "2025-06-18", "2025-11-25", MODERN_VERSION] {
            let init = reply(&s, &json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": version}}).to_string());
            assert_eq!(init["result"]["protocolVersion"], version);
        }
        assert_eq!(s.handle_line(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#), None);
        assert!(s.initialized());
        assert_eq!(reply(&s, r#"{"jsonrpc":"2.0","id":"p","method":"ping"}"#)["result"], json!({}));
        assert_eq!(reply(&s, r#"{"jsonrpc":"2.0","id":3,"method":"tools/list"}"#)["result"]["tools"][0]["name"], "echo");
        let call = reply(&s, r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"echo","arguments":{"a":1}}}"#);
        assert_eq!(call["result"], json!({"content": [{"type": "text", "text": "{\"a\":1}"}], "isError": false}));
        // A failure of the tool is a result the model reads; a tool that does not exist is the
        // client's mistake, an error with the code for invalid params.
        let refused = reply(&s, r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"refused"}}"#);
        assert_eq!(refused["result"]["isError"], true);
        let unknown = reply(&s, r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"nope"}}"#);
        assert_eq!((unknown["error"]["code"].as_i64(), unknown["error"]["message"].as_str()), (Some(INVALID_PARAMS), Some("unknown tool `nope`")));
        assert_eq!(reply(&s, r#"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"down"}}"#)["error"]["code"], INTERNAL_ERROR);
        assert_eq!(reply(&s, r#"{"jsonrpc":"2.0","id":7,"method":"tools/call","params":{}}"#)["error"]["code"], INVALID_PARAMS);
        assert_eq!(
            reply(&s, r#"{"jsonrpc":"2.0","id":8,"method":"tools/call","params":{"name":"echo","arguments":[1]}}"#)["error"]["code"],
            INVALID_PARAMS
        );
        assert_eq!(reply(&s, r#"{"jsonrpc":"2.0","id":9,"method":"resources/list"}"#)["error"]["code"], METHOD_NOT_FOUND);
    }

    #[test]
    fn broken_messages() {
        let s = Server::new(Echo);
        assert_eq!(reply(&s, "{not json")["error"]["code"], PARSE_ERROR);
        assert_eq!(reply(&s, "42")["error"]["code"], INVALID_REQUEST);
        assert_eq!(reply(&s, "[]")["error"]["code"], INVALID_REQUEST);
        assert_eq!(reply(&s, r#"{"jsonrpc":"2.0","id":{"x":1},"method":"ping"}"#)["error"]["code"], INVALID_REQUEST);
        assert_eq!(reply(&s, r#"{"jsonrpc":"2.0","id":1}"#)["error"]["code"], INVALID_REQUEST);
        assert_eq!(s.handle_line(r#"{"jsonrpc":"2.0","id":1,"result":{}}"#), None);
        assert_eq!(s.handle_line("   "), None);
        let batch = reply(&s, r#"[{"jsonrpc":"2.0","id":1,"method":"ping"},{"jsonrpc":"2.0","method":"notifications/initialized"}]"#);
        assert_eq!(batch.as_array().unwrap().len(), 1);
    }

    #[test]
    fn serve_reads_lines_and_survives_bytes_that_are_not_utf8() {
        let s = Server::new(Echo);
        let mut input: Vec<u8> = br#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#.to_vec();
        input.extend_from_slice(b"\n\xff\xfe\n");
        input.extend_from_slice(br#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#);
        let mut out = Vec::new();
        s.serve(std::io::Cursor::new(input), &mut out).unwrap();
        let lines: Vec<Value> = String::from_utf8(out).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[1]["error"]["code"], PARSE_ERROR);
    }

    /// The server on two pipes, as a client sees it: lines in, lines out.
    struct Session {
        to_server: Option<std::io::PipeWriter>,
        from_server: std::io::BufReader<std::io::PipeReader>,
    }

    impl Session {
        fn send(&mut self, message: Value) {
            let stream = self.to_server.as_mut().unwrap();
            stream.write_all(format!("{message}\n").as_bytes()).unwrap();
            stream.flush().unwrap();
        }

        fn next(&mut self) -> Option<Value> {
            let mut line = String::new();
            (self.from_server.read_line(&mut line).unwrap() > 0).then(|| serde_json::from_str(&line).unwrap())
        }

        /// The messages up to and including the response to `id`.
        fn until(&mut self, id: i64) -> Vec<Value> {
            let mut seen = Vec::new();
            loop {
                let message = self.next().expect("the server closed before it answered");
                let found = message["id"] == json!(id);
                seen.push(message);
                if found {
                    return seen;
                }
            }
        }
    }

    /// Runs `client` against a server whose progress notifications come every 30 ms.
    fn with_server(client: impl FnOnce(&mut Session)) {
        let server = Server::new(Echo).with_progress_every(Duration::from_millis(30));
        let (server_in, to_server) = std::io::pipe().unwrap();
        let (from_server, server_out) = std::io::pipe().unwrap();
        std::thread::scope(|scope| {
            let serving = scope.spawn(|| server.serve(std::io::BufReader::new(server_in), server_out));
            let mut session = Session { to_server: Some(to_server), from_server: std::io::BufReader::new(from_server) };
            client(&mut session);
            drop(session.to_server.take());
            serving.join().unwrap().unwrap();
        });
    }

    fn call(id: i64, tool: &str, token: Option<&str>) -> Value {
        let mut params = json!({"name": tool, "arguments": {}});
        if let Some(token) = token {
            params["_meta"] = json!({"progressToken": token});
        }
        json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": params})
    }

    #[test]
    fn ping_is_answered_while_a_tool_waits() {
        let started = std::time::Instant::now();
        with_server(|s| {
            s.send(call(1, "wait", None));
            s.send(json!({"jsonrpc": "2.0", "id": 2, "method": "ping"}));
            // The ping's answer comes while the call is still waiting (it would wait ten seconds).
            let seen = s.until(2);
            assert_eq!(seen, [json!({"jsonrpc": "2.0", "id": 2, "result": {}})]);
            // Other tools run meanwhile too.
            s.send(call(3, "echo", None));
            let seen = s.until(3);
            assert_eq!(seen.len(), 1, "{seen:?}");
            assert_eq!(seen[0]["result"]["content"][0]["text"], "{}");
            // The input closes (the client is gone): the waiting call ends at once, with its answer.
            drop(s.to_server.take());
            let last = s.next().unwrap();
            assert_eq!((last["id"].as_i64(), last["result"]["content"][0]["text"].as_str()), (Some(1), Some("cancelled")));
            assert_eq!(s.next(), None);
        });
        assert!(started.elapsed() < Duration::from_secs(5), "nothing waited for the tool: {:?}", started.elapsed());
    }

    #[test]
    fn a_cancelled_call_ends_at_once_without_a_response() {
        let started = std::time::Instant::now();
        with_server(|s| {
            s.send(call(1, "wait", None));
            s.send(json!({"jsonrpc": "2.0", "id": 2, "method": "ping"}));
            s.until(2);
            s.send(json!({"jsonrpc": "2.0", "method": "notifications/cancelled", "params": {"requestId": 1, "reason": "the user stopped it"}}));
            // A cancellation of a request that is not in flight (or never was) is nothing.
            s.send(json!({"jsonrpc": "2.0", "method": "notifications/cancelled", "params": {"requestId": 99}}));
            s.send(json!({"jsonrpc": "2.0", "method": "notifications/cancelled", "params": {"requestId": "1"}}));
            // The same id can be used again, and that call is a new one.
            s.send(call(1, "echo", None));
            let seen = s.until(1);
            assert_eq!(seen.len(), 1, "the cancelled call sent nothing: {seen:?}");
            assert_eq!(seen[0]["result"]["content"][0]["text"], "{}");
        });
        // The server ended although the tool would have waited ten seconds: it was told to stop.
        assert!(started.elapsed() < Duration::from_secs(5), "{:?}", started.elapsed());
    }

    #[test]
    fn progress_carries_the_token_of_the_request() {
        with_server(|s| {
            s.send(call(1, "wait", Some("tok-1")));
            s.send(call(2, "wait", None));
            // Three notifications: each names the token, counts up and says what the tool does.
            let mut numbers = Vec::new();
            while numbers.len() < 3 {
                let message = s.next().unwrap();
                assert_eq!(message["method"], "notifications/progress", "{message}");
                assert!(message.get("id").is_none(), "a notification has no id: {message}");
                assert_eq!(message["params"]["progressToken"], "tok-1", "only the request with a token is told: {message}");
                assert_eq!(message["params"]["message"], "waiting");
                numbers.push(message["params"]["progress"].as_u64().unwrap());
            }
            assert_eq!(numbers, [1, 2, 3]);
            // After the call is cancelled nothing more comes for it.
            s.send(json!({"jsonrpc": "2.0", "method": "notifications/cancelled", "params": {"requestId": 1}}));
            s.send(json!({"jsonrpc": "2.0", "method": "notifications/cancelled", "params": {"requestId": 2}}));
            std::thread::sleep(Duration::from_millis(150));
            s.send(json!({"jsonrpc": "2.0", "id": 3, "method": "ping"}));
            let seen = s.until(3);
            // One notification may have been on its way when the cancellation arrived.
            assert!(seen.len() <= 2, "{seen:?}");
        });
    }

    #[test]
    fn a_line_longer_than_the_limit_is_skipped() {
        // In pieces, as a reader gives it: never more than `max` bytes are kept.
        let mut input = std::io::BufReader::with_capacity(4, std::io::Cursor::new(b"short\n0123456789abcdef-too-long\nnext\nlast".to_vec()));
        let mut buf = Vec::new();
        assert!(matches!(read_line(&mut input, &mut buf, 16).unwrap(), Line::Whole));
        assert_eq!(buf, b"short\n");
        assert!(matches!(read_line(&mut input, &mut buf, 16).unwrap(), Line::TooLong));
        assert!(buf.is_empty());
        assert!(matches!(read_line(&mut input, &mut buf, 16).unwrap(), Line::Whole));
        assert_eq!(buf, b"next\n");
        assert!(matches!(read_line(&mut input, &mut buf, 16).unwrap(), Line::Whole));
        assert_eq!(buf, b"last", "the last line needs no newline");
        assert!(matches!(read_line(&mut input, &mut buf, 16).unwrap(), Line::Eof));

        // The server: a message over 32 MiB gets an error, and the next one is answered.
        let mut input = vec![b'x'; MAX_LINE + 1];
        input.push(b'\n');
        input.extend_from_slice(br#"{"jsonrpc":"2.0","id":7,"method":"ping"}"#);
        let mut out = Vec::new();
        Server::new(Echo).serve(std::io::Cursor::new(input), &mut out).unwrap();
        let lines: Vec<Value> = String::from_utf8(out).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        assert_eq!(lines.len(), 2, "{lines:?}");
        assert_eq!(lines[0]["error"]["code"], INVALID_REQUEST);
        assert!(lines[0]["error"]["message"].as_str().unwrap().contains("longer than 32 MiB"), "{}", lines[0]);
        assert_eq!(lines[1], json!({"jsonrpc": "2.0", "id": 7, "result": {}}));
    }

    fn json_value() -> impl Strategy<Value = Value> {
        let leaf = prop_oneof![
            Just(Value::Null),
            any::<bool>().prop_map(Value::Bool),
            any::<i64>().prop_map(|n| json!(n)),
            any::<f64>().prop_filter("finite", |f| f.is_finite()).prop_map(|f| json!(f)),
            ".{0,20}".prop_map(Value::String),
            prop::sample::select(vec!["initialize", "tools/list", "tools/call", "ping", "notifications/initialized", "echo", "down", "2.0"])
                .prop_map(|s| Value::String(s.to_owned())),
        ];
        leaf.prop_recursive(4, 32, 6, |inner| {
            prop_oneof![
                prop::collection::vec(inner.clone(), 0..4).prop_map(Value::Array),
                prop::collection::btree_map(
                    prop::sample::select(vec!["jsonrpc", "id", "method", "params", "name", "arguments", "result", "error", "protocolVersion", "x"]),
                    inner,
                    0..6
                )
                .prop_map(|m| Value::Object(m.into_iter().map(|(k, v)| (k.to_owned(), v)).collect())),
            ]
        })
    }

    proptest! {
        #[test]
        fn any_text_gets_valid_json_or_nothing(line in ".{0,200}") {
            let s = Server::new(Echo);
            if let Some(reply) = s.handle_line(&line) {
                prop_assert!(serde_json::from_str::<Value>(&reply).is_ok());
            }
        }

        #[test]
        fn any_json_message_gets_an_answer_without_panicking(msg in json_value()) {
            let s = Server::new(Echo);
            if let Some(reply) = s.handle_line(&msg.to_string()) {
                let v: Value = serde_json::from_str(&reply).unwrap();
                prop_assert!(v.is_object() || v.is_array());
            }
        }
    }
}

//! The MCP server: JSON-RPC 2.0 framing and the lifecycle and tools methods.

use std::io::{BufRead, Write};

use serde_json::{Value, json};

/// The MCP revision answered when the client asks for one we do not know.
pub const PROTOCOL_VERSION: &str = "2025-06-18";
/// The newest revision (as `vectorcraft-mcp`).
pub const MODERN_VERSION: &str = "2026-07-28";
/// The revisions a client may ask for, as `vectorcraft-mcp` accepts them.
pub const SUPPORTED_VERSIONS: &[&str] = &[MODERN_VERSION, PROTOCOL_VERSION, "2025-03-26", "2024-11-05"];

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

/// What the server offers.
pub trait Tools {
    /// `serverInfo.name`.
    fn name(&self) -> String;
    /// `instructions` for the model.
    fn instructions(&self) -> String;
    /// The tool definitions (`{name, description, inputSchema, …}`); an error is a JSON-RPC error.
    fn list(&mut self) -> Result<Vec<Value>, String>;
    /// Run one tool. A failure the model should see is `ToolResult { is_error: true }`; `Err`
    /// is a JSON-RPC error (the tool could not be reached at all).
    fn call(&mut self, name: &str, arguments: &Value) -> Result<ToolResult, String>;
}

pub struct Server<T: Tools> {
    tools: T,
    initialized: bool,
}

fn response(id: Value, result: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "result": result})
}

fn error(id: Value, code: i64, message: impl Into<String>) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message.into()}})
}

impl<T: Tools> Server<T> {
    pub fn new(tools: T) -> Self {
        Self { tools, initialized: false }
    }

    /// Whether the client sent `notifications/initialized`.
    pub fn initialized(&self) -> bool {
        self.initialized
    }

    pub fn tools(&mut self) -> &mut T {
        &mut self.tools
    }

    /// Serve newline-delimited JSON-RPC until `input` closes. stdout is the protocol stream:
    /// logs go elsewhere.
    pub fn serve(&mut self, input: impl BufRead, mut output: impl Write) -> std::io::Result<()> {
        let mut input = input;
        let mut buf = Vec::new();
        loop {
            buf.clear();
            if input.read_until(b'\n', &mut buf)? == 0 {
                return Ok(());
            }
            // Bytes that are not UTF-8 give a parse error, not a crash.
            let line = String::from_utf8_lossy(&buf);
            if let Some(reply) = self.handle_line(&line) {
                output.write_all(reply.as_bytes())?;
                output.write_all(b"\n")?;
                output.flush()?;
            }
        }
    }

    /// One line in, the reply line out (`None` for notifications, responses and blank lines).
    pub fn handle_line(&mut self, line: &str) -> Option<String> {
        let line = line.trim();
        if line.is_empty() {
            return None;
        }
        let reply = match serde_json::from_str::<Value>(line) {
            Ok(Value::Array(batch)) => {
                // Batches were removed in 2025-06-18; older clients still get answers.
                if batch.is_empty() {
                    Some(error(Value::Null, INVALID_REQUEST, "empty batch"))
                } else {
                    let replies: Vec<Value> = batch.into_iter().filter_map(|m| self.handle(m)).collect();
                    (!replies.is_empty()).then_some(Value::Array(replies))
                }
            }
            Ok(msg) => self.handle(msg),
            Err(e) => Some(error(Value::Null, PARSE_ERROR, format!("parse error: {e}"))),
        };
        reply.map(|r| r.to_string())
    }

    /// One message; `None` for notifications and responses.
    pub fn handle(&mut self, msg: Value) -> Option<Value> {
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

    fn notification(&mut self, method: &str) {
        match method {
            "notifications/initialized" => self.initialized = true,
            "notifications/cancelled" | "notifications/progress" | "notifications/roots/list_changed" => {}
            other => log::debug!("mcp: notification {other} is ignored"),
        }
    }

    fn request(&mut self, method: &str, params: &Value) -> Result<Value, (i64, String)> {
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
                let name = params.get("name").and_then(Value::as_str).ok_or((INVALID_PARAMS, "missing tool `name`".to_owned()))?;
                let arguments = match params.get("arguments") {
                    None | Some(Value::Null) => json!({}),
                    Some(a @ Value::Object(_)) => a.clone(),
                    Some(_) => return Err((INVALID_PARAMS, "`arguments` must be an object".to_owned())),
                };
                self.tools.call(name, &arguments).map(|r| r.to_value()).map_err(|e| (INTERNAL_ERROR, e))
            }
            other => Err((METHOD_NOT_FOUND, format!("method not found: {other}"))),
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
        fn list(&mut self) -> Result<Vec<Value>, String> {
            Ok(vec![json!({"name": "echo", "description": "Echo", "inputSchema": {"type": "object"}})])
        }
        fn call(&mut self, name: &str, arguments: &Value) -> Result<ToolResult, String> {
            match name {
                "echo" => Ok(ToolResult::text(arguments.to_string())),
                "down" => Err("the daemon is not running".into()),
                other => Ok(ToolResult::error(format!("unknown tool `{other}`"))),
            }
        }
    }

    fn reply(server: &mut Server<Echo>, line: &str) -> Value {
        serde_json::from_str(&server.handle_line(line).unwrap()).unwrap()
    }

    #[test]
    fn lifecycle_and_tools() {
        let mut s = Server::new(Echo);
        let init = reply(&mut s, r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26"}}"#);
        assert_eq!(init["result"]["protocolVersion"], "2025-03-26");
        assert_eq!(init["result"]["serverInfo"]["name"], "echo");
        assert_eq!(init["result"]["instructions"], "Echo tools.");
        let unknown = reply(&mut s, r#"{"jsonrpc":"2.0","id":2,"method":"initialize","params":{"protocolVersion":"1999-01-01"}}"#);
        assert_eq!(unknown["result"]["protocolVersion"], PROTOCOL_VERSION);
        assert_eq!(s.handle_line(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#), None);
        assert!(s.initialized());
        assert_eq!(reply(&mut s, r#"{"jsonrpc":"2.0","id":"p","method":"ping"}"#)["result"], json!({}));
        assert_eq!(reply(&mut s, r#"{"jsonrpc":"2.0","id":3,"method":"tools/list"}"#)["result"]["tools"][0]["name"], "echo");
        let call = reply(&mut s, r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"echo","arguments":{"a":1}}}"#);
        assert_eq!(call["result"], json!({"content": [{"type": "text", "text": "{\"a\":1}"}], "isError": false}));
        let bad = reply(&mut s, r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"nope"}}"#);
        assert_eq!(bad["result"]["isError"], true);
        assert_eq!(reply(&mut s, r#"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"down"}}"#)["error"]["code"], INTERNAL_ERROR);
        assert_eq!(reply(&mut s, r#"{"jsonrpc":"2.0","id":7,"method":"tools/call","params":{}}"#)["error"]["code"], INVALID_PARAMS);
        assert_eq!(
            reply(&mut s, r#"{"jsonrpc":"2.0","id":8,"method":"tools/call","params":{"name":"echo","arguments":[1]}}"#)["error"]["code"],
            INVALID_PARAMS
        );
        assert_eq!(reply(&mut s, r#"{"jsonrpc":"2.0","id":9,"method":"resources/list"}"#)["error"]["code"], METHOD_NOT_FOUND);
    }

    #[test]
    fn broken_messages() {
        let mut s = Server::new(Echo);
        assert_eq!(reply(&mut s, "{not json")["error"]["code"], PARSE_ERROR);
        assert_eq!(reply(&mut s, "42")["error"]["code"], INVALID_REQUEST);
        assert_eq!(reply(&mut s, "[]")["error"]["code"], INVALID_REQUEST);
        assert_eq!(reply(&mut s, r#"{"jsonrpc":"2.0","id":{"x":1},"method":"ping"}"#)["error"]["code"], INVALID_REQUEST);
        assert_eq!(reply(&mut s, r#"{"jsonrpc":"2.0","id":1}"#)["error"]["code"], INVALID_REQUEST);
        assert_eq!(s.handle_line(r#"{"jsonrpc":"2.0","id":1,"result":{}}"#), None);
        assert_eq!(s.handle_line("   "), None);
        let batch = reply(&mut s, r#"[{"jsonrpc":"2.0","id":1,"method":"ping"},{"jsonrpc":"2.0","method":"notifications/initialized"}]"#);
        assert_eq!(batch.as_array().unwrap().len(), 1);
    }

    #[test]
    fn serve_reads_lines_and_survives_bytes_that_are_not_utf8() {
        let mut s = Server::new(Echo);
        let mut input: Vec<u8> = br#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#.to_vec();
        input.extend_from_slice(b"\n\xff\xfe\n");
        input.extend_from_slice(br#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#);
        let mut out = Vec::new();
        s.serve(std::io::Cursor::new(input), &mut out).unwrap();
        let lines: Vec<Value> = String::from_utf8(out).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[1]["error"]["code"], PARSE_ERROR);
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
            let mut s = Server::new(Echo);
            if let Some(reply) = s.handle_line(&line) {
                prop_assert!(serde_json::from_str::<Value>(&reply).is_ok());
            }
        }

        #[test]
        fn any_json_message_gets_an_answer_without_panicking(msg in json_value()) {
            let mut s = Server::new(Echo);
            if let Some(reply) = s.handle_line(&msg.to_string()) {
                let v: Value = serde_json::from_str(&reply).unwrap();
                prop_assert!(v.is_object() || v.is_array());
            }
        }
    }
}

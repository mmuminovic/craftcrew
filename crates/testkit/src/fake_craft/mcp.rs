//! `fake-craft mcp --connect <addr>`: an MCP server on stdio (JSON-RPC 2.0) that drives a running
//! app over its control channel, like `<app>-cli mcp --connect` (`docs/APPS.md`). It offers
//! a few tools, enough to test forwarding the official MCP.
//!
//! `FAKE_MCP_TOOLS=<n>` makes it a large server of `n` tools, shaped like LightCraft's (409 tools,
//! a quarter of a megabyte): the four below, a dozen high-level tools with long descriptions, one
//! `cmd_<id with . as _>` per fixture command (it runs that command on the channel), and
//! `cmd_fake_<i>` up to `n`. A tool that is not one of the four answers
//! `{"tool", "arguments"}` without asking the app.

use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::time::Duration;

use craftcrew_proto::CraftApp;
use serde_json::{Value, json};

const PROTOCOL_VERSIONS: &[&str] = &["2025-06-18", "2025-03-26", "2024-11-05"];

pub fn run(app: CraftApp, connect: &str, token_file: Option<&Path>) -> Result<(), String> {
    let token = match token_file {
        Some(path) => Some(std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?.trim().to_ascii_lowercase()),
        None => None,
    };
    // FilmCraft's bridge reads the token from its environment and sends it in every request.
    let request_token = super::request_token_env(app).and_then(|var| std::env::var(var).ok()).filter(|t| !t.is_empty());
    let channel = Channel { addr: connect.to_owned(), token, request_token };
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout();
    for line in stdin.lock().lines() {
        let line = line.map_err(|e| e.to_string())?;
        if line.trim().is_empty() {
            continue;
        }
        let reply = match serde_json::from_str::<Value>(&line) {
            Err(e) => Some(error(Value::Null, -32700, &format!("Parse error: {e}"))),
            Ok(msg) => handle(app, &channel, &msg),
        };
        if let Some(reply) = reply {
            writeln!(stdout, "{reply}").map_err(|e| e.to_string())?;
            stdout.flush().map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

/// `fake-craft mcp --headless`: a session of its own (no window, no channel), with a document in
/// memory. Its tools: `command_list`, `command_run` (export/save-like commands with a `path`
/// write the file), `doc_inspect`, `open_file`, `export` and `screenshot` (a PNG). Paths are
/// held to the automation roots, like the official CLIs'. Each call is logged to
/// `FAKE_CRAFT_LOG` as `{"headless": app, "tool", "arguments"}`.
pub fn run_headless(app: CraftApp, read_root: Option<PathBuf>, write_root: Option<PathBuf>) -> Result<(), String> {
    let mut session = Headless { app, read_root, write_root, path: None, ran: Vec::new(), dirty: false };
    serve(app, headless_tools(app), |name, args| session.call(name, args))
}

/// The server's input, read on a thread of its own so a tool that takes a while can still see
/// what arrives meanwhile (`notifications/cancelled`). `None`: the input closed.
struct Input {
    lines: std::sync::mpsc::Receiver<String>,
    /// Read while a tool waited, not yet handled.
    waiting: std::collections::VecDeque<String>,
}

impl Input {
    fn stdin() -> Self {
        let (tx, lines) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            for line in std::io::stdin().lock().lines() {
                let Ok(line) = line else { return };
                if tx.send(line).is_err() {
                    return;
                }
            }
        });
        Self { lines, waiting: std::collections::VecDeque::new() }
    }

    fn next(&mut self) -> Option<String> {
        self.waiting.pop_front().or_else(|| self.lines.recv().ok())
    }

    /// Wait `time`, keeping what arrives for later. `true`: a `notifications/cancelled` for the
    /// request `id` arrived, or the input closed.
    fn cancelled_within(&mut self, id: &Value, time: Duration) -> bool {
        let until = std::time::Instant::now() + time;
        loop {
            let left = until.saturating_duration_since(std::time::Instant::now());
            match self.lines.recv_timeout(left) {
                Ok(line) => {
                    let msg: Value = serde_json::from_str(&line).unwrap_or(Value::Null);
                    if msg.get("method").and_then(Value::as_str) == Some("notifications/cancelled") && msg.pointer("/params/requestId") == Some(id) {
                        return true;
                    }
                    self.waiting.push_back(line);
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => return false,
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return true,
            }
        }
    }
}

/// Tools for the tests of long calls (`craftcrew-mcp`), in every headless session; in its
/// `tools/list` only with `FAKE_CRAFT_TEST_TOOLS` set:
/// - `test_wait {ms}`: answers after `ms`; a `notifications/cancelled` for it ends it early
///   without an answer, as MCP asks;
/// - `test_spawn {seconds, pid_file}`: starts `/bin/sleep <seconds>`, writes its pid and this
///   server's to `pid_file` (`<child> <server>`) and waits for it, deaf to everything: a server
///   stuck in a call, with a child of its own;
/// - `test_progress {steps}`: reports `steps` times (`notifications/progress`, when the call
///   carries a `progressToken`), then answers.
///
/// `None`: not one of them. `Some(None)`: no answer is sent (the call was cancelled).
fn test_tool(name: &str, id: &Value, params: &Value, input: &mut Input, stdout: &mut impl Write) -> Option<Option<Value>> {
    let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
    let number = |key: &str| args.get(key).and_then(Value::as_u64).unwrap_or(0);
    match name {
        "test_wait" => {
            let ms = number("ms");
            Some(if input.cancelled_within(id, Duration::from_millis(ms)) { None } else { Some(text_result(json!({"waited_ms": ms}), false)) })
        }
        "test_spawn" => {
            let result = std::process::Command::new("/bin/sleep").arg(number("seconds").to_string()).spawn().and_then(|mut child| {
                if let Some(file) = args.get("pid_file").and_then(Value::as_str) {
                    std::fs::write(file, format!("{} {}", child.id(), std::process::id()))?;
                }
                child.wait()
            });
            Some(Some(match result {
                Ok(status) => text_result(json!({"slept": status.success()}), false),
                Err(e) => text_result(Value::String(e.to_string()), true),
            }))
        }
        "test_progress" => {
            let steps = number("steps");
            if let Some(token) = params.pointer("/_meta/progressToken") {
                for step in 1..=steps {
                    let note = json!({"jsonrpc": "2.0", "method": "notifications/progress", "params": {"progressToken": token, "progress": step, "total": steps, "message": format!("step {step} of {steps}")}});
                    let _ = writeln!(stdout, "{note}").and_then(|()| stdout.flush());
                }
            }
            Some(Some(text_result(json!({"steps": steps}), false)))
        }
        _ => None,
    }
}

/// The JSON-RPC loop on stdio, with `call` for `tools/call`.
fn serve(app: CraftApp, tools: Value, mut call: impl FnMut(&str, &Value) -> Option<Value>) -> Result<(), String> {
    let mut input = Input::stdin();
    let mut stdout = std::io::stdout();
    while let Some(line) = input.next() {
        if line.trim().is_empty() {
            continue;
        }
        let msg: Value = match serde_json::from_str(&line) {
            Ok(m) => m,
            Err(e) => {
                writeln!(stdout, "{}", error(Value::Null, -32700, &format!("Parse error: {e}"))).map_err(|e| e.to_string())?;
                continue;
            }
        };
        let Some(id) = msg.get("id").cloned() else { continue };
        let method = msg.get("method").and_then(Value::as_str).unwrap_or("");
        let params = msg.get("params").cloned().unwrap_or_else(|| json!({}));
        let ok = |result: Value| json!({"jsonrpc": "2.0", "id": id, "result": result});
        let reply = match method {
            "initialize" => {
                let asked = params.get("protocolVersion").and_then(Value::as_str).unwrap_or("");
                let version = PROTOCOL_VERSIONS.iter().find(|v| **v == asked).unwrap_or(&PROTOCOL_VERSIONS[0]);
                ok(
                    json!({"protocolVersion": version, "capabilities": {"tools": {}}, "serverInfo": {"name": format!("{app}-cli"), "version": "fake-craft headless"}}),
                )
            }
            "ping" => ok(json!({})),
            "tools/list" => ok(json!({"tools": tools})),
            "tools/call" => {
                let name = params.get("name").and_then(Value::as_str).unwrap_or("");
                let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
                match test_tool(name, &id, &params, &mut input, &mut stdout) {
                    // Cancelled: a cancelled request gets no answer.
                    Some(None) => continue,
                    Some(Some(result)) => ok(result),
                    None => match call(name, &args) {
                        Some(result) => ok(result),
                        None => error(id.clone(), -32602, &format!("unknown tool `{name}`")),
                    },
                }
            }
            _ => error(id.clone(), -32601, &format!("Method not found: {method}")),
        };
        writeln!(stdout, "{reply}").map_err(|e| e.to_string())?;
        stdout.flush().map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// The tools of a headless session. The command list is named as in the app's real CLI:
/// `command_list` (VectorCraft, PhotoCraft, LightCraft, FilmCraft, EffectCraft), `list_commands`
/// (DesignCraft, EffectCraft, FigCraft, SoundCraft).
fn headless_tools(app: CraftApp) -> Value {
    // AniCraft offers one tool per job, under its own names, and nothing else.
    if app == CraftApp::AniCraft {
        return anicraft_tools();
    }
    let object = |props: Value, required: &[&str]| json!({"type": "object", "properties": props, "required": required});
    let path = || json!({"type": "string"});
    let list = |name: &str| json!({"name": name, "description": "The app's commands.", "inputSchema": object(json!({"filter": {"type": "string"}}), &[]), "annotations": {"readOnlyHint": true}});
    let mut tools = match app {
        CraftApp::MaterialCraft | CraftApp::AniCraft => vec![list("command_list")],
        CraftApp::TextureCraft => vec![list("command_list")],
        CraftApp::SolidCraft => vec![list("list_commands")],
        CraftApp::CADCraft => vec![list("list_commands")],
        CraftApp::PdfCraft => vec![list("command_list")],
        CraftApp::WordCraft => vec![list("list_commands")],
        CraftApp::GridCraft => vec![list("list_commands")],
        CraftApp::VectorCraft | CraftApp::PhotoCraft | CraftApp::LightCraft | CraftApp::FilmCraft => vec![list("command_list")],
        CraftApp::EffectCraft => vec![list("list_commands"), list("command_list")],
        CraftApp::DesignCraft | CraftApp::FigCraft | CraftApp::SoundCraft | CraftApp::DeckCraft => vec![list("list_commands")],
    };
    let Value::Array(rest) = json!([
        {"name": "command_run", "description": "Run one command by id.", "inputSchema": object(json!({"id": {"type": "string"}, "params": {"type": "object"}}), &["id"]), "annotations": {"destructiveHint": true}},
        {"name": "doc_inspect", "description": "The document.", "inputSchema": object(json!({}), &[]), "annotations": {"readOnlyHint": true}},
        {"name": "open_file", "description": "Open a file.", "inputSchema": object(json!({"path": path()}), &["path"])},
        {"name": "export", "description": "Export the document.", "inputSchema": object(json!({"path": path(), "format": {"type": "string"}}), &["path"])},
        {"name": "screenshot", "description": "A PNG of the artboard.", "inputSchema": object(json!({"path": path()}), &[]), "annotations": {"readOnlyHint": true}},
    ]) else {
        return Value::Array(tools);
    };
    tools.extend(rest);
    tools.extend(document_tools(app));
    // The tools of long calls, for a test that reaches them through the hub (which forwards only
    // what a server lists).
    if std::env::var_os("FAKE_CRAFT_TEST_TOOLS").is_some_and(|v| !v.is_empty()) {
        let number = || json!({"type": "integer"});
        let read = json!({"readOnlyHint": true});
        tools.extend([
            json!({"name": "test_wait", "description": "Answers after `ms`.", "inputSchema": object(json!({"ms": number()}), &["ms"]), "annotations": read}),
            json!({"name": "test_spawn", "description": "Starts a sleeping child and waits for it.", "inputSchema": object(json!({"seconds": number(), "pid_file": path()}), &["seconds"]), "annotations": read}),
            json!({"name": "test_progress", "description": "Reports `steps` times.", "inputSchema": object(json!({"steps": number()}), &["steps"]), "annotations": read}),
        ]);
    }
    Value::Array(tools)
}

/// The tools of `anicraft-cli mcp` (AniCraft 0.2.1, `crates/cli/src/mcp.rs`): the command's id
/// is `command`, in `anicraft_run` and in each step of `anicraft_run_script`.
fn anicraft_tools() -> Value {
    let read = json!({"readOnlyHint": true, "openWorldHint": false});
    let writes = json!({"readOnlyHint": false, "destructiveHint": true, "idempotentHint": false, "openWorldHint": false});
    let step = json!({"type": "object", "properties": {"command": {"type": "string"}, "params": {"type": "object"}}, "required": ["command"]});
    json!([
        {"name": "anicraft_commands", "title": "List AniCraft commands", "description": "Lists the commands anicraft_run accepts: id, label, menu, shortcut, a summary of their params, and whether they change the document. Optionally only those whose id or label contains `filter`.",
            "inputSchema": {"type": "object", "properties": {"filter": {"type": "string"}}}, "annotations": read},
        {"name": "anicraft_run", "title": "Run an AniCraft command", "description": "Runs one command (see anicraft_commands) with its params and returns its result, plus the document revision and current frame. Commands that would lose work or replace a file need \"confirm\": true in params.",
            "inputSchema": step, "annotations": writes},
        {"name": "anicraft_run_script", "title": "Run several AniCraft commands", "description": "Runs commands in order and returns each result. Stops at the first error and says which step failed; the steps before it stay done (undo them with edit.undo).",
            "inputSchema": {"type": "object", "properties": {"steps": {"type": "array", "items": step}}, "required": ["steps"]}, "annotations": writes},
        {"name": "anicraft_document", "title": "Describe the document", "description": "The open document: stage size and frame rate, scenes, the current scene's layers and keyframes, library symbols, and the current scene, frame, layer and selection.",
            "inputSchema": {"type": "object", "properties": {}}, "annotations": read},
        {"name": "anicraft_render", "title": "Look at a frame", "description": "A frame of the current scene as a PNG picture, exactly as exported. `frame` is 0-based (default: the current frame); `scale` defaults to 0.5 of the stage size.",
            "inputSchema": {"type": "object", "properties": {"frame": {"type": "integer", "minimum": 0}, "scale": {"type": "number", "exclusiveMinimum": 0, "maximum": 4}}}, "annotations": read},
    ])
}

/// The frames of the fake AniCraft document.
const ANICRAFT_FRAMES: u64 = 24;

/// A headless session's state.
struct Headless {
    app: CraftApp,
    read_root: Option<PathBuf>,
    write_root: Option<PathBuf>,
    path: Option<String>,
    ran: Vec<String>,
    /// AniCraft: changed since it was saved (a new or opened document then needs `confirm`).
    dirty: bool,
}

fn text_result(v: Value, is_error: bool) -> Value {
    let text = match v {
        Value::String(s) => s,
        other => other.to_string(),
    };
    json!({"content": [{"type": "text", "text": text}], "isError": is_error})
}

impl Headless {
    fn inside(root: &Option<PathBuf>, path: &str, what: &str) -> Result<(), String> {
        match root {
            Some(root) if !Path::new(path).starts_with(root) => Err(format!("path outside the automation {what} root: {path}")),
            _ => Ok(()),
        }
    }

    fn write(&self, path: &str) -> Result<(), String> {
        Self::inside(&self.write_root, path, "write")?;
        let bytes = if path.to_ascii_lowercase().ends_with(".png") {
            crate::png::tiny_png(64, 40, [200, 80, 40, 255])
        } else {
            format!("fake-craft {} headless\n", self.app).into_bytes()
        };
        std::fs::write(path, bytes).map_err(|e| format!("cannot write {path}: {e}"))
    }

    /// One AniCraft command, as its engine does it: what would lose unsaved work or replace a
    /// file is refused until the params say `confirm: true`.
    fn anicraft_step(&mut self, step: &Value) -> Result<Value, String> {
        let id = step.get("command").and_then(Value::as_str).ok_or("missing \"command\"")?.to_owned();
        let params = step.get("params").cloned().unwrap_or_else(|| json!({}));
        if !params.is_object() {
            return Err(format!("{id}: \"params\" must be an object"));
        }
        if !crate::fake_craft::fixture_headless_commands(self.app).contains(&format!("\"id\": \"{id}\"")) {
            return Err(format!("{id}: unknown command"));
        }
        let confirmed = params.get("confirm").and_then(Value::as_bool) == Some(true);
        let path = params.get("path").or_else(|| params.get("dir")).and_then(Value::as_str).map(str::to_owned);
        let writes = id.starts_with("file.save") || id.starts_with("file.export_");
        match (&path, id.as_str()) {
            (Some(p), _) if writes => {
                Self::inside(&self.write_root, p, "write").map_err(|e| format!("{id}: {e}"))?;
                if id == "file.export_png_sequence" {
                    std::fs::create_dir_all(p).map_err(|e| format!("{id}: {p}: {e}"))?;
                    self.write(&format!("{p}/frame-0001.png")).map_err(|e| format!("{id}: {e}"))?;
                } else {
                    if Path::new(p).exists() && !confirmed {
                        return Err(format!("{id}: {p} already exists; pass \"confirm\": true to replace it"));
                    }
                    self.write(p).map_err(|e| format!("{id}: {e}"))?;
                }
                if id.starts_with("file.save") {
                    self.path = Some(p.clone());
                    self.dirty = false;
                }
            }
            (None, _) if writes && !(id == "file.save" && self.path.is_some()) => return Err(format!("{id}: param 'path' is required")),
            (_, "file.new" | "file.open") => {
                if self.dirty && !confirmed {
                    return Err(format!("{id}: the document has changes that are not saved; pass \"confirm\": true to discard them"));
                }
                if let Some(p) = &path {
                    Self::inside(&self.read_root, p, "read").map_err(|e| format!("{id}: {e}"))?;
                }
                self.path = path.clone().filter(|_| id == "file.open");
                self.dirty = false;
            }
            (_, "file.discard_recovery" | "plugin.install") if !confirmed => {
                return Err(format!("{id}: pass \"confirm\": true to go on"));
            }
            _ => {}
        }
        // What changes the document (`mutates` in the list).
        if ["draw.", "timeline.", "plugin.run"].iter().any(|p| id.starts_with(p)) {
            self.dirty = true;
        }
        self.ran.push(id.clone());
        Ok(json!({"command": id, "path": path}))
    }

    /// AniCraft's five tools; `None` for any other name.
    fn anicraft(&mut self, name: &str, args: &Value) -> Option<Value> {
        let revision = |s: &Self| s.ran.len();
        Some(match name {
            "anicraft_commands" => {
                let filter = args.get("filter").and_then(Value::as_str).unwrap_or("").to_lowercase();
                let all: Vec<Value> = serde_json::from_str(crate::fake_craft::fixture_headless_commands(self.app)).unwrap_or_default();
                let found: Vec<Value> = all
                    .into_iter()
                    .filter(|c| {
                        let hay = format!("{} {}", c["id"].as_str().unwrap_or_default(), c["label"].as_str().unwrap_or_default()).to_lowercase();
                        filter.split_whitespace().all(|w| hay.contains(w))
                    })
                    .collect();
                text_result(Value::String(serde_json::to_string_pretty(&found).unwrap_or_default()), false)
            }
            "anicraft_run" => match self.anicraft_step(args) {
                Ok(v) => text_result(json!({"result": v, "revision": revision(self), "frame": 0, "scene": 0}), false),
                Err(e) => text_result(Value::String(e), true),
            },
            "anicraft_run_script" => {
                let steps = args.get("steps").and_then(Value::as_array).cloned().unwrap_or_default();
                let mut results = Vec::new();
                for (i, step) in steps.iter().enumerate() {
                    match self.anicraft_step(step) {
                        Ok(v) => results.push(v),
                        Err(e) => return Some(text_result(json!({"failed_step": i + 1, "error": e, "done": results}), true)),
                    }
                }
                text_result(json!({"results": results, "revision": revision(self), "frame": 0}), false)
            }
            "anicraft_document" => text_result(
                json!({"stage": {"width": 550, "height": 400, "fps": 24.0}, "path": self.path, "dirty": self.dirty, "frames": ANICRAFT_FRAMES,
                    "scene": 0, "frame": 0, "ran": self.ran}),
                false,
            ),
            "anicraft_render" => {
                let frame = args.get("frame").and_then(Value::as_u64).unwrap_or(0);
                if frame >= ANICRAFT_FRAMES {
                    return Some(text_result(
                        Value::String(format!(
                            "frame {frame} is past the end: the scene has {ANICRAFT_FRAMES} frames (0 to {})",
                            ANICRAFT_FRAMES - 1
                        )),
                        true,
                    ));
                }
                let scale = args.get("scale").and_then(Value::as_f64).unwrap_or(0.5);
                // A picture of the stage at the scale asked for, as the real tool gives.
                let (w, h) = ((550.0 * scale).round().max(1.0) as u32, (400.0 * scale).round().max(1.0) as u32);
                let png = crate::png::tiny_png(w, h, [250, 250, 250, 255]);
                json!({"content": [
                    {"type": "image", "data": crate::png::base64(&png), "mimeType": "image/png"},
                    {"type": "text", "text": format!("Frame {frame} of scene 0 at {:.0}% (550×400 stage).", scale * 100.0)},
                ], "isError": false})
            }
            _ => return None,
        })
    }

    fn call(&mut self, name: &str, args: &Value) -> Option<Value> {
        if let Some(log) = std::env::var_os("FAKE_CRAFT_LOG").filter(|v| !v.is_empty())
            && let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(log)
        {
            // One write per line: two sessions may log at once.
            let _ = f.write_all(format!("{}\n", json!({"headless": self.app, "tool": name, "arguments": args})).as_bytes());
        }
        if self.app == CraftApp::AniCraft {
            return self.anicraft(name, args);
        }
        let path = args.get("path").and_then(Value::as_str).map(str::to_owned);
        let result = match name {
            // What the real CLI answers headless (`fixtures/craft/<app>/headless-commands.json`);
            // FigCraft's `list_commands` answers in prose.
            "list_commands" if self.app == CraftApp::FigCraft => {
                let ids: Vec<String> =
                    crate::fake_craft::fixture_commands(self.app).iter().filter_map(|c| c["id"].as_str().map(str::to_owned)).collect();
                Ok(Value::String(format!("{} commands (id — label): {}", ids.len(), ids.join(", "))))
            }
            "command_list" | "list_commands" => Ok(Value::String(crate::fake_craft::fixture_headless_commands(self.app).to_owned())),
            "doc_inspect" => Ok(
                json!({"documents": [{"title": self.path.as_deref().and_then(|p| Path::new(p).file_name()?.to_str()).unwrap_or("Untitled"), "path": self.path}], "activeDocument": 0, "ran": self.ran}),
            ),
            // PhotoCraft's document tools work in a session of its own.
            "doc_place" => match path {
                Some(p) => Self::inside(&self.read_root, &p, "read").map(|()| {
                    self.ran.push("file.placeEmbedded".to_owned());
                    json!({"placed": p})
                }),
                None => Err("missing `path`".into()),
            },
            "doc_save" => match path {
                Some(p) => self.write(&p).map(|()| json!({"path": p, "format": args.get("format")})),
                None => Err("missing `path`".into()),
            },
            "doc_select" | "doc_close" | "doc_export_layers" | "doc_replace_smart_object" if self.app == CraftApp::PhotoCraft => {
                Ok(json!({"tool": name, "arguments": args}))
            }
            "open_file" => match path {
                Some(p) => Self::inside(&self.read_root, &p, "read").map(|()| {
                    self.path = Some(p.clone());
                    json!({"opened": p})
                }),
                None => Err("missing `path`".into()),
            },
            "export" => match path {
                Some(p) => self.write(&p).map(|()| json!({"path": p})),
                None => Err("missing `path`".into()),
            },
            "screenshot" => {
                let png = crate::png::tiny_png(64, 40, [40, 40, 40, 255]);
                match path {
                    Some(p) => self.write(&p).map(|()| json!({"path": p, "width": 64, "height": 40})),
                    None => {
                        let data = crate::png::base64(&png);
                        return Some(json!({"content": [{"type": "image", "data": data, "mimeType": "image/png"}], "isError": false}));
                    }
                }
            }
            "command_run" => {
                let id = args.get("id").and_then(Value::as_str).unwrap_or_default().to_owned();
                let params = args.get("params").cloned().unwrap_or_else(|| json!({}));
                let p = params.get("path").and_then(Value::as_str).map(str::to_owned);
                let lower = id.to_ascii_lowercase();
                let done = match (&p, ["save", "export", "render"].iter().any(|w| lower.contains(w))) {
                    (Some(p), true) => self.write(p),
                    (Some(p), false) if lower.contains("open") => Self::inside(&self.read_root, p, "read").map(|()| self.path = Some(p.clone())),
                    _ => Ok(()),
                };
                done.map(|()| {
                    self.ran.push(id.clone());
                    json!({"command": id, "executed": self.ran.len(), "path": p})
                })
            }
            _ => return None,
        };
        Some(match result {
            Ok(v) => text_result(v, false),
            Err(e) => text_result(Value::String(e), true),
        })
    }
}

fn error(id: Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

/// The reply to one message; notifications (no `id`) get none.
fn handle(app: CraftApp, channel: &Channel, msg: &Value) -> Option<Value> {
    let id = msg.get("id").cloned()?;
    let method = msg.get("method").and_then(Value::as_str).unwrap_or("");
    let params = msg.get("params").cloned().unwrap_or_else(|| json!({}));
    let ok = |result: Value| json!({"jsonrpc": "2.0", "id": id, "result": result});
    Some(match method {
        "initialize" => {
            let asked = params.get("protocolVersion").and_then(Value::as_str).unwrap_or("");
            let version = PROTOCOL_VERSIONS.iter().find(|v| **v == asked).unwrap_or(&PROTOCOL_VERSIONS[0]);
            ok(json!({
                "protocolVersion": version,
                "capabilities": {"tools": {}},
                "serverInfo": {"name": format!("{app}-cli"), "version": "fake-craft"},
            }))
        }
        "ping" => ok(json!({})),
        "tools/list" => ok(json!({"tools": all_tools(app)})),
        "tools/call" => {
            let name = params.get("name").and_then(Value::as_str).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
            match call_tool(channel, name, &args)
                .or_else(|| call_extra(app, channel, name, &args))
                .or_else(|| call_document(app, channel, name, &args))
            {
                Some(result) => ok(result),
                None => error(id.clone(), -32602, &format!("unknown tool `{name}`")),
            }
        }
        _ => error(id.clone(), -32601, &format!("Method not found: {method}")),
    })
}

fn tools() -> Value {
    let object = |props: Value, required: &[&str]| json!({"type": "object", "properties": props, "required": required});
    json!([
        {"name": "command_list", "description": "List the app's commands (engine.commands).",
         "inputSchema": object(json!({"filter": {"type": "string"}}), &[]), "annotations": {"readOnlyHint": true}},
        {"name": "command_run", "description": "Run one command by id (engine.execute).",
         "inputSchema": object(json!({"id": {"type": "string"}, "params": {"type": "object"}}), &["id"]), "annotations": {"destructiveHint": true}},
        {"name": "ui_inspect", "description": "The app's UI state (ui.inspect).",
         "inputSchema": object(json!({}), &[]), "annotations": {"readOnlyHint": true}},
        {"name": "ui_screenshot", "description": "A PNG of the app window (ui.screenshot).",
         "inputSchema": object(json!({}), &[]), "annotations": {"readOnlyHint": true}},
    ])
}

/// The high-level tools of a large server.
const EXTRA_TOOLS: &[&str] = &[
    "doc_inspect",
    "render_preview",
    "import",
    "query_photos",
    "select_photos",
    "list_controls",
    "get_develop",
    "set_develop",
    "apply_preset",
    "crop",
    "render_photo",
    "export",
    "run_command",
];

/// `FAKE_MCP_TOOLS`: how many tools the server offers, when it is a large one.
fn tool_count() -> Option<usize> {
    std::env::var("FAKE_MCP_TOOLS").ok()?.trim().parse().ok()
}

/// The tools of a large server beyond the four of [`tools`]: see the module's description.
fn extra_tools(app: CraftApp, count: usize) -> Vec<Value> {
    // As long as the real ones: 600 to 7500 characters a definition.
    let long = |what: &str, chars: usize| {
        format!("{what} {}", "Params: {ids?, preset?, format?: jpeg|png|tiff, longEdge?, quality?: 1..100}. ".repeat(chars / 80))
    };
    let read = |name: &str| ["inspect", "preview", "query", "list", "get"].iter().any(|w| name.split('_').any(|p| p == *w));
    let high = EXTRA_TOOLS.iter().map(|name| {
        json!({"name": name, "description": long(&format!("{name}: a high-level tool."), if *name == "export" { 7000 } else { 900 }),
               "inputSchema": {"type": "object", "additionalProperties": true}, "annotations": {"readOnlyHint": read(name)}})
    });
    let mirrors = super::fixture_commands(app).into_iter().filter_map(|c| {
        let id = c.get("id")?.as_str()?.to_owned();
        Some(json!({"name": format!("cmd_{}", id.replace('.', "_")), "description": long(&format!("(command `{id}`)."), 400),
                    "inputSchema": {"type": "object", "additionalProperties": true}, "annotations": {"destructiveHint": true}}))
    });
    let mut extra: Vec<Value> = high.chain(mirrors).collect();
    let filler = (0..count.saturating_sub(4 + extra.len())).map(|i| {
        json!({"name": format!("cmd_fake_{i}"), "description": long(&format!("Fake {i} (command `fake.{i}`)."), 400),
               "inputSchema": {"type": "object", "additionalProperties": true}, "annotations": {"destructiveHint": true}})
    });
    extra.extend(filler);
    extra.truncate(count.saturating_sub(4));
    extra
}

fn all_tools(app: CraftApp) -> Value {
    let mut all = tools();
    if let (Some(count), Some(list)) = (tool_count(), all.as_array_mut()) {
        list.extend(extra_tools(app, count));
    }
    if let Some(list) = all.as_array_mut() {
        list.extend(document_tools(app));
    }
    all
}

/// PhotoCraft's document tools, as its real server lists them in both modes. With the window
/// (`--connect`) the ones that send a `file.*` command are refused by the app's automation
/// filter, as the real ones are; headless they work.
fn document_tools(app: CraftApp) -> Vec<Value> {
    if app != CraftApp::PhotoCraft {
        return Vec::new();
    }
    let object = |props: Value, required: &[&str]| json!({"type": "object", "properties": props, "required": required});
    let text = || json!({"type": "string"});
    let number = || json!({"type": "integer"});
    vec![
        json!({"name": "doc_place", "description": "Place a file into the document (file.placeEmbedded).", "inputSchema": object(json!({"path": text()}), &["path"])}),
        json!({"name": "doc_select", "description": "Make a document the active one.", "inputSchema": object(json!({"index": number()}), &["index"]), "annotations": {"destructiveHint": true}}),
        json!({"name": "doc_close", "description": "Close a document.", "inputSchema": object(json!({"index": number()}), &[]), "annotations": {"destructiveHint": true}}),
        json!({"name": "doc_export_layers", "description": "Each layer as a file.", "inputSchema": object(json!({"dir": text()}), &["dir"]), "annotations": {"destructiveHint": true}}),
        json!({"name": "doc_replace_smart_object", "description": "Replace a smart object's contents.", "inputSchema": object(json!({"path": text()}), &["path"]), "annotations": {"destructiveHint": true}}),
        json!({"name": "doc_save", "description": "Save the document.",
               "inputSchema": object(json!({"path": text(), "format": text(), "quality": number(), "index": number()}), &["path"]), "annotations": {"destructiveHint": true}}),
    ]
}

/// A document tool of PhotoCraft with the window: `doc_save` goes through `app.save`; the others
/// send a command the desktop refuses.
fn call_document(app: CraftApp, channel: &Channel, name: &str, args: &Value) -> Option<Value> {
    document_tools(app).iter().find(|t| t["name"] == name)?;
    let result = match name {
        "doc_save" if args.get("format").is_none() && args.get("quality").is_none() && args.get("index").is_none() => {
            channel.call("app.save", json!({"path": args.get("path")}))
        }
        "doc_save" => Err("automation command `file.saveAs` uses ambient filesystem paths and is disabled".to_owned()),
        "doc_place" => Err("automation command `file.placeEmbedded` uses ambient filesystem paths and is disabled".to_owned()),
        other => Err(format!("`{other}` is not available through the desktop bridge")),
    };
    Some(match result {
        Ok(v) => text_result(v, false),
        Err(e) => text_result(Value::String(e), true),
    })
}

/// A tool of a large server: the mirror of a fixture command runs it, any other answers what it
/// was called with. `None` for an unknown tool.
fn call_extra(app: CraftApp, channel: &Channel, name: &str, args: &Value) -> Option<Value> {
    extra_tools(app, tool_count()?).iter().find(|t| t["name"] == name)?;
    let mirrored = super::fixture_commands(app).into_iter().find_map(|c| {
        let id = c.get("id")?.as_str()?.to_owned();
        (format!("cmd_{}", id.replace('.', "_")) == name).then_some(id)
    });
    Some(match mirrored {
        Some(id) => match channel.call("engine.execute", json!({"command": id, "params": args})) {
            Ok(result) => json!({"content": [{"type": "text", "text": result.to_string()}], "isError": false}),
            Err(e) => json!({"content": [{"type": "text", "text": e}], "isError": true}),
        },
        None => json!({"content": [{"type": "text", "text": json!({"tool": name, "arguments": args}).to_string()}], "isError": false}),
    })
}

/// `None` for an unknown tool.
fn call_tool(channel: &Channel, name: &str, args: &Value) -> Option<Value> {
    let (method, params) = match name {
        "command_list" => ("engine.commands", json!({"filter": args.get("filter").cloned().unwrap_or(json!(""))})),
        "command_run" => (
            "engine.execute",
            json!({"command": args.get("id").cloned().unwrap_or(Value::Null), "params": args.get("params").cloned().unwrap_or(json!({}))}),
        ),
        "ui_inspect" => ("ui.inspect", json!({})),
        "ui_screenshot" => ("ui.screenshot", json!({})),
        _ => return None,
    };
    Some(match channel.call(method, params) {
        Ok(result) if name == "ui_screenshot" => json!({
            "content": [{"type": "image", "data": result.get("base64").cloned().unwrap_or(Value::Null), "mimeType": "image/png"}],
            "isError": false,
        }),
        Ok(result) => json!({"content": [{"type": "text", "text": result.to_string()}], "isError": false}),
        Err(e) => json!({"content": [{"type": "text", "text": e}], "isError": true}),
    })
}

/// One control-channel connection per call (authenticated when there is a token).
struct Channel {
    addr: String,
    token: Option<String>,
    request_token: Option<String>,
}

impl Channel {
    fn call(&self, method: &str, params: Value) -> Result<Value, String> {
        let stream = TcpStream::connect(&self.addr).map_err(|e| format!("cannot connect to {}: {e}", self.addr))?;
        stream.set_read_timeout(Some(Duration::from_secs(90))).map_err(|e| e.to_string())?;
        let mut reader = BufReader::new(stream.try_clone().map_err(|e| e.to_string())?);
        let mut out = stream;
        let mut round_trip = |request: Value| -> Result<Value, String> {
            writeln!(out, "{request}").map_err(|e| e.to_string())?;
            let mut line = String::new();
            reader.read_line(&mut line).map_err(|e| e.to_string())?;
            let reply: Value = serde_json::from_str(&line).map_err(|e| format!("bad reply: {e}"))?;
            if reply.get("ok").and_then(Value::as_bool) == Some(true) {
                Ok(reply.get("result").cloned().unwrap_or(Value::Null))
            } else {
                Err(reply.get("error").and_then(Value::as_str).unwrap_or("error").to_owned())
            }
        };
        if let Some(token) = &self.token {
            round_trip(json!({"id": "auth", "method": "auth", "params": {"token": token}}))?;
        }
        match &self.request_token {
            Some(token) => round_trip(json!({"id": 1, "token": token, "method": method, "params": params})),
            None => round_trip(json!({"id": 1, "method": method, "params": params})),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn offline() -> Channel {
        Channel { addr: "127.0.0.1:1".into(), token: None, request_token: None }
    }

    #[test]
    fn handshake_and_listing() {
        let ch = offline();
        let init =
            handle(CraftApp::DesignCraft, &ch, &json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26"}}))
                .unwrap();
        assert_eq!(init["result"]["protocolVersion"], "2025-03-26");
        assert_eq!(init["result"]["serverInfo"]["name"], "designcraft-cli");
        assert!(handle(CraftApp::DesignCraft, &ch, &json!({"jsonrpc":"2.0","method":"notifications/initialized"})).is_none());
        let list = handle(CraftApp::DesignCraft, &ch, &json!({"jsonrpc":"2.0","id":2,"method":"tools/list"})).unwrap();
        let names: Vec<&str> = list["result"]["tools"].as_array().unwrap().iter().filter_map(|t| t["name"].as_str()).collect();
        assert_eq!(names, ["command_list", "command_run", "ui_inspect", "ui_screenshot"]);
    }

    #[test]
    fn errors() {
        let ch = offline();
        let r = handle(CraftApp::VectorCraft, &ch, &json!({"jsonrpc":"2.0","id":3,"method":"nope"})).unwrap();
        assert_eq!(r["error"]["code"], -32601);
        let r = handle(CraftApp::VectorCraft, &ch, &json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"nope"}})).unwrap();
        assert_eq!(r["error"]["code"], -32602);
        // Nothing listens on port 1: the tool reports the error instead of failing the call.
        let r = handle(CraftApp::VectorCraft, &ch, &json!({"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"ui_inspect"}})).unwrap();
        assert_eq!(r["result"]["isError"], true);
    }
}

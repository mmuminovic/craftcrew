//! The control channel: TCP on 127.0.0.1, one JSON object per line each way
//! (`docs/APPS.md` › Common protocol).

use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use craftcrew_proto::CraftApp;
use serde_json::{Value, json};

use super::{MAX_CONNECTIONS, Profile, fixture_commands};
use crate::png::{base64, tiny_png};

/// Size of `ui.screenshot` PNGs.
pub const SCREENSHOT_SIZE: (u32, u32) = (8, 6);

pub struct Config {
    /// `engine.commands`; `None` = the app's fixture.
    pub commands: Option<Vec<Value>>,
    pub profile: Profile,
    pub port: Option<u16>,
    /// `auth {token}` first on every connection (PhotoCraft, or any app with a token file).
    pub token: Option<String>,
    /// The token every request carries as a top-level `request_field` (FilmCraft 0.13+, from
    /// `FILMCRAFT_CONTROL_TOKEN`; see `FAKE_AUTH`).
    pub request_token: Option<String>,
    /// The request field of `request_token` (`token`, WordCraft `key`).
    pub request_field: String,
    /// Where the app writes `request_token` once it listens (`{port}`: its port), as apps that
    /// make their own token do (CADCraft, WordCraft).
    pub token_out: Option<PathBuf>,
    /// A refused token keeps the request's `id` (CADCraft); the others answer without it.
    pub refusal_keeps_id: bool,
    /// The `command.run` / `command.list` channel (TextureCraft, MaterialCraft): no
    /// `engine.*`, no `app.quit`, and `ui.screenshot` answers `{width, height, png}` only.
    pub command_run: bool,
    pub version: String,
    pub idle: Option<Duration>,
    pub log: Option<PathBuf>,
    pub args: Vec<String>,
}

/// The in-memory "document": what the app was asked to do.
#[derive(Debug, Default)]
struct Document {
    /// Background jobs (`"wait": false`): `{id, command, state, result}`; they finish at once.
    jobs: Vec<Value>,
    path: Option<String>,
    dirty: bool,
    commands: Vec<Value>,
    ui_events: Vec<Value>,
    screenshots: u64,
    /// PhotoCraft's open documents, one tab each (`ui.inspect` › `session`), for the commands
    /// that name a document by its index: `layer.copyToDocument`, `document.activate`,
    /// `file.close {document}`. `None` until first asked: it starts with the one document.
    tabs: Option<Tabs>,
}

/// PhotoCraft's tabs: the documents and the index of the active one.
#[derive(Debug)]
struct Tabs {
    documents: Vec<Tab>,
    active: usize,
}

#[derive(Debug)]
struct Tab {
    name: String,
    path: Option<String>,
    layers: Vec<String>,
    dirty: bool,
}

impl Tab {
    fn of(path: Option<&str>, name: &str) -> Self {
        let name = path.and_then(|p| std::path::Path::new(p).file_name()).map_or_else(|| name.to_owned(), |n| n.to_string_lossy().into_owned());
        Self { name, path: path.map(str::to_owned), layers: vec!["Background".to_owned()], dirty: false }
    }
}

impl Document {
    fn tabs(&mut self) -> &mut Tabs {
        let path = self.path.clone();
        self.tabs
            .get_or_insert_with(|| Tabs { documents: if no_document() { Vec::new() } else { vec![Tab::of(path.as_deref(), "Untitled")] }, active: 0 })
    }
}

impl Tabs {
    fn open(&mut self, tab: Tab) {
        self.documents.push(tab);
        self.active = self.documents.len() - 1;
    }

    /// The index a command names (`key`), the active one without it. An error as the app's.
    fn index(&self, command: &str, params: &Value, key: &str) -> Result<usize, String> {
        let index = match params.get(key) {
            None | Some(Value::Null) => self.active,
            Some(v) => v.as_u64().ok_or_else(|| format!("invalid parameters for `{command}`: `{key}` is a document's index"))? as usize,
        };
        if index >= self.documents.len() {
            return Err(format!("invalid parameters for `{command}`: no document at index {index} ({} open)", self.documents.len()));
        }
        Ok(index)
    }

    /// The commands that name documents. `None`: not one of them.
    fn command(&mut self, command: &str, params: &Value) -> Option<Result<Value, String>> {
        Some(match command {
            "file.new" => {
                let n = self.documents.len() + 1;
                self.open(Tab::of(None, &format!("Untitled-{n}")));
                Ok(json!({"document": self.active}))
            }
            "layer.copyToDocument" => (|| {
                if params.get("document").is_none() {
                    return Err(format!("invalid parameters for `{command}`: missing `document`"));
                }
                let (to, from) = (self.index(command, params, "document")?, self.index(command, params, "source")?);
                if to == from {
                    return Err(format!("invalid parameters for `{command}`: the destination is the source document"));
                }
                let copied: Vec<String> = match self.documents.get(from) {
                    Some(source) => source.layers.iter().map(|l| format!("{l} of {}", source.name)).collect(),
                    None => Vec::new(),
                };
                if let Some(target) = self.documents.get_mut(to) {
                    target.layers.extend(copied.iter().cloned());
                    target.dirty = true;
                }
                Ok(json!({"layers": copied, "document": to, "center": params.get("center"), "at": params.get("at")}))
            })(),
            "document.activate" => self.index(command, params, "document").map(|index| {
                self.active = index;
                json!({"document": index})
            }),
            "file.close" => self.index(command, params, "document").map(|index| {
                self.documents.remove(index);
                if index < self.active || self.active >= self.documents.len() {
                    self.active = self.active.saturating_sub(1);
                }
                Value::Null
            }),
            _ => return None,
        })
    }

    fn inspect(&self) -> Value {
        let documents: Vec<Value> = self
            .documents
            .iter()
            .map(|d| json!({"name": d.name, "path": d.path, "dirty": d.dirty, "layers": d.layers, "width": 1920, "height": 1080}))
            .collect();
        json!({"active": self.active, "documents": documents})
    }
}

struct Shared {
    config: Config,
    commands: Vec<Value>,
    doc: Mutex<Document>,
    log: Option<Mutex<File>>,
    active: AtomicUsize,
    next_conn: AtomicU64,
}

impl Shared {
    fn app(&self) -> CraftApp {
        self.config.profile.app
    }

    fn doc(&self) -> std::sync::MutexGuard<'_, Document> {
        self.doc.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// One JSONL entry per request line received.
    fn log(&self, conn: u64, entry: Value) {
        let Some(log) = &self.log else { return };
        let ts = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
        let mut line = json!({ "ts_ms": ts, "conn": conn });
        if let (Some(obj), Value::Object(extra)) = (line.as_object_mut(), entry) {
            obj.extend(extra);
        }
        let mut file = log.lock().unwrap_or_else(PoisonError::into_inner);
        let _ = writeln!(file, "{line}");
    }
}

/// Serve until the process is killed (or `app.quit`). Without a port there is no channel, but
/// the "app" keeps running, as the real ones do.
pub fn run(config: Config) -> Result<(), String> {
    let app = config.profile.app;
    let log = match &config.log {
        Some(path) => {
            Some(Mutex::new(OpenOptions::new().create(true).append(true).open(path).map_err(|e| format!("cannot open {}: {e}", path.display()))?))
        }
        None => None,
    };
    let Some(port) = config.port else {
        park();
    };
    let listener = match TcpListener::bind(("127.0.0.1", port)) {
        Ok(l) => l,
        Err(e) => {
            // The real apps keep running without the channel and only say so on stderr.
            eprintln!("{app}: control server failed to bind 127.0.0.1:{port}: {e}");
            park();
        }
    };
    let actual = listener.local_addr().map_err(|e| e.to_string())?.port();
    if let (Some(out), Some(token)) = (&config.token_out, &config.request_token) {
        let path = PathBuf::from(out.display().to_string().replace("{port}", &actual.to_string()));
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
        }
        std::fs::write(&path, format!("{token}\n")).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    }
    eprintln!("{app}: control server listening on 127.0.0.1:{actual}");
    let shared = Arc::new(Shared {
        commands: config.commands.clone().unwrap_or_else(|| fixture_commands(app)),
        config,
        doc: Mutex::new(Document::default()),
        log,
        active: AtomicUsize::new(0),
        next_conn: AtomicU64::new(1),
    });
    for stream in listener.incoming() {
        let Ok(mut stream) = stream else { continue };
        if shared.active.fetch_add(1, Ordering::SeqCst) >= MAX_CONNECTIONS {
            shared.active.fetch_sub(1, Ordering::SeqCst);
            let reply = if app == CraftApp::PhotoCraft {
                json!({"id": null, "ok": false, "error": "connection limit reached"})
            } else {
                json!({"ok": false, "error": "too many control connections"})
            };
            let _ = writeln!(stream, "{reply}");
            continue;
        }
        let shared = Arc::clone(&shared);
        std::thread::spawn(move || {
            let conn = shared.next_conn.fetch_add(1, Ordering::SeqCst);
            let _ = serve_connection(&shared, conn, stream);
            shared.active.fetch_sub(1, Ordering::SeqCst);
        });
    }
    Ok(())
}

fn park() -> ! {
    loop {
        std::thread::park();
    }
}

enum Line {
    Request {
        id: Value,
        method: String,
        params: Value,
        token: Option<String>,
    },
    /// Not a request: what is wrong with it.
    Bad(String),
}

fn classify(text: &str, field: &str) -> Line {
    let value: Value = match serde_json::from_str(text) {
        Ok(v) => v,
        Err(e) => return Line::Bad(format!("request is not JSON: {e}")),
    };
    let Some(obj) = value.as_object() else {
        return Line::Bad("request is not a JSON object".into());
    };
    let Some(method) = obj.get("method").and_then(Value::as_str) else {
        return Line::Bad("request has no string `method`".into());
    };
    Line::Request {
        id: obj.get("id").cloned().unwrap_or(Value::Null),
        method: method.to_owned(),
        params: obj.get("params").cloned().unwrap_or_else(|| json!({})),
        token: obj.get(field).and_then(Value::as_str).map(str::to_owned),
    }
}

fn serve_connection(shared: &Shared, conn: u64, stream: TcpStream) -> std::io::Result<()> {
    let profile = shared.config.profile;
    stream.set_read_timeout(shared.config.idle)?;
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut out = stream;
    let mut send = |reply: Value| -> std::io::Result<()> { writeln!(out, "{reply}") };
    let mut authenticated = shared.config.token.is_none();
    // With the newline counted or not, the most bytes a valid line can take.
    let max_total = if profile.max_line_includes_newline { profile.max_line } else { profile.max_line + 1 };
    let max_content = if profile.max_line_includes_newline { profile.max_line - 1 } else { profile.max_line };
    let photocraft = profile.app == CraftApp::PhotoCraft;
    loop {
        let mut buf = Vec::new();
        match (&mut reader).take(max_total as u64 + 1).read_until(b'\n', &mut buf) {
            Ok(0) => return Ok(()),
            Ok(_) => {}
            // Idle for too long: closed without a word, as PhotoCraft does, or with LightCraft's line.
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                return if profile.idle_close_says && buf.is_empty() {
                    send(json!({"ok": false, "error": "control connection idle read timed out; closing the connection"}))
                } else {
                    Ok(())
                };
            }
            Err(e) => return Err(e),
        }
        let content = buf.strip_suffix(b"\n").unwrap_or(&buf);
        let content = content.strip_suffix(b"\r").unwrap_or(content);
        if buf.len() > max_total || content.len() > max_content {
            shared.log(conn, json!({"invalid": format!("<{} bytes>", buf.len()), "error": "line too long"}));
            return send(if photocraft {
                json!({"id": null, "ok": false, "error": format!("request exceeds {} bytes", profile.max_line)})
            } else {
                json!({"ok": false, "error": format!("request line longer than {} bytes; closing the connection", profile.max_line)})
            });
        }
        let Ok(text) = std::str::from_utf8(content) else {
            shared.log(conn, json!({"invalid": String::from_utf8_lossy(content).chars().take(200).collect::<String>(), "error": "not UTF-8"}));
            return send(if photocraft {
                json!({"id": null, "ok": false, "error": "request is not valid UTF-8"})
            } else {
                json!({"ok": false, "error": "request is not valid UTF-8; closing the connection"})
            });
        };
        if text.trim().is_empty() {
            continue;
        }
        let field = shared.config.request_field.as_str();
        let (id, method, params, token) = match classify(text, field) {
            Line::Request { id, method, params, token } => (id, method, params, token),
            Line::Bad(reason) => {
                shared.log(conn, json!({"invalid": text.chars().take(200).collect::<String>(), "error": reason}));
                if profile.bad_json_keeps_open {
                    send(json!({"id": null, "ok": false, "error": format!("bad JSON: {reason}")}))?;
                    continue;
                }
                return send(json!({"ok": false, "error": format!("{reason}; closing the connection")}));
            }
        };
        shared.log(
            conn,
            match &token {
                Some(token) => json!({"request": {"id": id, field: token, "method": method, "params": params}}),
                None => json!({"request": {"id": id, "method": method, "params": params}}),
            },
        );
        // FilmCraft checks every request before anything else and closes the connection.
        if let Some(expected) = &shared.config.request_token
            && token.as_deref() != Some(expected.as_str())
        {
            if shared.config.refusal_keeps_id {
                return send(json!({"id": id, "ok": false, "error": "unauthorized: missing or invalid control token", "state": "not-run"}));
            }
            return send(json!({"ok": false, "error": "control authentication failed; closing the connection"}));
        }
        if !authenticated {
            let given = params.get("token").and_then(Value::as_str).map(str::to_ascii_lowercase);
            if method == "auth" && given.is_some() && given.as_deref() == shared.config.token.as_deref() {
                authenticated = true;
                send(json!({"id": id, "ok": true, "result": {"authenticated": true}}))?;
                continue;
            }
            return send(json!({"id": id, "ok": false, "error": "authentication required"}));
        }
        // The `command.run` channel names its methods differently and has no quit method.
        let method = match (shared.config.command_run, method.as_str()) {
            (true, "command.run") => "engine.execute".to_owned(),
            (true, "command.list") => "engine.commands".to_owned(),
            (true, "engine.execute" | "engine.commands" | "app.quit" | "app.open" | "app.save" | "app.export") => format!("{method} "),
            _ => method,
        };
        // `FAKE_STARTING_MS`: the channel listens before the app is ready, and every request is
        // answered like this until it is (the apps' own words).
        if starting_for().is_some() {
            send(json!({"id": id, "ok": false, "error": format!("{} is still starting; send the request again", shared.app().display_name())}))?;
            continue;
        }
        let quit_command = matches!(method.as_str(), "engine.execute" | "ui.menu.invoke")
            && matches!(params.get("command").or_else(|| params.get("id")).and_then(Value::as_str), Some("app.quit" | "ui.quit"));
        if method == "app.quit" || quit_command {
            let asks = quit_command || profile.quit_method_asks;
            if asks && shared.doc().dirty {
                // A real app now shows its save dialog and waits for the user.
                shared.doc().ui_events.push(json!({"dialog": "saveChanges"}));
                send(json!({"id": id, "ok": true, "result": {"pending": "saveChanges"}}))?;
                continue;
            }
            send(json!({"id": id, "ok": true, "result": null}))?;
            std::process::exit(0);
        }
        let reply = match dispatch(shared, &method, &params) {
            Ok(result) => json!({"id": id, "ok": true, "result": result}),
            Err(error) => json!({"id": id, "ok": false, "error": error}),
        };
        send(reply)?;
    }
}

/// `FAKE_STARTING_MS=<ms>`: how much longer the app is "still starting", counted from when this
/// process first looked (its start). `None`: it is ready.
fn starting_for() -> Option<Duration> {
    static BEGAN: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    let began = *BEGAN.get_or_init(std::time::Instant::now);
    let whole = Duration::from_millis(std::env::var("FAKE_STARTING_MS").ok()?.trim().parse().ok()?);
    whole.checked_sub(began.elapsed()).filter(|left| !left.is_zero())
}

fn dispatch(shared: &Shared, method: &str, params: &Value) -> Result<Value, String> {
    match method {
        "auth" => Ok(json!({"authenticated": true})),
        "engine.commands" => {
            let filter = params.get("filter").and_then(Value::as_str).unwrap_or("");
            let enabled_only = params.get("enabledOnly").and_then(Value::as_bool).unwrap_or(false);
            Ok(Value::Array(
                shared
                    .commands
                    .iter()
                    .filter(|c| c["id"].as_str().is_some_and(|id| id.contains(filter)))
                    .filter(|c| !enabled_only || c["enabled"].as_bool().unwrap_or(false))
                    .cloned()
                    .collect(),
            ))
        }
        "engine.execute" | "ui.menu.invoke" | "command" => {
            let command = params.get("command").or_else(|| params.get("id")).and_then(Value::as_str).ok_or("missing `command`")?;
            // As VectorCraft answers a document command with nothing open.
            if no_document() && command.starts_with("document.") {
                return Err("no document open".into());
            }
            let command_params = params.get("params").cloned().unwrap_or_else(|| json!({}));
            // An export, a render, a bounce: work that takes time (`long.rs`).
            if super::long::handles(shared.app(), command) {
                let (content, result) =
                    if super::long::steers(command) { (Vec::new(), Value::Null) } else { perform(shared, command, &command_params, false)? };
                return super::long::run(shared.app(), command, &command_params, content, result);
            }
            let result = execute(shared, command, &command_params);
            if shared.config.profile.jobs && params.get("wait") == Some(&Value::Bool(false)) {
                let mut doc = shared.doc();
                let id = doc.jobs.len() as u64 + 1;
                let (state, result) = match result {
                    Ok(r) => ("done", r),
                    Err(e) => ("failed", Value::String(e)),
                };
                doc.jobs.push(json!({"id": id, "command": command, "state": state, "progress": 1.0, "result": result}));
                return Ok(json!({"job": id, "pending": true}));
            }
            result
        }
        "jobs.list" if shared.config.profile.jobs => Ok(json!({"jobs": shared.doc().jobs})),
        "ui.inspect" => Ok(inspect(shared)),
        "ui.screenshot" => screenshot(shared, params),
        "ui.click" | "ui.move" | "ui.key" | "ui.type" | "ui.text" => {
            shared.doc().ui_events.push(json!({"method": method, "params": params}));
            Ok(Value::Null)
        }
        "app.open" | "app.save" | "app.export" if has_method(shared.app(), method) => app_method(shared, method, params),
        other => Err(format!("unknown method `{}`", other.trim_end())),
    }
}

/// The document methods of the channel, for the apps that have them (`docs/APPS.md` ›
/// Common protocol: `app.open` / `app.save` in VectorCraft, PhotoCraft and DesignCraft;
/// `app.export` in VectorCraft and DesignCraft).
fn has_method(app: CraftApp, method: &str) -> bool {
    match method {
        "app.open" | "app.save" => matches!(app, CraftApp::VectorCraft | CraftApp::PhotoCraft | CraftApp::DesignCraft),
        "app.export" => matches!(app, CraftApp::VectorCraft | CraftApp::DesignCraft),
        _ => false,
    }
}

/// `app.open {path}` opens; `app.save {path?}` saves (with a path: Save As), `app.export {path}`
/// writes the file and the document keeps its path.
fn app_method(shared: &Shared, method: &str, params: &Value) -> Result<Value, String> {
    let path = params.get("path").and_then(Value::as_str).map(str::to_owned);
    let mut doc = shared.doc();
    let target = match (method, &path) {
        ("app.open", Some(p)) => {
            // PhotoCraft: one more tab, the active one from now on.
            if shared.app() == CraftApp::PhotoCraft {
                doc.tabs().open(Tab::of(Some(p), "Untitled"));
            }
            doc.path = Some(p.clone());
            doc.dirty = false;
            None
        }
        ("app.open", None) => return Err("missing `path`".into()),
        ("app.save", None) => Some(doc.path.clone().ok_or("pass `path`: the document was never saved")?),
        (_, Some(p)) => Some(p.clone()),
        (_, None) => return Err("missing `path`".into()),
    };
    if let Some(target) = &target {
        let bytes = if target.to_ascii_lowercase().ends_with(".png") {
            tiny_png(SCREENSHOT_SIZE.0, SCREENSHOT_SIZE.1, [0, 120, 255, 255])
        } else {
            format!("fake-craft {} {method}\n", shared.app()).into_bytes()
        };
        std::fs::write(target, bytes).map_err(|e| format!("cannot write {target}: {e}"))?;
        if method == "app.save" {
            doc.path = Some(target.clone());
            doc.dirty = false;
        }
    }
    doc.commands.push(json!({"method": method, "params": params}));
    Ok(json!({"method": method, "path": target.or(path)}))
}

/// Run a command from the fixture. Open/save/export-like commands (and SoundCraft's bounces, which
/// render the mix to a file) move or write the document; everything else just marks it changed.
fn execute(shared: &Shared, command: &str, params: &Value) -> Result<Value, String> {
    perform(shared, command, params, true).map(|(_, result)| result)
}

/// [`execute`]; with `write` false the file is not written: its content is given back with the
/// result, for work that writes it when it ends (`long.rs`).
fn perform(shared: &Shared, command: &str, params: &Value, write: bool) -> Result<(Vec<u8>, Value), String> {
    if !shared.commands.iter().any(|c| c["id"].as_str() == Some(command)) {
        return Err(format!("unknown command `{command}`"));
    }
    // EffectCraft names the file of a queued render `output`.
    let path = ["path", "output"].iter().find_map(|k| params.get(*k).and_then(Value::as_str)).map(str::to_owned);
    let lower = command.to_ascii_lowercase();
    let writes = ["save", "export", "render", "bounce"].iter().any(|w| lower.contains(w));
    let mut written = None;
    let mut content = Vec::new();
    if let (true, Some(path)) = (writes, &path) {
        content = if path.to_ascii_lowercase().ends_with(".png") {
            tiny_png(SCREENSHOT_SIZE.0, SCREENSHOT_SIZE.1, [0, 120, 255, 255])
        } else {
            format!("fake-craft {} {command}\n", shared.app()).into_bytes()
        };
        if write {
            std::fs::write(path, &content).map_err(|e| format!("cannot write {path}: {e}"))?;
        }
        written = Some(path.clone());
    }
    // A batch export (`folder` and `formats`, as VectorCraft's `document.exportForScreens`): one
    // file per row, `<name><suffix>.<format>`, and the list of them as the answer.
    let batch = if writes { batch_export(shared, command, params)? } else { None };
    let mut doc = shared.doc();
    doc.commands.push(json!({"command": command, "params": params}));
    // PhotoCraft's commands on a document named by its index: what they answer is added below.
    let tabs = if shared.app() == CraftApp::PhotoCraft { doc.tabs().command(command, params).transpose()? } else { None };
    if let Some(files) = batch {
        return Ok((content, json!({"command": command, "executed": doc.commands.len(), "files": files, "warnings": []})));
    }
    if lower.contains("save") && !lower.contains("copy") {
        if path.is_some() {
            doc.path = path.clone();
        }
        doc.dirty = false;
    } else if lower.contains("open") {
        doc.path = path.clone().or_else(|| doc.path.clone());
        doc.dirty = false;
    } else if lower.contains(".new") || lower.contains("close") {
        doc.path = None;
        doc.dirty = false;
    } else if !writes {
        doc.dirty = true;
    }
    let mut result = json!({"command": command, "executed": doc.commands.len()});
    if let (Some(obj), Some(p)) = (result.as_object_mut(), written.or(path)) {
        obj.insert("path".into(), Value::String(p));
    }
    if let (Some(obj), Some(Value::Object(more))) = (result.as_object_mut(), tabs) {
        obj.extend(more);
    }
    Ok((content, result))
}

/// The files of a batch export: `params.folder` and `params.formats` (rows of `format`, `scale`,
/// `suffix`), each written as `<name><suffix>.<format>` (`name` from the params, else
/// `Artboard-1`; without a suffix a scale other than 1 gives `@<n>x`). `None` when the params are
/// not a batch export's.
fn batch_export(shared: &Shared, command: &str, params: &Value) -> Result<Option<Vec<String>>, String> {
    let (Some(folder), Some(rows)) = (params.get("folder").and_then(Value::as_str), params.get("formats").and_then(Value::as_array)) else {
        return Ok(None);
    };
    let name = params.get("name").and_then(Value::as_str).unwrap_or("Artboard-1");
    let mut files = Vec::new();
    for row in rows {
        let format = row.get("format").and_then(Value::as_str).ok_or("a row of `formats` has no `format`")?;
        let suffix = match (row.get("suffix").and_then(Value::as_str), row.get("scale").and_then(Value::as_f64)) {
            (Some(suffix), _) => suffix.to_owned(),
            (None, Some(scale)) if (scale - 1.0).abs() > f64::EPSILON => format!("@{scale}x"),
            _ => String::new(),
        };
        let path = PathBuf::from(folder).join(format!("{name}{suffix}.{format}"));
        let bytes = if format == "png" {
            tiny_png(SCREENSHOT_SIZE.0, SCREENSHOT_SIZE.1, [0, 120, 255, 255])
        } else {
            format!("fake-craft {} {command}\n", shared.app()).into_bytes()
        };
        std::fs::write(&path, bytes).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
        files.push(path.display().to_string());
    }
    Ok(Some(files))
}

/// `FAKE_NO_DOCUMENT`: the app has no document open (`documents` is empty, `document.*`
/// commands fail).
fn no_document() -> bool {
    std::env::var_os("FAKE_NO_DOCUMENT").is_some_and(|v| !v.is_empty())
}

fn inspect(shared: &Shared) -> Value {
    let mut doc = shared.doc();
    let session = (shared.app() == CraftApp::PhotoCraft).then(|| doc.tabs().inspect());
    let title = doc
        .path
        .as_deref()
        .and_then(|p| std::path::Path::new(p).file_name())
        .map_or_else(|| "Untitled".to_owned(), |n| n.to_string_lossy().into_owned());
    let mut reply = json!({
        "app": shared.app(),
        "version": shared.config.version,
        "fake": true,
        "pid": std::process::id(),
        "args": shared.config.args,
        "documents": if no_document() { json!([]) } else { json!([{"title": title, "dirty": doc.dirty, "path": doc.path}]) },
        "activeDocument": 0,
        "document": {"path": doc.path, "dirty": doc.dirty, "commands": doc.commands},
        "uiEvents": doc.ui_events,
        "screenshots": doc.screenshots,
    });
    if let (Some(obj), Some(session)) = (reply.as_object_mut(), session) {
        obj.insert("session".into(), session);
    }
    reply
}

/// `FAKE_SCREENSHOT_SIZE=<width>x<height>`: the size of `ui.screenshot` PNGs instead of
/// [`SCREENSHOT_SIZE`] (a Retina window is 3024x1694; the PNG is stored uncompressed).
fn screenshot_size() -> (u32, u32) {
    std::env::var("FAKE_SCREENSHOT_SIZE")
        .ok()
        .and_then(|v| v.split_once('x').and_then(|(w, h)| Some((w.trim().parse().ok()?, h.trim().parse().ok()?))))
        .unwrap_or(SCREENSHOT_SIZE)
}

/// A small PNG: written to `path`, or returned as base64 without one.
fn screenshot(shared: &Shared, params: &Value) -> Result<Value, String> {
    let (w, h) = screenshot_size();
    let png = tiny_png(w, h, [40, 40, 40, 255]);
    shared.doc().screenshots += 1;
    if shared.config.command_run {
        return Ok(json!({"width": w, "height": h, "png": base64(&png)}));
    }
    match params.get("path").and_then(Value::as_str) {
        Some(path) => {
            std::fs::write(path, &png).map_err(|e| format!("cannot write {path}: {e}"))?;
            Ok(json!({"path": path, "width": w, "height": h}))
        }
        None => Ok(json!({"base64": base64(&png), "mime": "image/png", "width": w, "height": h})),
    }
}

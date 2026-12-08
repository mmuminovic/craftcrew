//! Transfers between apps without AI (`craftcrew transfer`, the daemon's `transfer`, the hub's
//! `transfer` tool): the active document of one app exported into `~/CraftCrew/exchange/` (or a
//! file, e.g. one a task made, copied there), then placed into the other app's active document or
//! opened there as a new one, through the apps' adapters (`craftcrew_craft::adapters`).
//!
//! - The file is named after the source document, `<document>-<time>.<format>` (UTC
//!   `YYYYMMDD-HHMMSS`; `-2`, `-3`, … when taken), so a transfer never writes over another file.
//!   Given a `name`, that one is used, and writing over an existing file is risky
//!   ([`crate::policy::Policy::overwrite`]).
//! - Every request goes through the task's permission policy, as an agent's would, and is
//!   recorded as an event of the task; at the end, a screenshot of the destination.
//! - What an app (or its installed version) cannot do is [`TransferError::Unsupported`]: the
//!   transfer then goes to an agent, told what to do by [`agent_prompt`].
//! - Files in `exchange/` are never deleted here; `craftcrew exchange clean` does that ([`stale_files`]).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use craftcrew_craft::adapters::{Call, Docs, Plan, adapter, check};
use craftcrew_proto::ipc::{OpenDocument, TransferOptions, TransferRequest};
use craftcrew_proto::{AgentEvent, CommandKind, CraftApp, TransferAs};
use serde_json::{Value, json};

use crate::hub::{Hub, HubBackend, reserve_numbered, short};
use crate::policy::Classification;

/// How long an export may take to show up on disk once the app answered (VectorCraft writes in
/// the background). A long export or render of the video and audio apps is over by then: it is
/// followed as a job before the answer comes ([`HubBackend::call`]), however long it takes.
pub const EXPORT_WAIT: Duration = Duration::from_secs(120);

/// Why a transfer did not happen.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TransferError {
    /// An app cannot do a step without AI: an agent can.
    #[error("transfer without AI is not supported: {0}")]
    Unsupported(String),
    #[error("{0}")]
    Failed(String),
}

/// A finished transfer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transferred {
    /// In `exchange/`.
    pub file: PathBuf,
    /// The source document's name, as the app said it.
    pub document: String,
    /// The destination after it, in the task's `screenshots/`.
    pub screenshot: Option<PathBuf>,
}

impl Transferred {
    /// For people.
    pub fn summary_text(&self, t: &TransferRequest) -> String {
        let done = match t.as_ {
            TransferAs::Place => "placed into the active document",
            TransferAs::Open => "opened as a new document",
        };
        let mut text = match t.from {
            Some(from) => format!(
                "{} → {}: \"{}\" exported as {} and {done} ({}).",
                from.display_name(),
                t.to.display_name(),
                self.document,
                format_name(&t.format),
                self.file.display()
            ),
            None => {
                format!("File \"{}\" → {}: copied to the exchange folder and {done} ({}).", self.document, t.to.display_name(), self.file.display())
            }
        };
        if let Some(shot) = &self.screenshot {
            text.push_str(&format!(" Screenshot: {}", shot.display()));
        }
        text
    }
}

/// The active document's name in a `ui.inspect` reply: PhotoCraft's `document.name`, or the
/// title of `documents[activeDocument]` (VectorCraft, DesignCraft, …).
pub fn document_name(inspect: &Value) -> Option<String> {
    let text = |v: Option<&Value>| v.and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned);
    let doc = inspect.get("document");
    let active = inspect.get("activeDocument").and_then(Value::as_u64).and_then(|i| usize::try_from(i).ok()).unwrap_or(0);
    let listed = inspect.get("documents").and_then(|d| d.get(active));
    text(doc.and_then(|d| d.get("name")))
        .or_else(|| text(doc.and_then(|d| d.get("title"))))
        .or_else(|| text(listed.and_then(|d| d.get("title"))))
        .or_else(|| text(listed.and_then(|d| d.get("name"))))
}

/// `name` as a file name stem: without its extension and without the time of an earlier transfer
/// (`Sunset-20261012-195724` is `Sunset`), letters and digits kept (any script), everything
/// else a single `-`, at most 60 characters; `fallback` when nothing is left.
pub fn file_stem(name: &str, fallback: &str) -> String {
    let name = name.trim();
    let base = Path::new(name).file_stem().and_then(|s| s.to_str()).filter(|s| !s.is_empty()).unwrap_or(name);
    let mut out = String::new();
    for c in base.chars() {
        if c.is_alphanumeric() || c == '_' {
            out.push(c);
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    let out = without_stamp(out.trim_matches('-'));
    let out: String = out.chars().take(60).collect();
    let out = out.trim_end_matches('-').to_owned();
    if out.is_empty() { fallback.to_owned() } else { out }
}

/// `stem` without a trailing `-YYYYMMDD-HHMMSS` (and its `-N`), as transfers name files.
fn without_stamp(stem: &str) -> &str {
    let digits = |s: &str, n: usize| s.len() == n && s.bytes().all(|b| b.is_ascii_digit());
    let mut parts: Vec<&str> = stem.split('-').collect();
    // `-2`, `-3`, … after the time.
    if parts.len() > 3 && parts.last().is_some_and(|p| !p.is_empty() && p.len() < 4 && p.bytes().all(|b| b.is_ascii_digit())) {
        parts.pop();
    }
    let n = parts.len();
    match (n.checked_sub(2).and_then(|i| parts.get(i)), parts.last()) {
        (Some(day), Some(time)) if n > 2 && digits(day, 8) && digits(time, 6) => {
            let keep: usize = parts.iter().take(n - 2).map(|p| p.len() + 1).sum::<usize>().saturating_sub(1);
            stem.get(..keep).unwrap_or(stem)
        }
        _ => stem,
    }
}

/// The format as the adapters name it: lowercase, without a leading dot.
pub fn format_name(format: &str) -> String {
    format.trim().trim_start_matches('.').to_ascii_lowercase()
}

/// The apps a transfer works in: the source (if an app) and the destination.
pub fn apps(t: &TransferRequest) -> Vec<CraftApp> {
    match t.from {
        Some(from) if from != t.to => vec![from, t.to],
        _ => vec![t.to],
    }
}

/// Where it comes from, for people: `PhotoCraft` or `file logo.svg`.
pub fn source_text(t: &TransferRequest) -> String {
    match (t.from, &t.file) {
        (Some(from), _) => from.display_name().to_owned(),
        (None, Some(file)) => format!("file {}", Path::new(file).file_name().and_then(|n| n.to_str()).unwrap_or(file)),
        (None, None) => "?".to_owned(),
    }
}

/// The request makes sense: an app or a file to start from (an existing one), and a format.
pub fn validate(t: &TransferRequest) -> Result<(), String> {
    match (t.from, &t.file) {
        (Some(_), Some(_)) => Err("a transfer starts from an app or from a file, not both".into()),
        (None, None) => Err("a transfer needs a source: an app or a file".into()),
        (None, Some(file)) => {
            let path = Path::new(file);
            if !path.is_absolute() || !path.is_file() {
                return Err(format!("{file}: not an existing file"));
            }
            if file_format(t).is_empty() {
                return Err(format!("{file}: the file has no extension, so the format is unknown"));
            }
            Ok(())
        }
        (Some(_), None) if format_name(&t.format).is_empty() => Err("a transfer needs a format (png, svg, pdf, …)".into()),
        (Some(_), None) => Ok(()),
    }
}

/// The format of what is moved: the one asked for, or the file's extension.
fn file_format(t: &TransferRequest) -> String {
    match &t.file {
        Some(file) if t.from.is_none() => format_name(Path::new(file).extension().and_then(|e| e.to_str()).unwrap_or_default()),
        _ => format_name(&t.format),
    }
}

/// Can both steps be done without AI, by the versions with these commands (`from_commands` is
/// not looked at for a file)? `Err` says why not.
pub fn supported(t: &TransferRequest, from_commands: &BTreeSet<String>, to_commands: &BTreeSet<String>) -> Result<(), String> {
    let file = match t.from {
        Some(from) => {
            let export = check(from, adapter(from).export(Path::new("/exchange/primer"), &format_name(&t.format)), from_commands);
            match export.target() {
                Some(file) => file,
                None => return Err(unsupported_text(&export).unwrap_or_else(|| format!("{} does not say where it exports", from.display_name()))),
            }
        }
        None => PathBuf::from(format!("/exchange/primer.{}", file_format(t))),
    };
    let import = check(t.to, adapter(t.to).plan(operation(t.as_), &file, ""), to_commands);
    match unsupported_text(&import) {
        Some(why) => Err(why),
        None => Ok(()),
    }
}

/// The open documents in a `ui.inspect` reply: PhotoCraft's `session.documents` (with `active`),
/// or `documents` with `activeDocument` (VectorCraft, DesignCraft, …).
pub fn documents(inspect: &Value) -> Vec<OpenDocument> {
    let (list, active) = match inspect.get("session").and_then(|s| s.get("documents")).and_then(Value::as_array) {
        Some(list) => (list, inspect.get("session").and_then(|s| s.get("active"))),
        None => match inspect.get("documents").and_then(Value::as_array) {
            Some(list) => (list, inspect.get("activeDocument")),
            None => return Vec::new(),
        },
    };
    let active = active.and_then(Value::as_u64);
    list.iter()
        .enumerate()
        .filter_map(|(i, d)| {
            let title = ["title", "name"].iter().find_map(|k| d.get(*k).and_then(Value::as_str)).map(str::trim).filter(|t| !t.is_empty())?;
            let size = match (d.get("width").and_then(Value::as_f64), d.get("height").and_then(Value::as_f64)) {
                (Some(w), Some(h)) => Some(format!("{} × {}", w.round(), h.round())),
                _ => None,
            };
            Some(OpenDocument {
                title: title.to_owned(),
                active: active.is_some_and(|a| a == i as u64),
                dirty: d.get("dirty").and_then(Value::as_bool).unwrap_or(false),
                size,
            })
        })
        .collect()
}

/// What a transfer can do with `app` without AI: the formats it exports and whether it places
/// and opens, checked against `commands` (its installed version's) when known.
pub fn options(app: CraftApp, commands: Option<&BTreeSet<String>>) -> TransferOptions {
    let a = adapter(app);
    let place = Path::new("/exchange/primer");
    let checked = |plan: Plan| match commands {
        Some(ids) => check(app, plan, ids),
        // Without the version's list only the documented methods are checked.
        None => match check(app, plan.clone(), &command_ids(&plan)) {
            Plan::Unsupported(why) => Plan::Unsupported(why),
            Plan::Calls(_) => plan,
        },
    };
    let formats = a.export_formats().iter().filter(|f| checked(a.export(place, f)).is_supported()).map(|f| (*f).to_owned()).collect();
    let file = Path::new("/exchange/primer.png");
    TransferOptions {
        app,
        documents: Vec::new(),
        documents_note: None,
        formats,
        place_unsupported: unsupported_text(&checked(a.import_or_place(file))),
        open_unsupported: unsupported_text(&checked(a.open(file))),
        checked: commands.is_some(),
    }
}

/// The engine command ids of `plan` (as if the version had them all).
fn command_ids(plan: &Plan) -> BTreeSet<String> {
    match plan {
        Plan::Calls(calls) => calls.iter().filter_map(|c| c.command_id().map(str::to_owned)).collect(),
        Plan::Unsupported(_) => BTreeSet::new(),
    }
}

fn unsupported_text(plan: &Plan) -> Option<String> {
    match plan {
        Plan::Unsupported(why) => Some(why.clone()),
        Plan::Calls(_) => None,
    }
}

fn operation(as_: TransferAs) -> craftcrew_craft::adapters::Operation {
    match as_ {
        TransferAs::Place => craftcrew_craft::adapters::Operation::ImportOrPlace,
        TransferAs::Open => craftcrew_craft::adapters::Operation::Open,
    }
}

/// The export of `from` into `dir` under `<stem>-<stamp>` (`-2`, `-3`, … while the file it
/// would write exists): the plan and its file.
pub fn unique_export(
    dir: &Path,
    stem: &str,
    stamp: &str,
    from: CraftApp,
    format: &str,
    commands: &BTreeSet<String>,
) -> Result<(PathBuf, Plan), TransferError> {
    for n in 1..1000 {
        let base = if n == 1 { format!("{stem}-{stamp}") } else { format!("{stem}-{stamp}-{n}") };
        let plan = check(from, adapter(from).export(&dir.join(base), format), commands);
        if let Some(why) = unsupported_text(&plan) {
            return Err(TransferError::Unsupported(why));
        }
        let Some(file) = plan.target() else {
            return Err(TransferError::Failed(format!("{} does not say where it exports", from.display_name())));
        };
        if !file.exists() {
            return Ok((file, plan));
        }
    }
    Err(TransferError::Failed(format!("{}: no free name for {stem}-{stamp}", dir.display())))
}

/// What an agent is told when it does the transfer ("One agent for all"); `why`:
/// what could not be done without it.
pub fn agent_prompt(t: &TransferRequest, exchange: &Path, why: Option<&str>) -> String {
    let to = t.to.display_name();
    let what = match t.as_ {
        TransferAs::Place => format!("place it into the active document of {to}"),
        TransferAs::Open => format!("open it in {to} as a new document"),
    };
    let (Some(from), None) = (t.from, &t.file) else {
        let file = t.file.as_deref().unwrap_or("?");
        let mut prompt = format!(
            "Transfer the file {file} to {to}.\n\n\
             1. Copy it into the folder {exchange} (a new name if it is taken; do not delete or write over existing files).\n\
             2. Then {what}.\n\
             3. Check the result with a screenshot of {to} (app_screenshot).\n\n\
             At the end write a short summary with the file's path.",
            exchange = exchange.display()
        );
        if let Some(why) = why {
            prompt.push_str(&format!("\n\nCraftCrew cannot do this without an agent: {why}."));
        }
        return prompt;
    };
    let from = from.display_name();
    let format = format_name(&t.format);
    let name = t.name.as_deref().map_or_else(
        || format!("`<document name>-<time>.{format}`, as a new file"),
        |n| format!("`{}` (if that file already exists, saving over it needs approval)", file_stem(n, "transfer")),
    );
    let mut prompt = format!(
        "Transfer the active document from {from} to {to}.\n\n\
         1. Export the active document of {from} as {format} into the folder {exchange}, named {name}. Do not delete files in that folder or write over existing ones.\n\
         2. Then {what}.\n\
         3. Check the result with screenshots of both apps (app_screenshot): the file is exported and shows in {to}.\n\n\
         The `transfer` tool does this in one step; if it cannot, do the steps with the apps' commands (app_commands, app_execute). \
         At the end write a short summary with the file's path.",
        exchange = exchange.display()
    );
    if let Some(why) = why {
        prompt.push_str(&format!("\n\nCraftCrew cannot do this without an agent: {why}."));
    }
    prompt
}

/// Carry out `t` for the hub's task: both apps made ready, the export, the file, the import or
/// open, a screenshot of the destination. Every request is decided by the policy and recorded.
pub fn run(hub: &Hub, backend: &mut dyn HubBackend, t: &TransferRequest) -> Result<Transferred, TransferError> {
    use TransferError::{Failed, Unsupported};
    validate(t).map_err(Failed)?;
    for app in apps(t) {
        hub.ready(backend, app).map_err(Failed)?;
    }
    let mut ids = |app: Option<CraftApp>| -> Result<BTreeSet<String>, TransferError> {
        let Some(app) = app else { return Ok(BTreeSet::new()) };
        let list = backend.commands(app, None).map_err(Failed)?;
        Ok(list.commands.into_iter().map(|c| c.id).collect())
    };
    let (from_ids, to_ids) = (ids(t.from)?, ids(Some(t.to))?);
    // Nothing is done when a step cannot be.
    supported(t, &from_ids, &to_ids).map_err(Unsupported)?;
    let dir = hub.task().exchange.clone();
    std::fs::create_dir_all(&dir).map_err(|e| Failed(format!("{}: {e}", dir.display())))?;
    let (file, document) = match (t.from, &t.file) {
        (Some(from), _) => export(hub, backend, t, from, &from_ids, &dir)?,
        (None, Some(source)) => {
            let source = Path::new(source);
            let name = source.file_name().and_then(|n| n.to_str()).unwrap_or_default().to_owned();
            let stem = file_stem(t.name.as_deref().unwrap_or(&name), "file");
            (copy_in(source, &dir, &stem, &crate::time::utc_stamp(crate::db::now_ms()), &file_format(t)).map_err(Failed)?, name)
        }
        (None, None) => return Err(Failed("a transfer needs a source: an app or a file".into())),
    };
    backend.event(AgentEvent::FileWritten { path: file.display().to_string() });

    let import = check(t.to, adapter(t.to).plan(operation(t.as_), &file, ""), &to_ids);
    run_plan(hub, backend, t.to, &import)?;

    let screenshot = match destination_shot(hub, backend, t.to) {
        Ok(path) => Some(path),
        Err(e) => {
            backend.event(AgentEvent::Text { text: format!("No screenshot of the destination was taken: {e}") });
            None
        }
    };
    Ok(Transferred { file, document, screenshot })
}

/// `source` copied into `dir` as `<stem>-<stamp>.<ext>` (`-2`, `-3`, … when taken), never over
/// another file.
pub fn copy_in(source: &Path, dir: &Path, stem: &str, stamp: &str, ext: &str) -> Result<PathBuf, String> {
    for n in 1..1000 {
        let name = if n == 1 { format!("{stem}-{stamp}.{ext}") } else { format!("{stem}-{stamp}-{n}.{ext}") };
        let target = dir.join(name);
        // Made first, so two transfers in the same second never take the same name.
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&target) {
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("{}: {e}", target.display())),
        }
        return match std::fs::copy(source, &target) {
            Ok(_) => Ok(target),
            Err(e) => {
                let _ = std::fs::remove_file(&target);
                Err(format!("{} → {}: {e}", source.display(), target.display()))
            }
        };
    }
    Err(format!("{}: no free name for {stem}-{stamp}", dir.display()))
}

/// The active document of `from` exported into `dir`: the file and the document's name.
fn export(
    hub: &Hub,
    backend: &mut dyn HubBackend,
    t: &TransferRequest,
    from: CraftApp,
    from_ids: &BTreeSet<String>,
    dir: &Path,
) -> Result<(PathBuf, String), TransferError> {
    use TransferError::Failed;
    let format = format_name(&t.format);
    let document = match &t.name {
        Some(name) => name.clone(),
        None => {
            let inspect = request(hub, backend, from, Call::Method { name: "ui.inspect", params: json!({}) }, Some(&read()))?;
            document_name(&inspect).unwrap_or_else(|| from.display_name().to_owned())
        }
    };
    let stem = file_stem(&document, from.as_str());
    let (file, export) = match &t.name {
        None => unique_export(dir, &stem, &crate::time::utc_stamp(crate::db::now_ms()), from, &format, from_ids)?,
        Some(_) => {
            let plan = check(from, adapter(from).export(&dir.join(&stem), &format), from_ids);
            let file = plan.target().ok_or_else(|| Failed(format!("{} does not say where it exports", from.display_name())))?;
            if file.exists() {
                let decision = hub.policy().overwrite(backend.mode(from), from, &file);
                hub.settle(backend, from, "transfer", &json!({"path": file}), decision).map_err(Failed)?;
            }
            (file, plan)
        }
    };
    run_plan(hub, backend, from, &export)?;
    wait_for_file(&file, EXPORT_WAIT).map_err(Failed)?;
    Ok((file, document))
}

fn read() -> Classification {
    Classification { kind: CommandKind::Read, risk: None, note: None }
}

/// Every request of `plan` on `app`, in order. A plan that works with two documents reads their
/// indexes on the way ([`Call::Documents`]) and names them in the requests after.
fn run_plan(hub: &Hub, backend: &mut dyn HubBackend, app: CraftApp, plan: &Plan) -> Result<(), TransferError> {
    let calls = match plan {
        Plan::Calls(calls) => calls,
        Plan::Unsupported(why) => return Err(TransferError::Unsupported(why.clone())),
    };
    let mut docs = Docs::default();
    for call in calls {
        let class = match call {
            Call::Command { id, .. } | Call::Optional { id, .. } => hub.classification(backend, app, id),
            // The plan's own document, opened from a file and unchanged: closing it loses nothing.
            Call::Own { .. } => Some(Classification { kind: CommandKind::Modify, risk: None, note: None }),
            Call::Documents { .. } => Some(read()),
            Call::Method { .. } => None,
        };
        let (_, params) = call.request_with(&docs).map_err(TransferError::Failed)?;
        let filled = match call {
            Call::Method { name, .. } => Call::Method { name, params },
            Call::Documents { .. } => call.clone(),
            Call::Command { id, .. } | Call::Own { id, .. } | Call::Optional { id, .. } => {
                Call::Command { id, params: params.get("params").cloned().unwrap_or_else(|| json!({})) }
            }
        };
        let reply = request(hub, backend, app, filled, class.as_ref())?;
        if let Call::Documents { keep, file } = call {
            docs.keep(app, *keep, file.as_deref(), &reply).map_err(TransferError::Failed)?;
        }
    }
    Ok(())
}

/// One request: decided, sent, recorded as `app_execute` / `app_call` (as the hub's own tools).
fn request(hub: &Hub, backend: &mut dyn HubBackend, app: CraftApp, call: Call, class: Option<&Classification>) -> Result<Value, TransferError> {
    let (method, params) = call.request();
    let (tool, input) = match &call {
        Call::Command { id, params } | Call::Own { id, params } | Call::Optional { id, params } => {
            ("app_execute", json!({"app": app, "command": id, "params": params}))
        }
        Call::Method { name, params } => ("app_call", json!({"app": app, "method": name, "params": params})),
        Call::Documents { .. } => ("app_inspect", json!({"app": app})),
    };
    backend.event(AgentEvent::ToolCall { name: tool.to_owned(), input });
    let result = hub.allowed(backend, app, method, &params, class).and_then(|read_only| backend.call(app, method, params, read_only));
    let summary = match &result {
        Ok(v) => short(&v.to_string()),
        Err(e) => short(e),
    };
    backend.event(AgentEvent::ToolResult { name: Some(tool.to_owned()), ok: result.is_ok(), summary });
    result.map_err(|e| TransferError::Failed(format!("{} `{method}`: {e}", app.display_name())))
}

/// A screenshot of `app` into the task's `screenshots/`, decided and recorded.
fn destination_shot(hub: &Hub, backend: &mut dyn HubBackend, app: CraftApp) -> Result<PathBuf, String> {
    let out = reserve_numbered(&hub.task().workdir.join("screenshots"), app)?;
    let params = json!({"path": out});
    let shot = hub.allowed(backend, app, "ui.screenshot", &params, None).and_then(|_| backend.screenshot(app, &out));
    let reply = match shot {
        Ok(v) => v,
        Err(e) => {
            let _ = std::fs::remove_file(&out);
            return Err(e);
        }
    };
    let path = reply.get("path").and_then(Value::as_str).map_or_else(|| out.clone(), PathBuf::from);
    backend.event(AgentEvent::Screenshot { app, path: path.display().to_string() });
    Ok(path)
}

/// Wait until `path` exists, is not empty and stopped growing (a background export), at most
/// `limit`.
pub fn wait_for_file(path: &Path, limit: Duration) -> Result<(), String> {
    let started = Instant::now();
    let mut last = None;
    loop {
        let size = std::fs::metadata(path).ok().filter(|m| m.is_file()).map(|m| m.len()).filter(|n| *n > 0);
        if size.is_some() && size == last {
            return Ok(());
        }
        if started.elapsed() > limit {
            return Err(match size {
                Some(_) => format!("{} is still being written after {} s", path.display(), limit.as_secs()),
                None => format!("the export did not create {} within {} s", path.display(), limit.as_secs()),
            });
        }
        last = size;
        std::thread::sleep(Duration::from_millis(if size.is_some() { 150 } else { 100 }));
    }
}

/// The files in `dir` (not in its folders) last changed more than `older_than` before `now`,
/// oldest first, with their sizes: what `craftcrew exchange clean` deletes.
pub fn stale_files(dir: &Path, older_than: Duration, now: SystemTime) -> Result<Vec<(PathBuf, u64)>, String> {
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("{}: {e}", dir.display())),
    };
    let mut files = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| format!("{}: {e}", dir.display()))?;
        let Ok(meta) = entry.metadata() else { continue };
        if !meta.is_file() {
            continue;
        }
        let Ok(modified) = meta.modified() else { continue };
        if now.duration_since(modified).is_ok_and(|age| age > older_than) {
            files.push((modified, entry.path(), meta.len()));
        }
    }
    files.sort();
    Ok(files.into_iter().map(|(_, path, len)| (path, len)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(list: &[&str]) -> BTreeSet<String> {
        list.iter().map(|s| (*s).to_owned()).collect()
    }

    fn request(from: CraftApp, to: CraftApp, format: &str, as_: TransferAs) -> TransferRequest {
        TransferRequest { from: Some(from), file: None, to, format: format.into(), as_, name: None, with_agent: false, agent: None, permission: None }
    }

    fn from_file(file: &Path, to: CraftApp, as_: TransferAs) -> TransferRequest {
        TransferRequest { from: None, file: Some(file.display().to_string()), format: String::new(), ..request(to, to, "", as_) }
    }

    #[test]
    fn a_file_as_the_source() {
        let tmp = tempfile::tempdir().unwrap();
        let logo = tmp.path().join("logo.svg");
        std::fs::write(&logo, "<svg/>").unwrap();
        let t = from_file(&logo, CraftApp::PhotoCraft, TransferAs::Open);
        assert_eq!((validate(&t), apps(&t), source_text(&t)), (Ok(()), vec![CraftApp::PhotoCraft], "file logo.svg".to_owned()));
        assert_eq!(supported(&t, &ids(&[]), &ids(&[])), Ok(()));
        // Placed into PhotoCraft by opening, copying over and closing, where its version can.
        let place = from_file(&logo, CraftApp::PhotoCraft, TransferAs::Place);
        assert_eq!(supported(&place, &ids(&[]), &ids(&["layer.copyToDocument", "file.close"])), Ok(()));
        assert!(supported(&place, &ids(&[]), &ids(&["file.close"])).unwrap_err().contains("no command `layer.copyToDocument`"));
        assert!(
            validate(&from_file(&tmp.path().join("missing.png"), CraftApp::VectorCraft, TransferAs::Open)).unwrap_err().contains("not an existing")
        );
        let both = TransferRequest { from: Some(CraftApp::VectorCraft), ..t.clone() };
        assert!(validate(&both).is_err());
        let prompt = agent_prompt(&t, Path::new("/w/exchange"), None);
        assert!(prompt.starts_with(&format!("Transfer the file {} to PhotoCraft.", logo.display())), "{prompt}");

        // Copied in, never over another file.
        let dir = tmp.path().join("exchange");
        std::fs::create_dir(&dir).unwrap();
        let first = copy_in(&logo, &dir, "logo", "20261012-210000", "svg").unwrap();
        let second = copy_in(&logo, &dir, "logo", "20261012-210000", "svg").unwrap();
        assert_eq!(
            (first.file_name().unwrap(), second.file_name().unwrap()),
            ("logo-20261012-210000.svg".as_ref(), "logo-20261012-210000-2.svg".as_ref())
        );
        assert_eq!(std::fs::read_to_string(second).unwrap(), "<svg/>");
    }

    #[test]
    fn open_documents_and_options() {
        let pc = json!({"session": {"active": 1, "documents": [{"name": "concert.jpg", "width": 1200, "height": 800, "dirty": false}, {"name": "portrait.psd", "width": 600.0, "height": 900.0, "dirty": true}]}});
        let docs = documents(&pc);
        assert_eq!(
            docs.iter().map(|d| (d.title.as_str(), d.active, d.dirty)).collect::<Vec<_>>(),
            [("concert.jpg", false, false), ("portrait.psd", true, true)]
        );
        assert_eq!(docs[0].size.as_deref(), Some("1200 × 800"));
        let vc = json!({"documents": [{"title": "poster.svg", "dirty": false}], "activeDocument": 0});
        assert_eq!(documents(&vc)[0].title, "poster.svg");
        assert!(documents(&vc)[0].active);
        assert!(documents(&json!({})).is_empty());

        // PhotoCraft: every export by a method, so no version list is needed; placing needs two
        // commands of its version.
        let o = options(CraftApp::PhotoCraft, None);
        assert!(o.place_unsupported.is_none() && o.open_unsupported.is_none() && !o.checked);
        assert!(o.formats.contains(&"png".to_owned()) && o.formats.contains(&"psd".to_owned()));
        let old = options(CraftApp::PhotoCraft, Some(&ids(&["file.close"])));
        assert!(old.checked && old.place_unsupported.unwrap().contains("layer.copyToDocument") && old.open_unsupported.is_none());
        assert!(options(CraftApp::PhotoCraft, Some(&ids(&["file.close", "layer.copyToDocument"]))).place_unsupported.is_none());
        // VectorCraft, a version without `file.place` and `document.export`.
        let old = options(CraftApp::VectorCraft, Some(&ids(&["document.open"])));
        assert!(old.checked && old.place_unsupported.unwrap().contains("file.place"));
        assert!(old.formats.is_empty() && old.open_unsupported.is_none());
        let full = options(CraftApp::VectorCraft, Some(&ids(&["document.open", "document.export", "file.place"])));
        assert_eq!(full.formats.first().map(String::as_str), Some("svg"));
    }

    #[test]
    fn names_of_documents_and_files() {
        assert_eq!(document_name(&json!({"document": {"name": "Portrait"}})), Some("Portrait".into()));
        assert_eq!(document_name(&json!({"documents": [{"title": "a.svg"}, {"title": "logo.svg"}], "activeDocument": 1})), Some("logo.svg".into()));
        assert_eq!(document_name(&json!({"document": null, "documents": []})), None);
        assert_eq!(file_stem("logo.svg", "x"), "logo");
        assert_eq!(file_stem("My portrait (2).pcraft", "x"), "My-portrait-2");
        assert_eq!(file_stem("Šljiva ćup", "x"), "Šljiva-ćup");
        assert_eq!(file_stem("../../etc/passwd", "x"), "passwd");
        assert_eq!(file_stem("…", "photocraft"), "photocraft");
        // A document from an earlier transfer keeps its own name.
        assert_eq!(file_stem("Sunset-20261012-195724.png", "x"), "Sunset");
        assert_eq!(file_stem("Sunset-20261012-195724-2", "x"), "Sunset");
        assert_eq!(file_stem("My-poster-20261012-195724", "x"), "My-poster");
        assert_eq!(file_stem("20261012-195724", "vectorcraft"), "20261012-195724");
        assert_eq!(file_stem("plan-2026-10", "x"), "plan-2026-10");
        assert_eq!(file_stem(&"a".repeat(100), "x").len(), 60);
        assert_eq!(format_name(" .PNG "), "png");
    }

    #[test]
    fn names_never_collide() {
        let tmp = tempfile::tempdir().unwrap();
        let cmds = ids(&[]);
        let (first, _) = unique_export(tmp.path(), "photo", "20261012-203400", CraftApp::PhotoCraft, "png", &cmds).unwrap();
        assert_eq!(first, tmp.path().join("photo-20261012-203400.png"));
        std::fs::write(&first, "x").unwrap();
        let (second, plan) = unique_export(tmp.path(), "photo", "20261012-203400", CraftApp::PhotoCraft, "png", &cmds).unwrap();
        assert_eq!(second, tmp.path().join("photo-20261012-203400-2.png"));
        assert_eq!(plan.target(), Some(second));
        assert!(matches!(
            unique_export(tmp.path(), "photo", "s", CraftApp::PhotoCraft, "mp4", &cmds),
            Err(TransferError::Unsupported(why)) if why.contains("mp4")
        ));
    }

    #[test]
    fn what_can_be_done_without_ai() {
        let vc = ids(&["document.export", "file.place", "document.open"]);
        let pc = ids(&[]);
        assert_eq!(supported(&request(CraftApp::PhotoCraft, CraftApp::VectorCraft, "png", TransferAs::Place), &pc, &vc), Ok(()));
        assert_eq!(supported(&request(CraftApp::PhotoCraft, CraftApp::VectorCraft, "png", TransferAs::Open), &pc, &vc), Ok(()));
        // PhotoCraft's automation refuses the Place commands: a version without the command that
        // copies layers between documents cannot place, one with it can.
        let why = supported(&request(CraftApp::VectorCraft, CraftApp::PhotoCraft, "png", TransferAs::Place), &vc, &pc).unwrap_err();
        assert_eq!(why, "PhotoCraft has no command `layer.copyToDocument` in this version");
        let newer = ids(&["layer.copyToDocument", "file.close", "document.activate"]);
        assert_eq!(supported(&request(CraftApp::VectorCraft, CraftApp::PhotoCraft, "png", TransferAs::Place), &vc, &newer), Ok(()));
        // But it opens.
        assert_eq!(supported(&request(CraftApp::VectorCraft, CraftApp::PhotoCraft, "png", TransferAs::Open), &vc, &pc), Ok(()));
        // A version without the command.
        let old = ids(&["document.export"]);
        assert!(
            supported(&request(CraftApp::PhotoCraft, CraftApp::VectorCraft, "png", TransferAs::Place), &pc, &old).unwrap_err().contains("file.place")
        );
    }

    #[test]
    fn the_agent_is_told_what_to_do() {
        let t = request(CraftApp::VectorCraft, CraftApp::PhotoCraft, "PNG", TransferAs::Place);
        let prompt = agent_prompt(&t, Path::new("/w/exchange"), Some("PhotoCraft does not place"));
        assert!(prompt.contains("from VectorCraft to PhotoCraft"));
        assert!(prompt.contains("as png into the folder /w/exchange"));
        assert!(prompt.contains("place it into the active document of PhotoCraft"));
        assert!(prompt.contains("app_screenshot"));
        assert!(prompt.ends_with("CraftCrew cannot do this without an agent: PhotoCraft does not place."));
    }

    #[test]
    fn stale_files_by_age() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::write(tmp.path().join("a.png"), "aa").unwrap();
        std::fs::create_dir(tmp.path().join("folder")).unwrap();
        let now = SystemTime::now();
        assert!(stale_files(tmp.path(), Duration::from_secs(3600), now).unwrap().is_empty());
        let later = now + Duration::from_secs(2 * 86_400);
        assert_eq!(stale_files(tmp.path(), Duration::from_secs(86_400), later).unwrap(), [(tmp.path().join("a.png"), 2)]);
        assert!(stale_files(&tmp.path().join("missing"), Duration::ZERO, now).unwrap().is_empty());
    }

    #[test]
    fn waiting_for_an_export() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("x.png");
        assert!(wait_for_file(&file, Duration::from_millis(200)).unwrap_err().contains("did not create"));
        std::fs::write(&file, "png").unwrap();
        wait_for_file(&file, Duration::from_secs(5)).unwrap();
    }
}

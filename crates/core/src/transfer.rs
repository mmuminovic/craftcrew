//! Transfers between apps without AI (`ork transfer`, the daemon's `transfer`, the hub's
//! `transfer` tool): the active document of one app exported into `~/Orkestar/razmena/`, then
//! placed into the other app's active document or opened there as a new one, through the apps'
//! adapters (`orkestar_craft::adapters`).
//!
//! - The file is named after the source document, `<dokument>-<vreme>.<format>` (UTC
//!   `YYYYMMDD-HHMMSS`; `-2`, `-3`, … when taken), so a transfer never writes over another file.
//!   Given a `name`, that one is used, and writing over an existing file is risky
//!   ([`crate::policy::Policy::overwrite`]).
//! - Every request goes through the task's permission policy, as an agent's would, and is
//!   recorded as an event of the task; at the end, a screenshot of the destination.
//! - What an app (or its installed version) cannot do is [`TransferError::Unsupported`]: the
//!   transfer then goes to an agent, told what to do by [`agent_prompt`].
//! - Files in `razmena/` are never deleted here; `ork razmena clean` does that ([`stale_files`]).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use orkestar_craft::adapters::{Call, Plan, adapter, check};
use orkestar_proto::ipc::TransferRequest;
use orkestar_proto::{AgentEvent, CommandKind, CraftApp, TransferAs};
use serde_json::{Value, json};

use crate::hub::{Hub, HubBackend, reserve_numbered, short};
use crate::policy::Classification;

/// How long an export may take to show up on disk (VectorCraft writes in the background).
pub const EXPORT_WAIT: Duration = Duration::from_secs(120);

/// Why a transfer did not happen.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TransferError {
    /// An app cannot do a step without AI: an agent can.
    #[error("prenos bez AI nije podržan: {0}")]
    Unsupported(String),
    #[error("{0}")]
    Failed(String),
}

/// A finished transfer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transferred {
    /// In `razmena/`.
    pub file: PathBuf,
    /// The source document's name, as the app said it.
    pub document: String,
    /// The destination after it, in the task's `snimci/`.
    pub screenshot: Option<PathBuf>,
}

impl Transferred {
    /// For people, in Serbian.
    pub fn summary_sr(&self, t: &TransferRequest) -> String {
        let mut text = format!(
            "{} → {}: „{}“ izvezen kao {} i {} ({}).",
            t.from.display_name(),
            t.to.display_name(),
            self.document,
            t.format,
            match t.as_ {
                TransferAs::Place => "postavljen u aktivni dokument",
                TransferAs::Open => "otvoren kao novi dokument",
            },
            self.file.display()
        );
        if let Some(shot) = &self.screenshot {
            text.push_str(&format!(" Snimak: {}", shot.display()));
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
/// (`Zalazak-20261012-195724` is `Zalazak`), letters and digits kept (any script), everything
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

/// Can both steps be done without AI, by the versions with these commands? `Err` says why not.
pub fn supported(t: &TransferRequest, from_commands: &BTreeSet<String>, to_commands: &BTreeSet<String>) -> Result<(), String> {
    let place = Path::new("/razmena/primer");
    let format = format_name(&t.format);
    let export = check(t.from, adapter(t.from).export(place, &format), from_commands);
    let Some(file) = export.target() else {
        return Err(unsupported_text(&export).unwrap_or_else(|| format!("{} ne kaže gde izvozi", t.from.display_name())));
    };
    let import = check(t.to, adapter(t.to).plan(operation(t.as_), &file, ""), to_commands);
    match unsupported_text(&import) {
        Some(why) => Err(why),
        None => Ok(()),
    }
}

fn unsupported_text(plan: &Plan) -> Option<String> {
    match plan {
        Plan::Unsupported(why) => Some(why.clone()),
        Plan::Calls(_) => None,
    }
}

fn operation(as_: TransferAs) -> orkestar_craft::adapters::Operation {
    match as_ {
        TransferAs::Place => orkestar_craft::adapters::Operation::ImportOrPlace,
        TransferAs::Open => orkestar_craft::adapters::Operation::Open,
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
            return Err(TransferError::Failed(format!("{} ne kaže gde izvozi", from.display_name())));
        };
        if !file.exists() {
            return Ok((file, plan));
        }
    }
    Err(TransferError::Failed(format!("{}: nema slobodnog imena za {stem}-{stamp}", dir.display())))
}

/// What an agent is told when it does the transfer („jedan agent za sve“), in Serbian; `why`:
/// what could not be done without it.
pub fn agent_prompt(t: &TransferRequest, exchange: &Path, why: Option<&str>) -> String {
    let (from, to) = (t.from.display_name(), t.to.display_name());
    let format = format_name(&t.format);
    let what = match t.as_ {
        TransferAs::Place => format!("postavi ga u aktivni dokument {to}-a"),
        TransferAs::Open => format!("otvori ga u {to}-u kao novi dokument"),
    };
    let name = t.name.as_deref().map_or_else(
        || format!("`<ime dokumenta>-<vreme>.{format}`, kao novi fajl"),
        |n| format!("`{}` (ako taj fajl već postoji, snimanje preko njega traži odobrenje)", file_stem(n, "prenos")),
    );
    let mut prompt = format!(
        "Prenesi aktivni dokument iz {from} u {to}.\n\n\
         1. Izvezi aktivni dokument {from}-a kao {format} u folder {exchange}, pod imenom {name}. Ne briši fajlove u tom folderu i ne piši preko postojećih.\n\
         2. Zatim {what}.\n\
         3. Proveri rezultat snimcima ekrana obe aplikacije (app_screenshot): fajl je izvezen, a u {to}-u se vidi.\n\n\
         Alat `transfer` radi ovo bez koraka; ako on ne može, uradi korake komandama aplikacija (app_commands, app_execute). \
         Na kraju napiši kratak sažetak sa putanjom fajla.",
        exchange = exchange.display()
    );
    if let Some(why) = why {
        prompt.push_str(&format!("\n\nOrkestar ovo ne može bez agenta: {why}."));
    }
    prompt
}

/// Carry out `t` for the hub's task: both apps made ready, the export, the file, the import or
/// open, a screenshot of the destination. Every request is decided by the policy and recorded.
pub fn run(hub: &Hub, backend: &mut dyn HubBackend, t: &TransferRequest) -> Result<Transferred, TransferError> {
    use TransferError::{Failed, Unsupported};
    let format = format_name(&t.format);
    if format.is_empty() {
        return Err(Failed("prenos traži format (png, svg, pdf, …)".into()));
    }
    hub.ready(backend, t.from).map_err(Failed)?;
    if t.to != t.from {
        hub.ready(backend, t.to).map_err(Failed)?;
    }
    let mut ids = |app: CraftApp| -> Result<BTreeSet<String>, TransferError> {
        let list = backend.commands(app, None).map_err(Failed)?;
        Ok(list.commands.into_iter().map(|c| c.id).collect())
    };
    let (from_ids, to_ids) = (ids(t.from)?, ids(t.to)?);
    // Nothing is done when a step cannot be.
    supported(t, &from_ids, &to_ids).map_err(Unsupported)?;

    let document = match &t.name {
        Some(name) => name.clone(),
        None => {
            let inspect = request(hub, backend, t.from, Call::Method { name: "ui.inspect", params: json!({}) }, Some(&read()))?;
            document_name(&inspect).unwrap_or_else(|| t.from.display_name().to_owned())
        }
    };
    let dir = hub.task().workspace.join("razmena");
    std::fs::create_dir_all(&dir).map_err(|e| Failed(format!("{}: {e}", dir.display())))?;
    let stem = file_stem(&document, t.from.as_str());
    let (file, export) = match &t.name {
        None => unique_export(&dir, &stem, &crate::time::utc_stamp(crate::db::now_ms()), t.from, &format, &from_ids)?,
        Some(_) => {
            let plan = check(t.from, adapter(t.from).export(&dir.join(&stem), &format), &from_ids);
            let file = plan.target().ok_or_else(|| Failed(format!("{} ne kaže gde izvozi", t.from.display_name())))?;
            if file.exists() {
                let decision = hub.policy().overwrite(backend.mode(t.from), t.from, &file);
                hub.settle(backend, t.from, "transfer", &json!({"path": file}), decision).map_err(Failed)?;
            }
            (file, plan)
        }
    };

    run_plan(hub, backend, t.from, &export)?;
    wait_for_file(&file, EXPORT_WAIT).map_err(Failed)?;
    backend.event(AgentEvent::FileWritten { path: file.display().to_string() });

    let import = check(t.to, adapter(t.to).plan(operation(t.as_), &file, ""), &to_ids);
    run_plan(hub, backend, t.to, &import)?;

    let screenshot = match destination_shot(hub, backend, t.to) {
        Ok(path) => Some(path),
        Err(e) => {
            backend.event(AgentEvent::Text { text: format!("Snimak odredišta nije napravljen: {e}") });
            None
        }
    };
    Ok(Transferred { file, document, screenshot })
}

fn read() -> Classification {
    Classification { kind: CommandKind::Read, risk: None, note: None }
}

/// Every request of `plan` on `app`, in order.
fn run_plan(hub: &Hub, backend: &mut dyn HubBackend, app: CraftApp, plan: &Plan) -> Result<(), TransferError> {
    let calls = match plan {
        Plan::Calls(calls) => calls,
        Plan::Unsupported(why) => return Err(TransferError::Unsupported(why.clone())),
    };
    for call in calls {
        let class = match call {
            Call::Command { id, .. } => hub.classification(backend, app, id),
            Call::Method { .. } => None,
        };
        request(hub, backend, app, call.clone(), class.as_ref())?;
    }
    Ok(())
}

/// One request: decided, sent, recorded as `app_execute` / `app_call` (as the hub's own tools).
fn request(hub: &Hub, backend: &mut dyn HubBackend, app: CraftApp, call: Call, class: Option<&Classification>) -> Result<Value, TransferError> {
    let (method, params) = call.request();
    let (tool, input) = match &call {
        Call::Command { id, params } => ("app_execute", json!({"app": app, "command": id, "params": params})),
        Call::Method { name, params } => ("app_call", json!({"app": app, "method": name, "params": params})),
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

/// A screenshot of `app` into the task's `snimci/`, decided and recorded.
fn destination_shot(hub: &Hub, backend: &mut dyn HubBackend, app: CraftApp) -> Result<PathBuf, String> {
    let out = reserve_numbered(&hub.task().workdir.join("snimci"), app)?;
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
                Some(_) => format!("{} se još upisuje posle {} s", path.display(), limit.as_secs()),
                None => format!("izvoz nije napravio {} za {} s", path.display(), limit.as_secs()),
            });
        }
        last = size;
        std::thread::sleep(Duration::from_millis(if size.is_some() { 150 } else { 100 }));
    }
}

/// The files in `dir` (not in its folders) last changed more than `older_than` before `now`,
/// oldest first, with their sizes: what `ork razmena clean` deletes.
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
        TransferRequest { from, to, format: format.into(), as_, name: None, with_agent: false, agent: None, permission: None }
    }

    #[test]
    fn names_of_documents_and_files() {
        assert_eq!(document_name(&json!({"document": {"name": "Portret"}})), Some("Portret".into()));
        assert_eq!(document_name(&json!({"documents": [{"title": "a.svg"}, {"title": "logo.svg"}], "activeDocument": 1})), Some("logo.svg".into()));
        assert_eq!(document_name(&json!({"document": null, "documents": []})), None);
        assert_eq!(file_stem("logo.svg", "x"), "logo");
        assert_eq!(file_stem("Moj portret (2).pcraft", "x"), "Moj-portret-2");
        assert_eq!(file_stem("Šljiva ćup", "x"), "Šljiva-ćup");
        assert_eq!(file_stem("../../etc/passwd", "x"), "passwd");
        assert_eq!(file_stem("…", "photocraft"), "photocraft");
        // A document from an earlier transfer keeps its own name.
        assert_eq!(file_stem("Zalazak-20261012-195724.png", "x"), "Zalazak");
        assert_eq!(file_stem("Zalazak-20261012-195724-2", "x"), "Zalazak");
        assert_eq!(file_stem("Moj-plakat-20261012-195724", "x"), "Moj-plakat");
        assert_eq!(file_stem("20261012-195724", "vectorcraft"), "20261012-195724");
        assert_eq!(file_stem("plan-2026-10", "x"), "plan-2026-10");
        assert_eq!(file_stem(&"a".repeat(100), "x").len(), 60);
        assert_eq!(format_name(" .PNG "), "png");
    }

    #[test]
    fn names_never_collide() {
        let tmp = tempfile::tempdir().unwrap();
        let cmds = ids(&[]);
        let (first, _) = unique_export(tmp.path(), "foto", "20261012-203400", CraftApp::PhotoCraft, "png", &cmds).unwrap();
        assert_eq!(first, tmp.path().join("foto-20261012-203400.png"));
        std::fs::write(&first, "x").unwrap();
        let (second, plan) = unique_export(tmp.path(), "foto", "20261012-203400", CraftApp::PhotoCraft, "png", &cmds).unwrap();
        assert_eq!(second, tmp.path().join("foto-20261012-203400-2.png"));
        assert_eq!(plan.target(), Some(second));
        assert!(matches!(
            unique_export(tmp.path(), "foto", "s", CraftApp::PhotoCraft, "mp4", &cmds),
            Err(TransferError::Unsupported(why)) if why.contains("mp4")
        ));
    }

    #[test]
    fn what_can_be_done_without_ai() {
        let vc = ids(&["document.export", "file.place", "document.open"]);
        let pc = ids(&[]);
        assert_eq!(supported(&request(CraftApp::PhotoCraft, CraftApp::VectorCraft, "png", TransferAs::Place), &pc, &vc), Ok(()));
        assert_eq!(supported(&request(CraftApp::PhotoCraft, CraftApp::VectorCraft, "png", TransferAs::Open), &pc, &vc), Ok(()));
        // PhotoCraft's automation cannot place.
        let why = supported(&request(CraftApp::VectorCraft, CraftApp::PhotoCraft, "png", TransferAs::Place), &vc, &pc).unwrap_err();
        assert!(why.contains("postavljanje radi agent"), "{why}");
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
        let prompt = agent_prompt(&t, Path::new("/w/razmena"), Some("PhotoCraft ne postavlja"));
        assert!(prompt.contains("iz VectorCraft u PhotoCraft"));
        assert!(prompt.contains("kao png u folder /w/razmena"));
        assert!(prompt.contains("postavi ga u aktivni dokument PhotoCraft-a"));
        assert!(prompt.contains("app_screenshot"));
        assert!(prompt.ends_with("Orkestar ovo ne može bez agenta: PhotoCraft ne postavlja."));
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
        assert!(stale_files(&tmp.path().join("nema"), Duration::ZERO, now).unwrap().is_empty());
    }

    #[test]
    fn waiting_for_an_export() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("x.png");
        assert!(wait_for_file(&file, Duration::from_millis(200)).unwrap_err().contains("nije napravio"));
        std::fs::write(&file, "png").unwrap();
        wait_for_file(&file, Duration::from_secs(5)).unwrap();
    }
}

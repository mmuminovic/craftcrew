//! The official MCP servers of the apps (`<app>-cli mcp`), for the hub.
//!
//! - Used only when the installed `<app>-cli` is from the app's own release (same version, as
//!   `docs/APPS.md` requires); otherwise the hub says so and suggests `craftcrew install-cli`.
//! - Started as `<app>-cli mcp --connect 127.0.0.1:<port>` (VectorCraft, LightCraft,
//!   DesignCraft, SoundCraft) or `--bridge 127.0.0.1:<port>` (PhotoCraft with `--control-token-file`,
//!   EffectCraft, FilmCraft with `FILMCRAFT_CONTROL_TOKEN` in its environment) or `--attach
//!   127.0.0.1:<port>` (FigCraft), to the app running with CraftCrew's channel.
//! - One process per app, shared by every task of that app; a new one when the port, the CLI or
//!   its version changes, and again after a crash ([`McpProcess`]).
//! - Its tools are stored per app version in `capabilities.tools_json`, each with CraftCrew's
//!   classification (`"craftcrew": {"kind", "risk"}`), so `tools/list` needs no process once
//!   they are known. They are known right after installing, read from the headless `<app>-cli
//!   mcp` (`crate::probe`), before the app ever runs.

use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use craftcrew_core::hub::Official;
use craftcrew_core::repo::{get_capabilities, put_tools};
use craftcrew_craft::capabilities::{classify_tool, tools_for_window};
use craftcrew_craft::catalog::{McpMode, TokenStyle, entry};
use craftcrew_mcp::{CallOptions, McpError, McpProcess, Progress, ServerSpec, ToolResult};
use craftcrew_proto::ipc::AppState;
use craftcrew_proto::{AgentEvent, CraftApp, TaskState};
use serde_json::{Value, json};

use crate::Daemon;

/// How long one official tool call may take (a long export, a PhotoCraft job).
const CALL_TIMEOUT: Duration = Duration::from_secs(10 * 60);

/// How often a server's progress is passed on, at most.
const PROGRESS_EVERY: Duration = Duration::from_secs(2);

/// Whether `task_id` was cancelled: asked several times a second while one of its calls runs.
/// The runner's flag is there while the agent runs; the stored state is what stays after it (and
/// all there is for a task whose agent never ran here).
pub(crate) fn task_cancelled(d: &Daemon, task_id: &str, asked: &std::cell::Cell<u32>) -> bool {
    if crate::runner::cancelled(d, task_id) {
        return true;
    }
    // The stored state about once a second.
    let n = asked.get();
    asked.set(n.wrapping_add(1));
    n.is_multiple_of(10) && d.db.with(|c| craftcrew_core::repo::get_task(c, task_id)).ok().flatten().is_some_and(|t| t.state == TaskState::Cancelled)
}

/// What a server says about how far a long call is (`notifications/progress`), for `task_id`.
/// It becomes an [`AgentEvent::Progress`] of the task, so the task's row shows it.
pub(crate) fn report_progress(d: &Daemon, task_id: &str, what: &str, progress: &Progress) {
    crate::app_calls::record_event(d, task_id, progress_event(what, progress));
}

/// A server's progress as the task's event: "media cut: 42% (encoding)" with `done` of `total`
/// when the server says how much there is, "media cut: encoding" when it does not.
pub(crate) fn progress_event(what: &str, progress: &Progress) -> AgentEvent {
    // Whole steps only; a server may count in anything (frames, seconds, percent).
    let whole = |v: f64| (v.is_finite() && v >= 0.0).then(|| v.round() as u64);
    let message = progress.message.as_deref().map(str::trim).filter(|m| !m.is_empty());
    let (done, total) = match (whole(progress.progress), progress.total.and_then(whole).filter(|t| *t > 0)) {
        (Some(done), Some(total)) => (Some(done.min(total)), Some(total)),
        _ => (None, None),
    };
    let text = match (done.zip(total), message) {
        (Some((done, total)), Some(message)) => format!("{what}: {}% ({message})", done.saturating_mul(100) / total),
        (Some((done, total)), None) => format!("{what}: {}%", done.saturating_mul(100) / total),
        (None, Some(message)) => format!("{what}: {message}"),
        (None, None) => format!("{what}: working"),
    };
    AgentEvent::Progress { text, done, total }
}

/// `tool` on `process` for `task_id`: given up when the task is cancelled (the server is told,
/// and stopped with everything it started if it does not answer afterwards), its progress passed
/// on.
pub(crate) fn watched_call(
    d: &Daemon,
    task_id: &str,
    what: &str,
    process: &mut McpProcess,
    tool: &str,
    arguments: &Value,
    timeout: Option<Duration>,
) -> Result<ToolResult, McpError> {
    let asked = std::cell::Cell::new(0);
    let cancelled = || task_cancelled(d, task_id, &asked);
    let mut last: Option<std::time::Instant> = None;
    let mut progress = |p: Progress| {
        if last.is_none_or(|at| at.elapsed() >= PROGRESS_EVERY) {
            last = Some(std::time::Instant::now());
            report_progress(d, task_id, what, &p);
        }
    };
    process.call_tool_with(tool, arguments.clone(), CallOptions { timeout, cancelled: Some(&cancelled), progress: Some(&mut progress) })
}

/// What [`Daemon`] keeps per app: the spec a server was made for, and the server.
pub type Servers = std::collections::HashMap<CraftApp, (ServerSpec, Arc<Mutex<OfficialServer>>)>;

/// A running (or startable) official server.
pub struct OfficialServer {
    process: McpProcess,
}

/// The CLI to use for `app`, or why there is none: `(cli, cli version, app version)`.
pub(crate) fn cli(d: &Daemon, app: CraftApp) -> Result<(PathBuf, String, String), Official> {
    let scan = crate::methods::manage_config(d).map_err(Official::Unavailable)?.scan;
    let status = crate::app_calls::status(d, app).map_err(Official::Unavailable)?;
    let Some(app_version) = status.version.filter(|_| status.installed) else {
        return Err(Official::Unavailable(format!("{} is not installed", app.display_name())));
    };
    let found = scan.find(app);
    let installed = if let craftcrew_craft::discover::Found::Installed(i) = &found { Some(i) } else { None };
    let (cli_version, path) = scan.cli(app, installed).ok_or(Official::NoCli)?;
    // A configured CLI without a version folder may still be the right one.
    let cli_version = if cli_version == "unknown" { "?".to_owned() } else { cli_version };
    if cli_version != app_version {
        // Said once for this pair of versions: the tool list asks on every call.
        let first = d.stale_clis.lock().unwrap_or_else(PoisonError::into_inner).insert((app, app_version.clone(), cli_version.clone()));
        if first {
            log::warn!(
                "{}: {}-cli {cli_version} is not from the app's release {app_version}; the official MCP is not used (`craftcrew install-cli {app}`)",
                app.display_name(),
                app
            );
        }
        return Err(Official::VersionMismatch { app_version, cli_version });
    }
    Ok((path, cli_version, app_version))
}

/// `<app>-cli mcp` arguments for the app's channel on `port`. `token_file` is given only to an app
/// that takes it as a flag (PhotoCraft).
pub fn mcp_args(app: CraftApp, port: u16, token_file: Option<PathBuf>) -> Vec<String> {
    let addr = entry(app).mcp_addr.of(port);
    let mut args = match entry(app).mcp {
        McpMode::Connect => vec!["mcp".to_owned(), "--connect".to_owned(), addr],
        McpMode::Bridge => vec!["mcp".to_owned(), "--bridge".to_owned(), addr],
        McpMode::Attach => vec!["mcp".to_owned(), "--attach".to_owned(), addr],
    };
    if let Some(file) = token_file.filter(|_| entry(app).token == Some(TokenStyle::AuthFirst)) {
        args.extend(["--control-token-file".to_owned(), file.display().to_string()]);
    }
    args
}

/// `<app>-cli mcp` environment: the token itself for an app whose bridge reads it from there
/// (FilmCraft). An app that makes its own token is found by its CLI the way the app wrote it.
fn mcp_envs(app: CraftApp, scan: &craftcrew_craft::ScanConfig) -> Vec<(String, String)> {
    let catalog = entry(app);
    match (catalog.token, catalog.token_env, scan.token(app).flatten()) {
        (Some(style), Some(env), Some(token)) if style.from_env() => vec![(env.to_owned(), token)],
        _ => Vec::new(),
    }
}

/// The shared server for `app`, made (again) for the current CLI and port.
fn server(d: &Daemon, app: CraftApp, cli: PathBuf) -> Result<Arc<Mutex<OfficialServer>>, String> {
    let scan = crate::methods::manage_config(d)?.scan;
    let status = crate::app_calls::status(d, app)?;
    if status.state != AppState::RunningWithChannel {
        return Err(format!("{} does not run with CraftCrew's control channel", app.display_name()));
    }
    let port = status.control_port.unwrap_or_else(|| scan.port(app));
    let spec = ServerSpec {
        command: cli,
        args: mcp_args(app, port, scan.token_file(app)),
        envs: mcp_envs(app, &scan),
        timeout: CALL_TIMEOUT,
        cwd: None,
        clean_env: false,
    };
    let mut servers = d.official.lock().unwrap_or_else(PoisonError::into_inner);
    // The map holds the spec next to the server, so checking it never waits for a call.
    if let Some((started_for, s)) = servers.get(&app)
        && started_for == &spec
    {
        return Ok(Arc::clone(s));
    }
    log::info!("{}: official MCP: {} {}", app.display_name(), spec.command.display(), spec.args.join(" "));
    let fresh = Arc::new(Mutex::new(OfficialServer { process: McpProcess::new(spec.clone()) }));
    servers.insert(app, (spec, Arc::clone(&fresh)));
    Ok(fresh)
}

/// The official tools of `app` with its window, without starting it: stored for its version, or asked from its
/// server (and stored) when the app already runs with its channel. Tools and arguments that work
/// only in a headless session are left out (`craftcrew_craft::capabilities::tools_for_window`);
/// what is stored is the server's whole list. An app that does not run yet offers its official tools from the
/// first task that used it (the hub starts it then).
pub fn known_tools(d: &Daemon, app: CraftApp) -> Official {
    let (cli, _, version) = match cli(d, app) {
        Ok(found) => found,
        Err(why) => return why,
    };
    if let Ok(Some(caps)) = d.db.with(|c| get_capabilities(c, app, &version))
        && let Some(Value::Array(tools)) = caps.tools
    {
        return Official::Tools(tools_for_window(app, tools.into_iter().map(strip).collect()));
    }
    let running = crate::app_calls::status(d, app).map(|status| status.state);
    if running != Ok(AppState::RunningWithChannel) {
        return Official::Unavailable(format!("{} is not running yet; it starts when it is first used", app.display_name()));
    }
    match ask_tools(d, app, cli, &version) {
        Ok(tools) => Official::Tools(tools_for_window(app, tools)),
        Err(e) => {
            log::warn!("{}: official MCP: {e}", app.display_name());
            Official::Unavailable(e)
        }
    }
}

fn ask_tools(d: &Daemon, app: CraftApp, cli: PathBuf, version: &str) -> Result<Vec<Value>, String> {
    match crate::app_calls::status(d, app)?.state {
        AppState::NotRunning => crate::methods::start_app(d, app).map(drop)?,
        AppState::RunningWithoutChannel => return Err(format!("{} is open without CraftCrew's control channel", app.display_name())),
        AppState::NotInstalled => return Err(format!("{} is not installed", app.display_name())),
        AppState::RunningWithChannel => {}
    }
    let server = server(d, app, cli)?;
    let tools = server.lock().unwrap_or_else(PoisonError::into_inner).process.list_tools().map_err(|e| e.to_string())?;
    // Stored next to the version's commands (read first if they are not stored yet).
    let classified: Vec<Value> = tools.iter().map(classified).collect();
    let mut stored = d.db.with(|c| put_tools(c, app, version, &Value::Array(classified.clone()))).map_err(|e| e.to_string())?;
    if !stored {
        crate::commands::commands(d, app, None, false, None)?;
        stored = d.db.with(|c| put_tools(c, app, version, &Value::Array(classified))).map_err(|e| e.to_string())?;
    }
    if !stored {
        log::warn!("{} {version}: the official MCP's tools were not stored (no command list)", app.display_name());
    }
    log::info!("{} {version}: the official MCP offers {} tools", app.display_name(), tools.len());
    Ok(tools)
}

/// A tool definition with CraftCrew's classification, as stored.
pub(crate) fn classified(tool: &Value) -> Value {
    let class = classify_tool(tool);
    let mut t = tool.clone();
    t["craftcrew"] = json!({"kind": class.kind, "risk": class.risk});
    t
}

/// The definition as the server gave it.
fn strip(mut tool: Value) -> Value {
    if let Some(map) = tool.as_object_mut() {
        map.remove("craftcrew");
    }
    tool
}

/// Headless sessions: one official server per (task, app), without the app's window.
pub type Headless = std::collections::HashMap<(String, CraftApp), Arc<Mutex<OfficialServer>>>;

/// AniCraft's `mcp` takes the two automation roots from this version on, and does not start
/// without them; 0.2 has no roots (it reads and writes wherever a command's path says).
const ANICRAFT_ROOTS_FROM: (u64, u64) = (0, 3);

/// `version` is `major.minor` or later (`0.3.0`, `0.10.1-rc.1`); a version that cannot be read
/// counts as later, the current release.
fn at_least(version: &str, (major, minor): (u64, u64)) -> bool {
    let mut parts = version.trim_start_matches('v').split(['.', '-']).map(str::parse::<u64>);
    match (parts.next(), parts.next()) {
        (Some(Ok(a)), Some(Ok(b))) => (a, b) >= (major, minor),
        _ => true,
    }
}

/// `<app>-cli mcp` arguments for a headless session that writes in `root` and reads in `read`
/// (the same folder, or a wider one for an app that takes both), for the CLI of `version`
/// (`None`: the current release; only AniCraft's arguments changed between versions)
/// (`docs/APPS.md` › `<app>-cli mcp`): VectorCraft needs `--headless` (without it, it looks for
/// the app on 7979); VectorCraft, PhotoCraft, EffectCraft and SoundCraft take automation roots;
/// the others are headless by default and have no roots. AniCraft's `mcp [file]` starts with a
/// new, empty document (no file is given); its `--plugins <folder>` is never passed, so no
/// plug-in code runs in a session.
pub fn headless_args_at(app: CraftApp, version: Option<&str>, root: &std::path::Path, read: &std::path::Path) -> Vec<String> {
    let read = read.display().to_string();
    let root = root.display().to_string();
    let roots = || ["--automation-read-root".to_owned(), read.clone(), "--automation-write-root".to_owned(), root.clone()];
    let mut args = vec!["mcp".to_owned()];
    match app {
        CraftApp::MaterialCraft => args.extend(roots()),
        CraftApp::TextureCraft => args.extend(roots()),
        // Without `--headless` it would connect to a running SolidCraft by itself; `--allow-path`
        // is its root.
        CraftApp::SolidCraft => args.extend(["--headless".to_owned(), "--allow-path".to_owned(), root.clone()]),
        CraftApp::CADCraft => {}
        CraftApp::PdfCraft => args.extend(roots()),
        CraftApp::WordCraft => args.extend(roots()),
        CraftApp::GridCraft => {}
        CraftApp::VectorCraft => {
            args.push("--headless".to_owned());
            args.extend(roots());
        }
        CraftApp::PhotoCraft | CraftApp::EffectCraft | CraftApp::SoundCraft | CraftApp::DeckCraft => args.extend(roots()),
        CraftApp::LightCraft | CraftApp::DesignCraft | CraftApp::FilmCraft | CraftApp::FigCraft => {}
        CraftApp::AniCraft => {
            if version.is_none_or(|v| at_least(v, ANICRAFT_ROOTS_FROM)) {
                args.extend(roots());
            }
        }
    }
    args
}

/// Can `app` have headless sessions here: its `<app>-cli` from the app's release? `Err`: why
/// not, for people.
pub fn headless_ready(d: &Daemon, app: CraftApp) -> Result<(), String> {
    cli(d, app).map(drop).map_err(|why| match why {
        Official::NoCli => format!("\"Both\" and headless sessions need {app}-cli: `craftcrew install-cli {app}`"),
        other => format!("headless session for {}: {}", app.display_name(), other.describe(app)),
    })
}

/// The headless session of `task_id` in `app`, held to `root` (the task folder); started on
/// first use.
fn headless_server(d: &Daemon, task_id: &str, app: CraftApp, root: &std::path::Path) -> Result<Arc<Mutex<OfficialServer>>, String> {
    let (cli, version, _) = cli(d, app).map_err(|why| why.describe(app))?;
    let mut sessions = d.headless.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(s) = sessions.get(&(task_id.to_owned(), app)) {
        return Ok(Arc::clone(s));
    }
    // An app used only headless (PdfCraft) works on what other apps made: it may read the whole
    // workspace (every task's and session's results), and writes only in its task folder.
    let read = if app.works_headless() { d.paths.workspace() } else { root };
    let args = headless_args_at(app, Some(&version), root, read);
    // AniCraft: a relative path of a command starts in the task folder, and the plug-ins folder
    // of the daemon's own environment is not loaded (an empty `ANICRAFT_PLUGINS` is none).
    let anicraft = app == CraftApp::AniCraft;
    let envs = if anicraft { vec![("ANICRAFT_PLUGINS".to_owned(), String::new())] } else { Vec::new() };
    let spec = ServerSpec { command: cli, args, envs, timeout: CALL_TIMEOUT, cwd: anicraft.then(|| root.to_path_buf()), clean_env: false };
    log::info!("task {task_id}: headless {}: {} {}", app.display_name(), spec.command.display(), spec.args.join(" "));
    let fresh = Arc::new(Mutex::new(OfficialServer { process: McpProcess::new(spec) }));
    sessions.insert((task_id.to_owned(), app), Arc::clone(&fresh));
    Ok(fresh)
}

/// The tools of a task's headless session.
pub fn headless_tools(d: &Daemon, task_id: &str, app: CraftApp, root: &std::path::Path) -> Result<Vec<Value>, String> {
    let server = headless_server(d, task_id, app, root)?;
    let mut server = server.lock().unwrap_or_else(PoisonError::into_inner);
    server.process.list_tools().map_err(|e| e.to_string())
}

/// One call in a task's headless session.
pub fn headless_call(d: &Daemon, task_id: &str, app: CraftApp, root: &std::path::Path, tool: &str, arguments: &Value) -> Result<ToolResult, String> {
    let server = headless_server(d, task_id, app, root)?;
    let mut server = server.lock().unwrap_or_else(PoisonError::into_inner);
    watched_call(d, task_id, &format!("{app}-cli (headless) {tool}"), &mut server.process, tool, arguments, None)
        .map_err(|e| format!("{app}-cli (headless): {e}"))
}

/// The task ended: its headless sessions go (their processes end with them).
pub fn end_headless(d: &Daemon, task_id: &str) {
    let mut sessions = d.headless.lock().unwrap_or_else(PoisonError::into_inner);
    let before = sessions.len();
    sessions.retain(|(task, _), _| task != task_id);
    if sessions.len() != before {
        log::info!("task {task_id}: headless sessions closed");
    }
}

/// One call of `task_id` to `app`'s official server.
pub fn call(d: &Daemon, task_id: &str, app: CraftApp, tool: &str, arguments: &Value) -> Result<ToolResult, String> {
    let (cli, _, _) = cli(d, app).map_err(|why| why.describe(app))?;
    let server = server(d, app, cli)?;
    let mut server = server.lock().unwrap_or_else(PoisonError::into_inner);
    watched_call(d, task_id, &format!("{app}-cli {tool}"), &mut server.process, tool, arguments, None)
        .map_err(|e| format!("{}-cli: {e} (the call may have been made; check before retrying)", app))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn headless_args(app: CraftApp, root: &std::path::Path) -> Vec<String> {
        headless_args_at(app, None, root, root)
    }

    fn headless_args_reading(app: CraftApp, root: &std::path::Path, read: &std::path::Path) -> Vec<String> {
        headless_args_at(app, None, root, read)
    }

    /// A server's progress becomes the task's event: a share when the server says how much
    /// there is, its message otherwise.
    #[test]
    fn a_servers_progress_as_the_tasks_event() {
        let event = |progress: f64, total: Option<f64>, message: Option<&str>| {
            progress_event("media cut", &Progress { progress, total, message: message.map(str::to_owned) })
        };
        let progress = |text: &str, done, total| AgentEvent::Progress { text: text.into(), done, total };
        assert_eq!(event(120.4, Some(300.0), Some("encoding")), progress("media cut: 40% (encoding)", Some(120), Some(300)));
        assert_eq!(event(50.0, Some(100.0), None), progress("media cut: 50%", Some(50), Some(100)));
        assert_eq!(event(7.0, Some(5.0), Some(" ")), progress("media cut: 100%", Some(5), Some(5)), "never more than all of it");
        assert_eq!(event(3.0, None, Some("pass 2")), progress("media cut: pass 2", None, None));
        assert_eq!(event(3.0, Some(0.0), None), progress("media cut: working", None, None));
        assert_eq!(event(f64::NAN, Some(10.0), None), progress("media cut: working", None, None));
    }

    #[test]
    fn mcp_arguments_per_app() {
        let args = |app, token: Option<&str>| mcp_args(app, 7000, token.map(PathBuf::from)).join(" ");
        assert_eq!(args(CraftApp::VectorCraft, None), "mcp --connect 127.0.0.1:7000");
        assert_eq!(args(CraftApp::LightCraft, None), "mcp --connect 127.0.0.1:7000");
        assert_eq!(args(CraftApp::DesignCraft, None), "mcp --connect 127.0.0.1:7000");
        assert_eq!(args(CraftApp::PhotoCraft, Some("/t/photocraft.token")), "mcp --bridge 127.0.0.1:7000 --control-token-file /t/photocraft.token");
        assert_eq!(args(CraftApp::EffectCraft, None), "mcp --bridge 127.0.0.1:7000");
        assert_eq!(args(CraftApp::FilmCraft, None), "mcp --bridge 127.0.0.1:7000");
        // FilmCraft's token goes through the environment, never on the command line.
        assert_eq!(args(CraftApp::FilmCraft, Some("/t/filmcraft.token")), "mcp --bridge 127.0.0.1:7000");
        // VectorCraft's `--allow-plugin-grants` lets a plug-in's grants take effect "with nobody
        // approving them": no server of any app is ever started with it.
        for app in CraftApp::ALL {
            let all = [mcp_args(*app, 7000, Some(PathBuf::from("/t/token"))), headless_args(*app, std::path::Path::new("/w/task"))].concat();
            assert!(!all.iter().any(|a| a.contains("allow-plugin-grants")), "{app}: {all:?}");
        }
    }

    #[test]
    fn headless_arguments_per_app() {
        let args = |app| headless_args(app, std::path::Path::new("/w/tasks/t")).join(" ");
        assert_eq!(args(CraftApp::VectorCraft), "mcp --headless --automation-read-root /w/tasks/t --automation-write-root /w/tasks/t");
        assert_eq!(args(CraftApp::PhotoCraft), "mcp --automation-read-root /w/tasks/t --automation-write-root /w/tasks/t");
        assert_eq!(args(CraftApp::EffectCraft), "mcp --automation-read-root /w/tasks/t --automation-write-root /w/tasks/t");
        assert_eq!((args(CraftApp::LightCraft), args(CraftApp::DesignCraft), args(CraftApp::FilmCraft)), ("mcp".into(), "mcp".into(), "mcp".into()));
        assert_eq!(args(CraftApp::SolidCraft), "mcp --headless --allow-path /w/tasks/t");
        let wide = headless_args_reading(CraftApp::PdfCraft, std::path::Path::new("/w/tasks/t"), std::path::Path::new("/w")).join(" ");
        assert_eq!(wide, "mcp --automation-read-root /w --automation-write-root /w/tasks/t");
        // AniCraft: the roots from 0.3.0 (its `mcp` does not start without them), none in 0.2;
        // never a document, never `--plugins`.
        let ani = |version| headless_args_at(CraftApp::AniCraft, version, std::path::Path::new("/w/tasks/t"), std::path::Path::new("/w")).join(" ");
        assert_eq!(ani(Some("0.2.1")), "mcp");
        for current in [Some("0.3.0"), Some("0.10.2"), Some("1.0.0-rc.1"), Some("?"), None] {
            assert_eq!(ani(current), "mcp --automation-read-root /w --automation-write-root /w/tasks/t", "{current:?}");
        }
        assert_eq!(args(CraftApp::AniCraft), "mcp --automation-read-root /w/tasks/t --automation-write-root /w/tasks/t");
    }

    #[test]
    fn stored_tools_carry_the_classification_and_are_given_without_it() {
        let t = classified(&json!({"name": "doc_inspect", "description": "x"}));
        assert_eq!(t["craftcrew"], json!({"kind": "read", "risk": null}));
        assert_eq!(strip(t), json!({"name": "doc_inspect", "description": "x"}));
    }
}

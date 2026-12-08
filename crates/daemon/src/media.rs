//! The media engine: the tool pack's MCP server (`ffmpeg-skill`'s `mcp/server.py`) behind the
//! hub's `media_tools` and `media_run` (`craftcrew_core::media`).
//!
//! - One server per task, started on first use as `<python> -B <tool pack>/mcp/server.py` in the
//!   task's (in a session: the session's) folder, and stopped with the task.
//! - Its environment is the one the agents get (no API keys, no billing switches), with `PATH`
//!   from the dependency registry first (so the pack takes the FFmpeg the registry found),
//!   `FFMPEG_SKILL_ROOTS` (the folders it may touch; none in the Dangerous mode),
//!   `FFMPEG_SKILL_TIMEOUT`, `FFMPEG_SKILL_MCP_FULL=1` and `PYTHONDONTWRITEBYTECODE=1`.
//! - [`SERVER_ENV`] names a program to start instead (the tests' `fake-ffmpeg-skill`): nothing is
//!   looked for then, so no test needs Python or FFmpeg.
//! - A dependency that is missing is a sentence for the agent and, once per task, an `Error`
//!   event of the task for the user.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use craftcrew_core::deps as rules;
use craftcrew_core::media::Server;
use craftcrew_mcp::{McpError, McpProcess, ServerSpec, ToolResult};
use craftcrew_proto::AgentEvent;
use craftcrew_proto::deps::{DepId, DepState};
use serde_json::Value;

use crate::{Daemon, deps};

/// A program started in place of `<python> <tool pack>/mcp/server.py`.
pub const SERVER_ENV: &str = "CRAFTCREW_MEDIA_SERVER";

/// How long one media call may take. The hub's bridge gives up a minute later; longer work is
/// for background jobs.
const CALL_TIMEOUT: Duration = Duration::from_secs(10 * 60);
/// `FFMPEG_SKILL_TIMEOUT`: how long the pack lets one FFmpeg run take, so it ends a run itself
/// (and removes the partial file) before the call is given up.
const TOOL_TIMEOUT_S: u64 = 9 * 60;
/// How long the pack's contract may take to answer about one tool.
const CONTRACT_TIMEOUT: Duration = Duration::from_secs(20);
/// Variables of the pack that decide what it may touch or list: never taken from outside.
const OWN_VARS: &[&str] =
    &["FFMPEG_SKILL_ROOTS", "FFMPEG_SKILL_READ_ONLY", "FFMPEG_SKILL_MCP_TOOLS", "FFMPEG_SKILL_MCP_LEAN", "FFMPEG_SKILL_USAGE_LOG"];

/// The Python and the tool pack a server runs from.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Pack {
    python: PathBuf,
    dir: PathBuf,
}

/// A task's server.
pub struct Engine {
    process: McpProcess,
    /// Its `tools/list`, asked once.
    tools: Option<Vec<Value>>,
    /// `None` for a stand-in ([`SERVER_ENV`]).
    pack: Option<Pack>,
}

/// What [`Daemon`] keeps for the media engine.
#[derive(Default)]
pub struct State {
    engines: Mutex<HashMap<String, Arc<Mutex<Engine>>>>,
    /// Tasks whose user was told that a dependency is missing.
    noticed: Mutex<HashSet<String>>,
    /// The folders each task's server may touch: the task's own, and those of the outputs the
    /// user allowed outside them. They are only added to, so a server is not started again for
    /// every call after such an approval.
    roots: Mutex<HashMap<String, Vec<PathBuf>>>,
}

/// The Python and the pack to run, or the sentence for the agent that says what is missing.
fn pack(d: &Daemon, task_id: &str) -> Result<Pack, String> {
    let needed = [DepId::Ffmpeg, DepId::Python, DepId::FfmpegSkill];
    let found: Vec<Option<deps::Found>> = needed.iter().map(|id| deps::find(d, *id)).collect();
    if let [Some(_), Some(python), Some(skill)] = found.as_slice() {
        return Ok(Pack { python: python.path.clone(), dir: skill.path.clone() });
    }
    let problems: Vec<String> = needed
        .iter()
        .zip(&found)
        .filter(|(_, found)| found.is_none())
        .map(|(id, _)| match deps::status(d, *id) {
            Some(row) => {
                let how = match row.state {
                    DepState::TooOld => format!("is too old{}", row.version.map(|v| format!(" ({v})")).unwrap_or_default()),
                    DepState::Unknown => "could not be checked".to_owned(),
                    _ => "is missing".to_owned(),
                };
                format!("{} {how}", row.title)
            }
            None => format!("{id} is missing"),
        })
        .collect();
    let what = problems.join("; ");
    // The user hears it once per task, in the task's own events.
    if d.media.noticed.lock().unwrap_or_else(PoisonError::into_inner).insert(task_id.to_owned()) {
        let message = format!(
            "The media tools are not ready: {what}. Install what is missing in Settings › Media tools, or with `craftcrew deps install --missing`."
        );
        crate::app_calls::record_event(d, task_id, AgentEvent::Error { message });
    }
    Err(format!(
        "The media tools are not ready on this computer: {what}. They cannot be used in this task, and nothing was done. Tell the user: Settings › Media tools (or `craftcrew deps install --missing`) installs what is missing. Do not try to do this work another way."
    ))
}

/// The server for a task that works as `server` says.
fn spec(d: &Daemon, task_id: &str, server: &Server<'_>) -> Result<(ServerSpec, Option<Pack>), String> {
    let mut extra: Vec<(String, String)> = vec![
        ("PYTHONDONTWRITEBYTECODE".into(), "1".into()),
        ("FFMPEG_SKILL_TIMEOUT".into(), TOOL_TIMEOUT_S.to_string()),
        ("FFMPEG_SKILL_MCP_FULL".into(), "1".into()),
    ];
    if let Some(asked) = server.roots {
        let roots = {
            let mut kept = d.media.roots.lock().unwrap_or_else(PoisonError::into_inner);
            let roots = kept.entry(task_id.to_owned()).or_default();
            for root in asked {
                if !roots.contains(root) {
                    roots.push(root.clone());
                }
            }
            roots.clone()
        };
        let joined = std::env::join_paths(&roots).map_err(|e| format!("media tools: the task's folders cannot be named to the tool pack: {e}"))?;
        extra.push(("FFMPEG_SKILL_ROOTS".into(), joined.to_string_lossy().into_owned()));
    }
    let stand_in = std::env::var_os(SERVER_ENV).filter(|v| !v.is_empty());
    let (command, args, pack) = match stand_in {
        Some(program) => (PathBuf::from(program), Vec::new(), None),
        None => {
            let pack = pack(d, task_id)?;
            extra.push(("PATH".into(), deps::media_path(d).to_string_lossy().into_owned()));
            if let Some(model) = deps::find(d, DepId::WhisperModel) {
                extra.push(("FFMPEG_SKILL_ASR_MODEL".into(), model.path.display().to_string()));
            }
            let script = pack.dir.join(rules::FFMPEG_SKILL_SERVER).display().to_string();
            (pack.python.clone(), vec!["-B".to_owned(), script], Some(pack))
        }
    };
    // What the agents get: this process's variables without the ones that would bill an API.
    let base = craftcrew_agents::env::process_env().into_iter().filter(|(name, _)| !OWN_VARS.contains(&name.as_str()));
    let (envs, _) = craftcrew_agents::env::build_agent_env(base, &extra);
    Ok((ServerSpec { command, args, envs, timeout: CALL_TIMEOUT, cwd: Some(server.home.to_path_buf()), clean_env: true }, pack))
}

/// The task's server, made on first use (and again when what it may touch changed).
fn engine(d: &Daemon, task_id: &str, server: &Server<'_>) -> Result<Arc<Mutex<Engine>>, String> {
    let (spec, pack) = spec(d, task_id, server)?;
    std::fs::create_dir_all(server.home).map_err(|e| format!("{}: {e}", server.home.display()))?;
    let mut engines = d.media.engines.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(engine) = engines.get(task_id) {
        // Checked without waiting for a call that runs: a server busy with one is the task's.
        let same = engine.try_lock().map_or(true, |e| e.process.spec() == &spec);
        if same {
            return Ok(Arc::clone(engine));
        }
    }
    // No server is started for a task that has ended: nothing would stop it.
    let ended = d.db.with(|c| craftcrew_core::repo::get_task(c, task_id)).ok().flatten().is_none_or(|t| t.state.is_terminal());
    if ended {
        d.media.roots.lock().unwrap_or_else(PoisonError::into_inner).remove(task_id);
        return Err("This task has ended: the media tools are closed for it.".to_owned());
    }
    log::info!("task {task_id}: media engine: {} {} in {}", spec.command.display(), spec.args.join(" "), server.home.display());
    let fresh = Arc::new(Mutex::new(Engine { process: McpProcess::new(spec), tools: None, pack }));
    engines.insert(task_id.to_owned(), Arc::clone(&fresh));
    Ok(fresh)
}

fn describe(tool: &str, error: McpError) -> String {
    match error {
        McpError::Cancelled => "The task was cancelled; the media tool was stopped.".to_owned(),
        McpError::Timeout(t) => format!(
            "`{tool}` did not finish within {} minutes and was stopped. Do the work in shorter parts (a shorter range, a faster preset), or tell the user.",
            t.as_secs() / 60
        ),
        McpError::Start(e) => format!("The media tools could not be started: {e}. Tell the user (`craftcrew deps check --deep` says what is wrong)."),
        other => format!("media tools: {other}"),
    }
}

/// The media tools (the server's `tools/list`), for `task_id`.
pub fn tools(d: &Daemon, task_id: &str, server: &Server<'_>) -> Result<Vec<Value>, String> {
    let engine = engine(d, task_id, server)?;
    let mut engine = engine.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(tools) = &engine.tools {
        return Ok(tools.clone());
    }
    let tools = engine.process.list_tools().map_err(|e| describe("tools/list", e))?;
    engine.tools = Some(tools.clone());
    Ok(tools)
}

/// Examples of `tool` from the pack's contract (`scripts/_contract.py --json --static --tool
/// <tool>`); `None` for a stand-in server or when the contract does not answer.
pub fn examples(d: &Daemon, task_id: &str, tool: &str) -> Option<Value> {
    let pack = {
        let engines = d.media.engines.lock().unwrap_or_else(PoisonError::into_inner);
        let engine = engines.get(task_id)?.lock().unwrap_or_else(PoisonError::into_inner);
        engine.pack.clone()?
    };
    let script = pack.dir.join("scripts").join("_contract.py").display().to_string();
    let path = deps::media_path(d);
    let envs: [(&str, &std::ffi::OsStr); 2] = [("PYTHONDONTWRITEBYTECODE", "1".as_ref()), ("PATH", path.as_os_str())];
    let out = deps::output_of(&pack.python, &["-B", &script, "--json", "--static", "--tool", tool], &envs, CONTRACT_TIMEOUT)?;
    let contract: Value = serde_json::from_str(&out).ok()?;
    contract.pointer("/tools/0/examples").filter(|e| e.as_array().is_some_and(|a| !a.is_empty())).cloned()
}

/// One call of a media tool, given up when the task is cancelled.
pub fn call(d: &Daemon, task_id: &str, server: &Server<'_>, tool: &str, arguments: &Value) -> Result<ToolResult, String> {
    let engine = engine(d, task_id, server)?;
    let mut engine = engine.lock().unwrap_or_else(PoisonError::into_inner);
    crate::official::watched_call(d, task_id, &format!("media {tool}"), &mut engine.process, tool, arguments, None).map_err(|e| describe(tool, e))
}

/// The task ended: its server goes, with everything it started.
pub fn end(d: &Daemon, task_id: &str) {
    d.media.noticed.lock().unwrap_or_else(PoisonError::into_inner).remove(task_id);
    d.media.roots.lock().unwrap_or_else(PoisonError::into_inner).remove(task_id);
    let Some(engine) = d.media.engines.lock().unwrap_or_else(PoisonError::into_inner).remove(task_id) else { return };
    // A call still running holds the server; it ends by itself when it sees the task's state.
    if let Ok(mut engine) = engine.try_lock() {
        engine.process.kill();
    }
    log::info!("task {task_id}: media engine closed");
}

//! `craftcrew mcp`: CraftCrew itself as an MCP server, for the user's own Claude Code / Claude
//! Desktop (`claude mcp add craftcrew -- craftcrew mcp`). The client hands work to CraftCrew —
//! tasks (with material folders), recipes, transfers — and follows it; CraftCrew's agents do the
//! work in the ArtCraft apps, on the subscription, through the daemon's queue, permissions and
//! approvals, so the client's own conversation stays small.
//!
//! Everything goes to the daemon over its socket (`tasks.*`, `recipes.*`, `transfer`,
//! `approvals.*`, `apps.list`); stdout is the protocol stream, nothing else is written there.
//! The server outlives daemons: after a restart of the daemon the next tool call connects again
//! (`daemon_client::Link`), starting the daemon when none runs.
//!
//! A tool that waits (`wait_seconds`, up to ten minutes) does not hold the server: each call runs
//! on its own thread (`craftcrew_mcp::Server`), `ping` and other tools are answered meanwhile, a
//! request the client cancels ends its wait at once (the work itself goes on), and a request with
//! a progress token is told every few seconds what the work is doing.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use craftcrew_mcp::{Call, CallError, Server, ToolResult, Tools};
use serde_json::{Map, Value, json};

use crate::daemon_client::Link;
use crate::mcp_files;

/// The longest a tool waits for work to end (`wait_seconds`).
pub const MAX_WAIT: Duration = Duration::from_secs(600);
/// How often a waiting tool looks again.
const POLL: Duration = Duration::from_millis(400);
/// Characters of a step's output in `recipe_status`.
const OUTPUT_CHARS: usize = 2000;

const INSTRUCTIONS: &str = "CraftCrew runs Claude Code, Codex and Gemini agents in the user's ArtCraft apps (images, vectors, \
photos, interface design, motion graphics, video, sound, layout, documents, slides, spreadsheets, PDFs, 3D and CAD; \
apps_status lists them) on the user's subscription. Hand it work instead of doing it \
step by step: run_task with a prompt, the apps and optionally folders with the material to work from (absolute paths; the \
agent reads them, results go to the task folder). Then follow it with task_status (wait_seconds up to 600) and get the \
outcome with task_result (final text, files, its result pictures and last screenshot as images). Look at what was made: \
list_sessions, session_files (a session's results by app and version), get_file (an image made small, a video's poster, a \
text). health says why something does not start. A task that waits for approval of a risky action \
shows it in task_status; ask the user, then decide_approval. Recipes are saved multi-step combinations: list_recipes, \
run_recipe, recipe_status. apps_status says which apps are installed and running. A big job can go in phases: \
session_send with plan_first (the agent writes a plan, then each phase stops with a report), follow with session_phases, \
and decide_phase for the plan and each phase — ask the user before deciding, unless they told you to decide.";

pub struct Control {
    /// Connects again by itself when the daemon restarts: this server lives as long as its MCP
    /// client, usually longer than one daemon.
    link: Link,
}

/// Serve until stdin closes.
pub fn serve(link: Link) -> Result<(), String> {
    let mut server = Server::new(Control { link });
    // Tests do not wait five seconds for a progress notification.
    if let Some(ms) = std::env::var("CRAFTCREW_MCP_PROGRESS_MS").ok().and_then(|v| v.parse::<u64>().ok()).filter(|ms| *ms > 0) {
        server = server.with_progress_every(Duration::from_millis(ms));
    }
    server.serve(std::io::stdin().lock(), std::io::stdout()).map_err(|e| format!("mcp: {e}"))
}

fn object(props: Value, required: &[&str]) -> Value {
    json!({"type": "object", "properties": props, "required": required, "additionalProperties": false})
}

const APPS: &[&str] = craftcrew_proto::CraftApp::NAMES;
const MODES: &[&str] = &["read", "standard", "auto", "dangerous"];

fn wait_prop() -> Value {
    json!({"type": "integer", "minimum": 0, "maximum": MAX_WAIT.as_secs(), "description": "Wait up to this many seconds for it to end (or to need an approval); 0 answers at once."})
}

/// The tool definitions.
pub fn definitions() -> Vec<Value> {
    let permission = json!({"type": "string", "enum": MODES, "description": "Permission mode for the agent: read, standard (risky actions ask the user), auto, dangerous (Dangerously skip permissions: nothing is asked). Default: the user's settings."});
    vec![
        json!({"name": "apps_status", "description": "The ArtCraft apps on this computer: installed version, running, control channel.",
            "inputSchema": object(json!({}), &[]), "annotations": {"readOnlyHint": true}}),
        json!({"name": "run_task", "description": "Start a CraftCrew task: an agent does the prompt in the given apps. Returns the task ids (several with mode per_app or agent both); follow with task_status.",
            "inputSchema": object(json!({
                "prompt": {"type": "string", "description": "What to do, as for a person."},
                "apps": {"type": "array", "items": {"type": "string", "enum": APPS}, "description": "The apps to work in."},
                "all_apps": {"type": "boolean", "description": "Every installed app instead of `apps`."},
                "folders": {"type": "array", "items": {"type": "string"}, "description": "Absolute paths of folders with the material to work from (read only; results go to the task folder)."},
                "mode": {"type": "string", "enum": ["single", "per_app"], "description": "single: one agent for all apps (default); per_app: one agent per app, at the same time."},
                "agent": {"type": "string", "enum": ["claude", "codex", "gemini", "both"], "description": "Default: the user's settings. gemini: Google's Antigravity CLI (agy). both: Claude and Codex each do it, in headless sessions."},
                "permission": permission,
                "max_turns": {"type": "integer", "minimum": 1},
                "model": {"type": "string", "description": "Default: the user's [agents.<agent>] model, then the CLI's. With agent both, use models instead."},
                "effort": {"type": "string", "description": "Reasoning effort the model offers (low, medium, high, …). Default: the user's settings, then the CLI's. With agent both, use efforts instead."},
                "models": {"type": "object", "additionalProperties": {"type": "string"}, "description": "One model per agent, e.g. {\"claude\": \"opus\", \"codex\": \"gpt-6-sol\"}."},
                "efforts": {"type": "object", "additionalProperties": {"type": "string"}, "description": "One effort per agent, e.g. {\"codex\": \"high\"}."},
                "input": {"type": "string", "description": "Absolute path of one file to work on: it is copied into each task's folder (the original is not touched)."},
                "wait_seconds": wait_prop(),
            }), &["prompt"])}),
        json!({"name": "task_status", "description": "A task's state, final text or error, its files (subfolders included, as full paths) and screenshots, and the approvals it waits for. A task of a session lists what its message made.",
            "inputSchema": object(json!({"id": {"type": "string"}, "wait_seconds": wait_prop()}), &["id"]), "annotations": {"readOnlyHint": true}}),
        json!({"name": "task_result", "description": "Like task_status, plus what it made as images you can look at: its result pictures (the newest few, made small) and its last screenshot. For one file at another size, or a video's poster: get_file.",
            "inputSchema": object(json!({"id": {"type": "string"}, "max_px": px_prop()}), &["id"]), "annotations": {"readOnlyHint": true}}),
        json!({"name": "continue_task", "description": "Go on with an ended task: the same agent session in the same folder, with a new prompt.",
            "inputSchema": object(json!({"id": {"type": "string"}, "prompt": {"type": "string"},
                "model": {"type": "string", "description": "Another model from here on; default: the task's."},
                "effort": {"type": "string", "description": "Another effort from here on; default: the task's."},
                "wait_seconds": wait_prop()}), &["id", "prompt"])}),
        json!({"name": "cancel_task", "description": "Cancel a queued or running task.",
            "inputSchema": object(json!({"id": {"type": "string"}}), &["id"])}),
        json!({"name": "list_tasks", "description": "The latest tasks, newest first.",
            "inputSchema": object(json!({"limit": {"type": "integer", "minimum": 1, "maximum": 200},
                "state": {"type": "string", "enum": ["queued", "running", "waiting_approval", "done", "failed", "limited", "cancelled"]}}), &[]),
            "annotations": {"readOnlyHint": true}}),
        json!({"name": "list_recipes", "description": "The recipes (built-in and the user's): what each does, its variables and the apps it needs.",
            "inputSchema": object(json!({}), &[]), "annotations": {"readOnlyHint": true}}),
        json!({"name": "run_recipe", "description": "Run a recipe by its key with its variables. Follow with recipe_status.",
            "inputSchema": object(json!({"recipe": {"type": "string"}, "vars": {"type": "object", "additionalProperties": {"type": "string"}},
                "permission": permission, "wait_seconds": wait_prop()}), &["recipe"])}),
        json!({"name": "recipe_status", "description": "A recipe run's steps: state, apps, tasks, output, files; a judge's decision when there is one.",
            "inputSchema": object(json!({"id": {"type": "string"}, "wait_seconds": wait_prop()}), &["id"]), "annotations": {"readOnlyHint": true}}),
        json!({"name": "transfer", "description": "Move the active document of one app into another (exported, then placed into its document or opened as a new one). Returns the transfer task.",
            "inputSchema": object(json!({"from": {"type": "string", "enum": APPS}, "to": {"type": "string", "enum": APPS},
                "format": {"type": "string", "description": "As the source app names it: png, jpg, svg, pdf, …"},
                "as": {"type": "string", "enum": ["place", "open"]},
                "name": {"type": "string", "description": "A file name in the exchange folder instead of <document>-<time>."},
                "with_agent": {"type": "boolean", "description": "Through an agent, even when it could be done without one."},
                "agent": {"type": "string", "enum": ["claude", "codex", "gemini"], "description": "The agent, when one does it. Default: the user's settings."},
                "permission": permission}), &["from", "to", "format", "as"])}),
        json!({"name": "session_send", "description": "Send a message to a CraftCrew session (without `session`: a new one) and wait for its answer. The agent tells talk from work: a question is answered in words and nothing is made; when it is not sure it says what it would make and waits for a yes (`proposed`, with how to say it); when it is work it may first ask a quick quiz (`questions`). With `talk` it only answers. With plan_first the work goes in phases: the agent first writes a plan with no app, then each phase runs and stops with a report (done, not done, files, previews) for a decision (decide_phase); follow that with session_phases. In a session, what a message leaves out (apps, agent, permission, template, talk, plan_first) stays as its last message was sent.",
            "inputSchema": object(json!({
                "prompt": {"type": "string", "description": "What to do, as for a person."},
                "session": {"type": "string", "description": "The session to go on with; none: a new one."},
                "apps": {"type": "array", "items": {"type": "string", "enum": APPS}, "description": "The apps the agent may use; left out: the session's, else every installed one; []: every installed one."},
                "folders": {"type": "array", "items": {"type": "string"}, "description": "Absolute paths of folders with the material to work from."},
                "agent": {"type": "string", "enum": ["claude", "codex", "gemini"], "description": "Default: the session's, else the user's settings."},
                "permission": permission,
                "template": {"type": "string", "description": "A prompt template's id (`craftcrew templates list`): the session's work goes with its brief from this message on; \"\" takes it off. One made for phases turns plan_first on unless plan_first is false."},
                "talk": {"type": "boolean", "description": "Talk only: the agent answers in words, read only and with no app's tools; nothing is made or changed. The session stays so until talk is false."},
                "plan_first": {"type": "boolean", "description": "Work in phases: a plan first, then each phase waits for a decision."},
                "auto_accept": {"type": "boolean", "description": "With plan_first: the plan and every phase that ends well are approved by themselves. Default: the user's settings."},
                "auto_next": {"type": "boolean", "description": "With plan_first: after an approval the next phase starts by itself. Default: the user's settings."},
                "wait_seconds": {"type": "integer", "minimum": 0, "maximum": MAX_WAIT.as_secs(), "description": "Wait up to this many seconds for the message to end (with plan_first: for the work to stop at a decision or end)."},
            }), &["prompt"])}),
        json!({"name": "session_message", "description": "A session's message as one thing, however many agents did it: whether it has answered, its answer, and what to do next (answer its questions, say yes to what it offered, send the next message). `task`: any task of the message (session_send returns one); none: the session's last message.",
            "inputSchema": object(json!({"session": {"type": "string"}, "task": {"type": "string"}, "wait_seconds": {"type": "integer", "minimum": 0, "maximum": MAX_WAIT.as_secs(),
                "description": "Wait up to this many seconds for the answer."}}), &["session"])}),
        json!({"name": "session_phases", "description": "A session's work in phases: its state, the plan, every phase with its latest report (files and previews as full paths), why an automatic run stopped, and what is to be decided.",
            "inputSchema": object(json!({"session": {"type": "string"}, "wait_seconds": {"type": "integer", "minimum": 0, "maximum": MAX_WAIT.as_secs(),
                "description": "Wait up to this many seconds for the work to stop at a decision or end."}}), &["session"]),
            "annotations": {"readOnlyHint": true}}),
        json!({"name": "decide_phase", "description": "Decide on the plan or a phase of a session's work in phases: approve, improve (with a comment saying what should change) or decline; an approved phase can still be improved or declined, which runs the phases that build on it again. `next` starts the next phase when Auto-next is off. Ask the user before deciding, unless they told you to decide.",
            "inputSchema": object(json!({
                "session": {"type": "string"},
                "target": {"description": "\"plan\" or a phase's number.", "oneOf": [{"type": "string", "enum": ["plan"]}, {"type": "integer", "minimum": 1}]},
                "decision": {"type": "string", "enum": ["approve", "improve", "decline", "next"]},
                "comment": {"type": "string", "description": "What should change; needed with improve."},
                "wait_seconds": {"type": "integer", "minimum": 0, "maximum": MAX_WAIT.as_secs(), "description": "Wait up to this many seconds for the work to stop again at a decision or end."},
            }), &["session", "decision"])}),
        json!({"name": "list_approvals", "description": "Risky actions waiting for the user's approval.",
            "inputSchema": object(json!({}), &[]), "annotations": {"readOnlyHint": true}}),
        json!({"name": "decide_approval", "description": "Answer an approval request, as the user decided: approve, deny, always (every risky action for the rest of that task), or always_command (this one command from now on, in every task: the user reviewed it).",
            "inputSchema": object(json!({"id": {"type": "integer"}, "decision": {"type": "string", "enum": ["approve", "deny", "always", "always_command"]}}), &["id", "decision"])}),
        json!({"name": "list_sessions", "description": "The user's CraftCrew sessions, the latest first: id, title, folder, how many messages, whether one is working, and where its work in phases stands.",
            "inputSchema": object(json!({"limit": {"type": "integer", "minimum": 1, "maximum": 200}}), &[]), "annotations": {"readOnlyHint": true}}),
        json!({"name": "session_files", "description": "What a session's messages made, from its results: per message, grouped by app and version, each file with its full path, kind (image, video, audio, document, project) and size. Look at one with get_file.",
            "inputSchema": object(json!({"session": {"type": "string"},
                "message": {"description": "Only this message: its number in the session, or the id of one of its tasks. Default: every message.", "oneOf": [{"type": "integer", "minimum": 1}, {"type": "string"}]}}), &["session"]),
            "annotations": {"readOnlyHint": true}}),
        json!({"name": "get_file", "description": "Look at a file a task or session made (a full path inside the CraftCrew workspace, as session_files, task_status and session_phases give it). An image comes as an image, made small; a video as its poster frame with its size, length and codecs; a sound with its length; a small text file with its text; anything else with its path and size.",
            "inputSchema": object(json!({"path": {"type": "string", "description": "Absolute path of the file."}, "max_px": px_prop()}), &["path"]),
            "annotations": {"readOnlyHint": true}}),
        json!({"name": "list_templates", "description": "The prompt templates (briefs for common jobs: an ad, a logo set, a video edit), for `template` of session_send: id, name, category, what it is for.",
            "inputSchema": object(json!({"search": {"type": "string", "description": "Only templates with these words in their id, name, category or description."}}), &[]),
            "annotations": {"readOnlyHint": true}}),
        json!({"name": "list_skills", "description": "The skills CraftCrew's agents work with (how to do a kind of job well): name, what it is for, built-in or the user's, enabled or not. An agent gets the ones its task needs by itself.",
            "inputSchema": object(json!({}), &[]), "annotations": {"readOnlyHint": true}}),
        json!({"name": "narrate", "description": "Speak a text with the user's narrator (voice-over for a video): returns the sound file, its length and, when the voice gives them, subtitles. Without voice or language: the user's settings.",
            "inputSchema": object(json!({"text": {"type": "string"},
                "name": {"type": "string", "description": "The file's name without its extension; default: from the text."},
                "provider": {"type": "string", "enum": craftcrew_proto::TtsProvider::NAMES},
                "voice": {"type": "string"}, "language": {"type": "string", "description": "A locale (bs-BA, en-US) or a language (en)."}}), &["text"])}),
        json!({"name": "app_screenshot", "description": "A picture of an app's window as it is now (the app must be running with its control channel: apps_status), made small.",
            "inputSchema": object(json!({"app": {"type": "string", "enum": APPS}, "max_px": px_prop()}), &["app"]), "annotations": {"readOnlyHint": true}}),
        json!({"name": "health", "description": "Whether CraftCrew can work: each agent (installed, signed in through the subscription), the apps, the settings file, the narrator, and the programs media work depends on (FFmpeg and the like). Ask this first when something does not start.",
            "inputSchema": object(json!({}), &[]), "annotations": {"readOnlyHint": true}}),
    ]
}

/// A message's progress (`MessageAnswer.progress`, `SessionSummary.progress`) with `lines`: the
/// same words `craftcrew session list` prints under a session that works. `None`: no progress.
fn progress_of(progress: &Value) -> Option<Value> {
    let read: craftcrew_proto::progress::MessageProgress = serde_json::from_value(progress.clone()).ok()?;
    let mut out = progress.clone();
    out["lines"] = json!(read.lines());
    Some(out)
}

fn px_prop() -> Value {
    json!({"type": "integer", "minimum": mcp_files::MIN_PX, "maximum": mcp_files::MAX_PX,
        "description": format!("The longer side of a picture in pixels; default {}. A picture still too heavy for one answer is made smaller again.", mcp_files::DEFAULT_PX)})
}

fn text(v: &Value) -> ToolResult {
    ToolResult::text(serde_json::to_string_pretty(v).unwrap_or_else(|_| v.to_string()))
}

fn str_arg<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
    args.get(key).and_then(Value::as_str).filter(|s| !s.trim().is_empty())
}

fn need<'a>(args: &'a Value, key: &str) -> Result<&'a str, String> {
    str_arg(args, key).ok_or_else(|| format!("missing `{key}`"))
}

fn wait_of(args: &Value) -> Duration {
    Duration::from_secs(args.get("wait_seconds").and_then(Value::as_u64).unwrap_or(0)).min(MAX_WAIT)
}

/// `~/…` against the user's home.
fn expand(path: &str) -> PathBuf {
    match (path.strip_prefix("~/"), std::env::var_os("HOME")) {
        (Some(rest), Some(home)) => PathBuf::from(home).join(rest),
        _ => PathBuf::from(path),
    }
}

/// The screenshots of a task folder, oldest first.
fn screenshots_of(workdir: &Path) -> Vec<PathBuf> {
    let mut found: Vec<(std::time::SystemTime, PathBuf)> = std::fs::read_dir(workdir.join("screenshots"))
        .map(|r| {
            r.filter_map(Result::ok)
                .filter(|e| !e.file_name().to_string_lossy().starts_with('.'))
                .filter(|e| e.path().is_file())
                .map(|e| (e.metadata().and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH), e.path()))
                .collect()
        })
        .unwrap_or_default();
    found.sort();
    found.into_iter().map(|(_, p)| p).collect()
}

/// The pictures of a task's result shown by `task_result`, at most.
const RESULT_PICTURES: usize = 4;

/// What a file is, by its name (`craftcrew_proto::results::FileKind`), as the tools name it.
fn kind_of(path: &Path) -> craftcrew_proto::results::FileKind {
    craftcrew_proto::results::FileKind::of(&path.to_string_lossy())
}

impl Control {
    fn ask(&self, method: &str, params: Value) -> Result<Value, String> {
        self.link.request(method, params)
    }

    /// A task as the client needs it: state, outcome, files, screenshots, approvals.
    fn status(&self, id: &str) -> Result<(Value, Vec<PathBuf>), String> {
        let info = self.ask("tasks.get", json!({"id": id}))?;
        let id = info["id"].as_str().unwrap_or(id).to_owned();
        let workdir = PathBuf::from(info["workdir"].as_str().unwrap_or_default());
        let (files, more) = self.task_files(&id, info["session"].as_str(), &workdir);
        let shots = screenshots_of(&workdir);
        let approvals: Vec<Value> = self
            .ask("approvals.list", json!({"task_id": id}))?
            .as_array()
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .filter(|a| a["decision"].is_null())
            .map(|a| json!({"id": a["id"], "app": a["app"], "action": a["action"], "reason": a["reason"]}))
            .collect();
        let mut out = json!({
            "id": id, "state": info["state"], "title": info["title"], "apps": info["apps"], "agent": info["agent"],
            "permission": info["permission"], "workdir": info["workdir"],
            "files": files.iter().map(|p| p.display().to_string()).collect::<Vec<_>>(),
            "screenshots": shots.iter().map(|p| p.display().to_string()).collect::<Vec<_>>(),
        });
        if more {
            out["files_more"] = json!(format!("only the first {} files are listed", mcp_files::MAX_FILES));
        }
        if let Some(session) = info["session"].as_str() {
            out["session"] = json!(session);
        }
        for key in ["final_text", "error", "folders", "parent"] {
            if !info[key].is_null() && info[key] != json!([]) {
                out[key] = info[key].clone();
            }
        }
        // A part of a session's message that still works: how far the message is.
        if let Some(session) = info["session"].as_str()
            && !matches!(info["state"].as_str(), Some("done" | "failed" | "cancelled"))
            && let Ok(answer) = self.ask("sessions.answer", json!({"id": session, "task": id}))
            && let Some(progress) = progress_of(&answer["progress"])
        {
            out["progress"] = progress;
        }
        if !approvals.is_empty() {
            out["waiting_for_approval"] = json!(approvals);
            out["hint"] = json!("Ask the user, then decide_approval with their answer.");
        }
        Ok((out, shots))
    }

    /// The files a task made, as full paths, and whether there are more than are listed. A task
    /// of a session works in the session's folder, which holds every message's files: its own are
    /// the ones in its message's results. Any other task: its folder, subfolders included.
    fn task_files(&self, id: &str, session: Option<&str>, workdir: &Path) -> (Vec<PathBuf>, bool) {
        if let Some(session) = session
            && let Ok(results) = self.ask("sessions.results", json!({"id": session, "message": id}))
        {
            let files: Vec<PathBuf> = results["manifests"]
                .as_array()
                .into_iter()
                .flatten()
                .flat_map(|m| m["files"].as_array().into_iter().flatten())
                .filter_map(|f| f["path"].as_str())
                .map(|rel| workdir.join(rel))
                .collect();
            let more = files.len() > mcp_files::MAX_FILES;
            return (files.into_iter().take(mcp_files::MAX_FILES).collect(), more);
        }
        mcp_files::files_under(workdir, &["screenshots"])
    }

    /// Until the task ends or waits for an approval, at most `wait`, or until the client cancels
    /// the request (then with the task as it stands: the task itself goes on).
    fn wait_task(&self, id: &str, wait: Duration, call: &Call) -> Result<(Value, Vec<PathBuf>), String> {
        let started = Instant::now();
        loop {
            let (status, shots) = self.status(id)?;
            let state = status["state"].as_str().unwrap_or_default();
            let settled = matches!(state, "done" | "failed" | "cancelled" | "limited" | "waiting_approval");
            if settled || started.elapsed() >= wait {
                return Ok((status, shots));
            }
            call.progress(format!("task {}: {state}, {} s", status["id"].as_str().unwrap_or(id), started.elapsed().as_secs()));
            if !call.sleep(POLL) {
                return Ok((status, shots));
            }
        }
    }

    /// A session's message as one thing, after waiting up to `wait` for its answer: a crew's plan,
    /// steps and answer are one message. With what to do next: answer its questions, say yes to
    /// what it offered, or send the next message.
    fn message(&self, session: &str, task: &str, wait: Duration, call: &Call) -> Result<Value, String> {
        let started = Instant::now();
        let mut answer = loop {
            let answer = self.ask("sessions.answer", json!({"id": session, "task": task}))?;
            let waits_for_approval = answer["tasks"].as_array().is_some_and(|t| t.iter().any(|t| t["state"] == "waiting_approval"));
            if answer["open"] != true || waits_for_approval || started.elapsed() >= wait {
                break answer;
            }
            // What it is doing, as `craftcrew session list` says it.
            let doing = progress_of(&answer["progress"])
                .and_then(|p| p["lines"].as_array().and_then(|l| l.last().and_then(Value::as_str).map(str::to_owned)));
            call.progress(format!("session {session}: {}, {} s", doing.as_deref().unwrap_or("the agent is working"), started.elapsed().as_secs()));
            if !call.sleep(POLL) {
                break answer;
            }
        };
        // How far it is: the data, and the same in lines.
        if let Some(progress) = progress_of(&answer["progress"]) {
            answer["progress"] = progress;
        }
        let said = answer["text"].as_str().unwrap_or_default().to_owned();
        let next = if answer["open"] == true {
            "Still working: session_message with this session and wait_seconds to follow.".to_owned()
        } else if let Some(quiz) = craftcrew_proto::questions::parse(&said) {
            answer["questions"] = serde_json::to_value(&quiz).unwrap_or_default();
            "The agent asks before it starts: answer with session_send to the same session (ask the user unless they told you to decide).".to_owned()
        } else if let Some(offer) = craftcrew_proto::proposal::parse(&said) {
            answer["proposed"] = json!(offer.work);
            format!(
                "Nothing was started: the agent offers to do this. To start it, session_send to the same session with the prompt \"{}\".",
                craftcrew_proto::proposal::GO
            )
        } else {
            "session_send with `session` for the next message.".to_owned()
        };
        answer["next"] = json!(next);
        if let Some(obj) = answer.as_object_mut() {
            obj.remove("tasks");
        }
        Ok(answer)
    }

    fn tasks_answer(&self, tasks: &Value, wait: Duration, call: &Call) -> Result<ToolResult, String> {
        let ids: Vec<String> = tasks.as_array().into_iter().flatten().filter_map(|t| t["id"].as_str().map(str::to_owned)).collect();
        let started = Instant::now();
        let mut out = Vec::new();
        for id in &ids {
            let left = wait.saturating_sub(started.elapsed());
            out.push(self.wait_task(id, left, call)?.0);
        }
        let mut answer = json!({"tasks": out});
        if out.iter().any(|t| !matches!(t["state"].as_str(), Some("done" | "failed" | "cancelled"))) {
            answer["next"] = json!("task_status with wait_seconds to follow; task_result for the outcome.");
        }
        Ok(text(&answer))
    }

    fn run_task(&self, args: &Value, call: &Call) -> Result<ToolResult, String> {
        let prompt = need(args, "prompt")?;
        let apps: Vec<Value> = if args.get("all_apps").and_then(Value::as_bool).unwrap_or(false) {
            self.ask("apps.list", json!(null))?
                .as_array()
                .into_iter()
                .flatten()
                .filter(|a| a["installed"] == true)
                .map(|a| a["app"].clone())
                .collect()
        } else {
            args.get("apps").and_then(Value::as_array).cloned().unwrap_or_default()
        };
        if apps.is_empty() {
            return Ok(ToolResult::error("name the apps (`apps`) or set `all_apps`; apps_status says which are installed"));
        }
        let folders: Vec<String> = args
            .get("folders")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(|f| expand(f).display().to_string())
            .collect();
        let mut spec = json!({"prompt": prompt, "apps": apps, "folders": folders, "batch_id": format!("m{:x}", craftcrew_core::db::now_ms())});
        match str_arg(args, "agent") {
            Some("both") => spec["both"] = json!(true),
            Some(agent) => spec["agent"] = json!(agent),
            None => {}
        }
        for key in ["mode", "permission", "model", "effort"] {
            if let Some(v) = str_arg(args, key) {
                spec[key] = json!(v);
            }
        }
        // One per agent (agent both): the daemon takes `model` / `effort` as an object too.
        for (key, into) in [("models", "model"), ("efforts", "effort")] {
            if let Some(map) = args.get(key).filter(|v| v.is_object()) {
                spec[into] = map.clone();
            }
        }
        if let Some(n) = args.get("max_turns").and_then(Value::as_u64) {
            spec["max_turns"] = json!(n);
        }
        if let Some(input) = str_arg(args, "input") {
            spec["input"] = json!(expand(input).display().to_string());
        }
        match self.ask("tasks.enqueue", spec) {
            Ok(enqueued) => {
                let mut answer = self.tasks_answer(&enqueued["tasks"], wait_of(args), call)?;
                if let Some(warnings) = enqueued["warnings"].as_array().filter(|w| !w.is_empty()) {
                    answer.content.push(json!({"type": "text", "text": format!("warnings: {}", Value::Array(warnings.clone()))}));
                }
                Ok(answer)
            }
            Err(e) => Ok(ToolResult::error(e)),
        }
    }

    /// The task as `task_status` gives it, then what it made to look at: its result pictures (the
    /// newest [`RESULT_PICTURES`]) and its last screenshot, each made small. A caption before each
    /// picture says which file it is.
    fn task_result(&self, args: &Value) -> Result<ToolResult, String> {
        let (mut status, shots) = self.status(need(args, "id")?)?;
        let max_px = mcp_files::px(args.get("max_px").and_then(Value::as_u64));
        let mut pictures: Vec<(std::time::SystemTime, PathBuf)> = status["files"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(PathBuf::from)
            .filter(|p| kind_of(p) == craftcrew_proto::results::FileKind::Image)
            .map(|p| (std::fs::metadata(&p).and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH), p))
            .collect();
        pictures.sort();
        let left_out = pictures.len().saturating_sub(RESULT_PICTURES);
        let mut blocks = Vec::new();
        let mut shown = Vec::new();
        for path in pictures.into_iter().skip(left_out).map(|(_, p)| p).chain(shots.last().cloned()) {
            // A picture this reader cannot open (an SVG, a damaged file) is still in `files`.
            if let Ok(picture) = mcp_files::picture(&path, max_px, mcp_files::PICTURE_BYTES) {
                blocks.push(json!({"type": "text", "text": format!("{} ({}×{}, shown at {}×{}):", path.display(), picture.original.0, picture.original.1, picture.width, picture.height)}));
                blocks.push(picture.block());
                shown.push(path.display().to_string());
            }
        }
        status["shown"] = json!(shown);
        if left_out > 0 {
            status["hint"] = json!(format!("{left_out} older pictures are not shown: get_file with a path from `files` shows any of them."));
        }
        let mut result = text(&status);
        result.content.extend(blocks);
        Ok(result)
    }

    fn list_sessions(&self, args: &Value) -> Result<ToolResult, String> {
        let limit = usize::try_from(args.get("limit").and_then(Value::as_u64).unwrap_or(30)).unwrap_or(30);
        let list = self.ask("sessions.list", json!(null))?;
        let mut sessions: Vec<&Value> = list.as_array().into_iter().flatten().collect();
        sessions.sort_by_key(|s| std::cmp::Reverse(s["updated_at"].as_i64().unwrap_or(0)));
        let out: Vec<Value> = sessions
            .into_iter()
            .take(limit)
            .map(|s| {
                let mut one = json!({"session": s["id"], "title": s["title"], "workdir": s["workdir"], "messages": s["message_count"],
                    "state": s["state"], "agent": s["agent"], "updated_at": s["updated_at"]});
                // A session that works: how far its last message is (`session_message` has the parts).
                if let Some(progress) = progress_of(&s["progress"]) {
                    one["progress"] = json!({"done": progress["done"], "total": progress["total"], "lines": progress["lines"]});
                }
                if !s["project"].is_null() {
                    one["phases"] = json!({"state": s["project"]["state"], "current": s["project"]["current"], "count": s["project"]["phases"].as_array().map_or(0, Vec::len)});
                }
                one
            })
            .collect();
        Ok(text(&json!({"sessions": out, "next": "session_files for what a session made; session_send with `session` to go on with one."})))
    }

    /// What a session's messages made, per message and grouped by app and version (then the
    /// other folders), with full paths.
    fn session_files(&self, args: &Value) -> Result<ToolResult, String> {
        let session = need(args, "session")?;
        let mut req = json!({"id": session});
        if let Some(message) = args.get("message").filter(|m| m.is_string() || m.is_u64()) {
            req["message"] = message.clone();
        }
        let results = self.ask("sessions.results", req)?;
        let workdir = self
            .ask("sessions.list", json!(null))?
            .as_array()
            .into_iter()
            .flatten()
            .find(|s| s["id"] == results["session"])
            .and_then(|s| s["workdir"].as_str().map(PathBuf::from))
            .ok_or_else(|| format!("no session \"{session}\""))?;
        let mut messages = Vec::new();
        let mut count = 0_usize;
        for manifest in results["manifests"].as_array().into_iter().flatten() {
            // Groups in the order the files come (sorted by path): `<app>/v<K>`, else the top folder.
            let mut groups: Vec<(String, Value, Vec<Value>)> = Vec::new();
            for f in manifest["files"].as_array().into_iter().flatten() {
                let rel = f["path"].as_str().unwrap_or_default();
                let (key, head) = match (f["app"].as_str(), f["version"].as_u64()) {
                    (Some(app), Some(version)) => (format!("{app}/v{version}"), json!({"app": app, "version": version})),
                    _ => {
                        let folder = rel.split_once('/').map_or("", |(top, _)| top).to_owned();
                        (folder.clone(), json!({"folder": folder}))
                    }
                };
                let mut file = json!({"path": workdir.join(rel).display().to_string(), "kind": f["kind"], "bytes": f["bytes"], "role": f["role"]});
                if f["named"] == true {
                    file["named_by_the_agent"] = json!(true);
                }
                count += 1;
                match groups.iter_mut().find(|(k, _, _)| *k == key) {
                    Some((_, _, files)) => files.push(file),
                    None => groups.push((key, head, vec![file])),
                }
            }
            let groups: Vec<Value> = groups
                .into_iter()
                .map(|(_, mut head, files)| {
                    head["files"] = json!(files);
                    head
                })
                .collect();
            messages.push(json!({"message": manifest["message"], "tasks": manifest["tasks"], "groups": groups}));
        }
        let mut out = json!({"session": results["session"], "workdir": workdir.display().to_string(), "files": count, "messages": messages});
        out["next"] = json!(if count == 0 {
            "No message of this session has made files yet (or it is still working: session_message)."
        } else {
            "get_file with a path shows an image, a video's poster, or a text."
        });
        Ok(text(&out))
    }

    /// One file of the workspace, in the form its kind can be looked at.
    fn get_file(&self, args: &Value) -> Result<ToolResult, String> {
        use craftcrew_proto::results::FileKind;
        let asked = expand(need(args, "path")?);
        let path = mcp_files::in_workspace(&asked)?;
        let max_px = mcp_files::px(args.get("max_px").and_then(Value::as_u64));
        let meta = std::fs::metadata(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let kind = kind_of(&path);
        let mut out = json!({"path": path.display().to_string(), "kind": kind, "bytes": meta.len()});
        if let Some(modified) = meta.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()) {
            out["modified"] = json!(craftcrew_core::time::utc_minute(i64::try_from(modified.as_millis()).unwrap_or(i64::MAX)));
        }
        let mut blocks = Vec::new();
        match kind {
            FileKind::Image => match mcp_files::picture(&path, max_px, mcp_files::PICTURE_BYTES) {
                Ok(picture) => {
                    out["width"] = json!(picture.original.0);
                    out["height"] = json!(picture.original.1);
                    out["shown"] = json!({"width": picture.width, "height": picture.height, "type": picture.mime});
                    blocks.push(picture.block());
                }
                // A vector or a format this reader does not open: its text when it is small.
                Err(e) => {
                    out["not_shown"] = json!(e);
                    if let Some(text) = mcp_files::text_of(&path, meta.len()) {
                        out["text"] = json!(text);
                    }
                }
            },
            FileKind::Video | FileKind::Audio => {
                match self.ask("media.info", json!({"path": path})) {
                    Ok(info) => out["media"] = info,
                    Err(e) => out["media_error"] = json!(e),
                }
                if kind == FileKind::Video {
                    // The poster is a frame the daemon keeps as a PNG; made small like any picture.
                    let poster = self
                        .ask("media.poster", json!({"path": path, "max_px": max_px}))
                        .and_then(|p| p["png_path"].as_str().map(PathBuf::from).ok_or_else(|| "no poster was made".to_owned()))
                        .and_then(|png| mcp_files::picture(&png, max_px, mcp_files::PICTURE_BYTES));
                    match poster {
                        Ok(picture) => {
                            out["poster"] = json!({"width": picture.width, "height": picture.height, "type": picture.mime});
                            blocks.push(picture.block());
                        }
                        Err(e) => out["poster_error"] = json!(e),
                    }
                }
            }
            FileKind::Document | FileKind::Project | FileKind::Other => {
                if let Some(text) = mcp_files::text_of(&path, meta.len()) {
                    out["text"] = json!(text);
                } else if kind == FileKind::Document {
                    out["hint"] = json!(format!("Not shown: not plain text, or over {} KiB. The file is at `path`.", mcp_files::TEXT_BYTES / 1024));
                }
            }
        }
        let mut result = text(&out);
        result.content.extend(blocks);
        Ok(result)
    }

    fn list_templates(&self, args: &Value) -> Result<ToolResult, String> {
        let words: Vec<String> =
            str_arg(args, "search").map(|s| s.to_lowercase().split_whitespace().map(str::to_owned).collect()).unwrap_or_default();
        let list = self.ask("templates.list", json!(null))?;
        let out: Vec<Value> = list
            .as_array()
            .into_iter()
            .flatten()
            .filter(|t| {
                let hay =
                    ["id", "name", "category", "description"].iter().filter_map(|k| t[*k].as_str()).collect::<Vec<_>>().join(" ").to_lowercase();
                words.iter().all(|w| hay.contains(w))
            })
            .map(|t| {
                let mut one = json!({"template": t["id"], "name": t["name"], "category": t["category"], "description": t["description"]});
                for key in ["apps", "phases", "builtin"] {
                    if !t[key].is_null() {
                        one[key] = t[key].clone();
                    }
                }
                one
            })
            .collect();
        Ok(text(&json!({"templates": out, "next": "session_send with `template` works with one."})))
    }

    fn list_skills(&self) -> Result<ToolResult, String> {
        let list = self.ask("skills.list", json!(null))?;
        let out: Vec<Value> = list
            .as_array()
            .into_iter()
            .flatten()
            .map(|k| json!({"skill": k["name"], "description": k["description"], "builtin": k["builtin"], "enabled": k["enabled"]}))
            .collect();
        Ok(text(&json!(out)))
    }

    fn narrate(&self, args: &Value) -> Result<ToolResult, String> {
        let mut req = json!({"text": need(args, "text")?});
        for key in ["name", "provider", "voice", "language"] {
            if let Some(v) = str_arg(args, key) {
                req[key] = json!(v);
            }
        }
        // The daemon's answer as it is: the sound, the subtitles, the length, the voice, a note.
        self.ask("tts.say", req).map(|said| text(&said))
    }

    fn app_screenshot(&self, args: &Value) -> Result<ToolResult, String> {
        let app = need(args, "app")?;
        let max_px = mcp_files::px(args.get("max_px").and_then(Value::as_u64));
        let shot = self.ask("app.screenshot", json!({"app": app}))?;
        let path = PathBuf::from(shot["path"].as_str().ok_or("the app made no screenshot")?);
        let picture = mcp_files::picture(&path, max_px, mcp_files::PICTURE_BYTES)?;
        let mut result = text(&json!({"app": app, "path": path.display().to_string(), "width": picture.original.0, "height": picture.original.1,
            "shown": {"width": picture.width, "height": picture.height, "type": picture.mime}}));
        result.content.push(picture.block());
        Ok(result)
    }

    /// `doctor`, as the model needs it: what works, what does not and what to do about it. Parts
    /// of the report this version does not name (added by a newer daemon) are passed on as they are.
    fn health(&self) -> Result<ToolResult, String> {
        // Names only: the values (keys) never leave this process.
        let env: Vec<String> = std::env::vars_os().map(|(name, _)| name.to_string_lossy().into_owned()).collect();
        let report = self.ask("doctor", json!({"env": env}))?;
        let agents: Vec<Value> = report["agents"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|a| {
                let mut one = json!({"agent": a["agent"], "installed": !a["path"].is_null(), "version": a["version"], "sign_in": a["login"]});
                if !a["problem"].is_null() {
                    one["problem"] = a["problem"].clone();
                }
                one
            })
            .collect();
        let apps: Vec<Value> = report["apps"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|a| a["installed"] == true)
            .map(|a| json!({"app": a["app"], "version": a["version"], "state": a["state"], "running": a["running"]}))
            .collect();
        let settings: craftcrew_proto::settings::SettingsHealth = serde_json::from_value(report["settings"].clone()).unwrap_or_default();
        let mut problems: Vec<String> = settings.lines();
        problems.extend(
            report["agents"].as_array().into_iter().flatten().filter_map(|a| Some(format!("{}: {}", a["agent"].as_str()?, a["problem"].as_str()?))),
        );
        // The programs media work needs (`craftcrew deps`): a required one that cannot be used is a
        // problem, with how to get it; an optional one only says so in its row.
        let install = |row: &Value| row["recipe"]["command"].as_str().or_else(|| row["recipe"]["summary"].as_str()).map(str::to_owned);
        let deps: Vec<Value> = report["deps"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|row| {
                let mut one = json!({"id": row["id"], "title": row["title"], "state": row["state"], "optional": row["optional"]});
                for key in ["version", "path", "problem"] {
                    if !row[key].is_null() {
                        one[key] = row[key].clone();
                    }
                }
                if row["state"] != "ok"
                    && let Some(how) = install(row)
                {
                    one["install"] = json!(how);
                }
                one
            })
            .collect();
        problems.extend(report["deps"].as_array().into_iter().flatten().filter(|row| row["optional"] != true && row["state"] != "ok").map(|row| {
            let what = row["problem"].as_str().map_or_else(|| row["state"].as_str().unwrap_or("not usable").replace('_', " "), str::to_owned);
            let how = install(row).map(|how| format!(" To have it: {how}")).unwrap_or_default();
            format!("{}: {what}.{how}", row["title"].as_str().or_else(|| row["id"].as_str()).unwrap_or("a media tool"))
        }));
        let mut out = json!({"ok": problems.is_empty(), "problems": problems, "agents": agents, "apps": apps, "deps": deps});
        if let Some(object) = report.as_object() {
            for (key, value) in object {
                // Shown above, or of no use to a model (the update cache, variable names).
                if !["agents", "apps", "settings", "deps", "updates", "shell_api_vars", "daemon_api_vars"].contains(&key.as_str()) && !value.is_null()
                {
                    out[key] = value.clone();
                }
            }
        }
        Ok(text(&out))
    }

    fn list_recipes(&self) -> Result<ToolResult, String> {
        let list = self.ask("recipes.list", json!(null))?;
        let out: Vec<Value> = list
            .as_array()
            .into_iter()
            .flatten()
            .map(|r| {
                json!({"recipe": r["key"], "name": r["name"], "description": r["description"], "builtin": r["builtin"], "apps": r["apps"],
                    "not_installed": r["missing"], "vars": r["vars"], "steps": r["steps"].as_array().map_or(0, Vec::len),
                    "errors": r["errors"]})
            })
            .collect();
        Ok(text(&json!(out)))
    }

    fn run_recipe(&self, args: &Value, call: &Call) -> Result<ToolResult, String> {
        let key = need(args, "recipe")?;
        let list = self.ask("recipes.list", json!(null))?;
        let Some(entry) = list.as_array().into_iter().flatten().find(|r| r["key"] == key || r["name"] == key) else {
            let keys: Vec<&str> = list.as_array().into_iter().flatten().filter_map(|r| r["key"].as_str()).collect();
            return Ok(ToolResult::error(format!("no recipe \"{key}\" (there are: {})", keys.join(", "))));
        };
        let path = if entry["builtin"] == true {
            format!("built-in: {}.toml", entry["key"].as_str().unwrap_or(key))
        } else {
            entry["origin"].as_str().unwrap_or_default().to_owned()
        };
        let mut req = json!({"source": entry["source"], "path": path, "vars": args.get("vars").cloned().unwrap_or_else(|| json!({}))});
        if let Some(p) = str_arg(args, "permission") {
            req["permission"] = json!(p);
        }
        match self.ask("recipes.run", req) {
            Ok(run) => self.recipe_answer(run["id"].as_str().unwrap_or_default(), wait_of(args), call),
            Err(e) => Ok(ToolResult::error(e)),
        }
    }

    fn recipe_answer(&self, id: &str, wait: Duration, call: &Call) -> Result<ToolResult, String> {
        let started = Instant::now();
        let run = loop {
            let run = self.ask("recipes.get", json!({"id": id}))?;
            let state = run["state"].as_str().unwrap_or_default();
            if matches!(state, "done" | "failed" | "cancelled" | "waiting_approval") || started.elapsed() >= wait {
                break run;
            }
            let done = run["steps"].as_array().map_or(0, |steps| steps.iter().filter(|s| s["state"] == "done").count());
            let all = run["steps"].as_array().map_or(0, Vec::len);
            call.progress(format!(
                "recipe {}: {state}, {done} of {all} steps done, {} s",
                run["name"].as_str().unwrap_or(id),
                started.elapsed().as_secs()
            ));
            if !call.sleep(POLL) {
                break run;
            }
        };
        let steps: Vec<Value> = run["steps"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|s| {
                let output: Option<String> = s["output"].as_str().map(|o| o.chars().take(OUTPUT_CHARS).collect());
                json!({"step": s["id"], "kind": s["kind"], "state": s["state"], "apps": s["apps"], "tasks": s["tasks"],
                    "output": output, "files": s["files"], "error": s["error"]})
            })
            .collect();
        let verdict = run["steps"]
            .as_array()
            .into_iter()
            .flatten()
            .rev()
            .filter(|s| s["state"] == "done")
            .find_map(|s| craftcrew_proto::ipc::RecipeVerdict::parse(s["output"].as_str()?));
        let mut out = json!({"id": run["id"], "name": run["name"], "state": run["state"], "error": run["error"], "steps": steps});
        if let Some(v) = verdict {
            out["judge"] = json!({"winner": v.winner, "reasons": v.reasons});
        }
        Ok(text(&out))
    }

    fn transfer(&self, args: &Value) -> Result<ToolResult, String> {
        let mut req = json!({"from": need(args, "from")?, "to": need(args, "to")?, "format": need(args, "format")?, "as": need(args, "as")?,
            "with_agent": args.get("with_agent").and_then(Value::as_bool).unwrap_or(false)});
        for key in ["name", "agent", "permission"] {
            if let Some(v) = str_arg(args, key) {
                req[key] = json!(v);
            }
        }
        match self.ask("transfer", req) {
            Ok(started) => Ok(text(&json!({"task": started["task"]["id"], "agent_reason": started["agent_reason"],
                "next": "task_status with wait_seconds to follow it"}))),
            Err(e) => Ok(ToolResult::error(e)),
        }
    }

    /// A session's work in phases, after waiting up to `wait` for it to stop at a decision or end;
    /// reports' files and previews as full paths.
    fn project(&self, session: &str, wait: Duration, call: &Call) -> Result<Value, String> {
        let started = Instant::now();
        let p = loop {
            let p = self.ask("phases.get", json!({"session": session}))?;
            if p.is_null() {
                return Err(format!("session {session} is not working in phases (session_send with plan_first starts it)"));
            }
            let info: craftcrew_proto::ipc::ProjectInfo = serde_json::from_value(p.clone()).map_err(|e| e.to_string())?;
            if crate::session_cmd::stopped(&info) || started.elapsed() >= wait {
                break p;
            }
            let at = info.current.map(|n| format!("phase {n} of {}", info.phases.len())).unwrap_or_else(|| "the plan".to_owned());
            call.progress(format!("session {session}: {at}, {} s", started.elapsed().as_secs()));
            if !call.sleep(POLL) {
                break p;
            }
        };
        let workdir = self
            .ask("sessions.list", json!(null))?
            .as_array()
            .into_iter()
            .flatten()
            .find(|s| s["id"] == session)
            .and_then(|s| s["workdir"].as_str().map(str::to_owned))
            .unwrap_or_default();
        let mut out = p;
        if let Some(phases) = out["phases"].as_array_mut() {
            for ph in phases {
                for key in ["files", "previews"] {
                    if let Some(list) = ph["report"][key].as_array_mut() {
                        for f in list.iter_mut() {
                            if let Some(rel) = f.as_str() {
                                *f = json!(Path::new(&workdir).join(rel).display().to_string());
                            }
                        }
                    }
                }
            }
        }
        out["workdir"] = json!(workdir);
        let waiting =
            out["phases"].as_array().into_iter().flatten().find(|ph| matches!(ph["state"].as_str(), Some("review" | "failed" | "declined")));
        let hint = match (out["state"].as_str(), waiting) {
            (Some("plan_review"), _) => Some("Show the user the plan, ask, then decide_phase with target \"plan\".".to_owned()),
            (Some("phase_review"), Some(ph)) => {
                Some(format!("Show the user phase {}'s report, ask, then decide_phase with target {}.", ph["n"], ph["n"]))
            }
            (Some("phase_review"), None) => Some("decide_phase with decision \"next\" starts the next phase.".to_owned()),
            (Some("planning" | "running"), _) => Some("Still working: session_phases with wait_seconds to follow.".to_owned()),
            _ => None,
        };
        if let Some(hint) = hint {
            out["next"] = json!(hint);
        }
        Ok(out)
    }

    fn session_send(&self, args: &Value, call: &Call) -> Result<ToolResult, String> {
        let prompt = need(args, "prompt")?;
        let folders: Vec<String> = args
            .get("folders")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(|f| expand(f).display().to_string())
            .collect();
        let plan_first = args.get("plan_first").and_then(Value::as_bool).unwrap_or(false);
        // What is left out stays as the session's last message was sent.
        let mut req = json!({"prompt": prompt, "folders": folders});
        if let Some(apps) = args.get("apps").filter(|a| a.is_array()) {
            req["apps"] = apps.clone();
        }
        if let Some(template) = args.get("template").and_then(Value::as_str) {
            req["template"] = json!(template);
        }
        if let Some(talk) = args.get("talk").and_then(Value::as_bool) {
            req["talk"] = json!(talk);
        }
        if let Some(id) = str_arg(args, "session") {
            req["id"] = json!(id);
        }
        for key in ["agent", "permission"] {
            if let Some(v) = str_arg(args, key) {
                req[key] = json!(v);
            }
        }
        if let Some(asked) = args.get("plan_first").and_then(Value::as_bool) {
            req["plan_first"] = json!(asked);
        }
        if plan_first {
            for key in ["auto_accept", "auto_next"] {
                if let Some(on) = args.get(key).and_then(Value::as_bool) {
                    req[key] = json!(on);
                }
            }
        } else if args.get("auto_accept").is_some() || args.get("auto_next").is_some() {
            return Ok(ToolResult::error("auto_accept and auto_next go with plan_first"));
        }
        let sent = match self.ask("sessions.send", req) {
            Ok(sent) => sent,
            Err(e) => return Ok(ToolResult::error(e)),
        };
        let session = sent["session"]["id"].as_str().unwrap_or_default().to_owned();
        let task = sent["task"]["id"].as_str().unwrap_or_default().to_owned();
        let wait = wait_of(args);
        let mut out = json!({"session": session, "task": task, "workdir": sent["session"]["workdir"]});
        if let Some(warnings) = sent.get("warnings").filter(|w| w.as_array().is_some_and(|w| !w.is_empty())) {
            out["warnings"] = warnings.clone();
        }
        // Work in phases: asked for, or because the template is made for it.
        if plan_first || sent["task"]["phase"]["kind"] == "plan" {
            out["project"] = self.project(&session, wait, call)?;
        } else {
            out["message"] = self.message(&session, &task, wait, call)?;
        }
        Ok(text(&out))
    }

    fn decide_phase(&self, args: &Value, call: &Call) -> Result<ToolResult, String> {
        let session = need(args, "session")?;
        let decision = need(args, "decision")?;
        let wait = wait_of(args);
        let asked = if decision == "next" {
            self.ask("phases.start_next", json!({"session": session}))
        } else {
            let target = match args.get("target") {
                Some(Value::String(t)) if t.eq_ignore_ascii_case("plan") => json!("plan"),
                Some(Value::String(t)) => match t.trim().parse::<u32>() {
                    Ok(n) => json!(n),
                    Err(_) => return Ok(ToolResult::error("`target` is \"plan\" or a phase's number")),
                },
                Some(Value::Number(n)) => json!(n),
                _ => return Ok(ToolResult::error("missing `target`: \"plan\" or a phase's number")),
            };
            let comment = str_arg(args, "comment");
            if decision == "improve" && comment.is_none() {
                return Ok(ToolResult::error("improve needs a `comment`: what should change (ask the user)"));
            }
            let mut req = json!({"session": session, "target": target, "decision": decision});
            if let Some(c) = comment {
                req["comment"] = json!(c);
            }
            self.ask("phases.decide", req)
        };
        if let Err(e) = asked {
            return Ok(ToolResult::error(e));
        }
        Ok(text(&self.project(session, wait, call)?))
    }

    fn approvals(&self) -> Result<ToolResult, String> {
        let list: Vec<Value> = self
            .ask("approvals.list", json!(null))?
            .as_array()
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .filter(|a| a["decision"].is_null())
            .map(|a| json!({"id": a["id"], "task": a["task_id"], "app": a["app"], "action": a["action"], "reason": a["reason"]}))
            .collect();
        Ok(text(&json!(list)))
    }
}

impl Tools for Control {
    fn name(&self) -> String {
        "craftcrew".into()
    }

    fn instructions(&self) -> String {
        INSTRUCTIONS.into()
    }

    fn list(&self) -> Result<Vec<Value>, String> {
        Ok(definitions())
    }

    /// Calls come from several threads at once (the server runs each on its own): everything
    /// here goes through `&self` and the daemon's connection, which is shared safely. A tool that
    /// waits (`wait_seconds`) ends at once when the client cancels the request, and says what it
    /// waits for through `call`.
    fn call(&self, name: &str, args: &Value, call: &Call) -> Result<ToolResult, CallError> {
        let args = if args.is_object() { args.clone() } else { Value::Object(Map::new()) };
        let answer = match name {
            "apps_status" => self.ask("apps.list", json!(null)).map(|list| {
                let apps: Vec<Value> = list
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|a| json!({"app": a["app"], "installed": a["installed"], "version": a["version"], "state": a["state"], "running": a["running"]}))
                    .collect();
                text(&json!(apps))
            }),
            "run_task" => self.run_task(&args, call),
            "task_status" => need(&args, "id").and_then(|id| self.wait_task(id, wait_of(&args), call)).map(|(s, _)| text(&s)),
            "task_result" => self.task_result(&args),
            "continue_task" => (|| {
                let task = self.ask(
                    "tasks.continue",
                    json!({"id": need(&args, "id")?, "prompt": need(&args, "prompt")?, "model": str_arg(&args, "model"), "effort": str_arg(&args, "effort")}),
                )?;
                self.tasks_answer(&json!([task]), wait_of(&args), call)
            })(),
            "cancel_task" => need(&args, "id").and_then(|id| self.ask("tasks.cancel", json!({"id": id}))).map(|t| text(&json!({"id": t["id"], "state": t["state"]}))),
            "list_tasks" => {
                let mut p = json!({"limit": args.get("limit").and_then(Value::as_u64).unwrap_or(20)});
                if let Some(s) = str_arg(&args, "state") {
                    p["state"] = json!(s);
                }
                self.ask("tasks.list", p).map(|list| text(&list))
            }
            "list_recipes" => self.list_recipes(),
            "run_recipe" => self.run_recipe(&args, call),
            "recipe_status" => need(&args, "id").and_then(|id| self.recipe_answer(id, wait_of(&args), call)),
            "transfer" => self.transfer(&args),
            "session_send" => self.session_send(&args, call),
            "session_message" => {
                need(&args, "session").and_then(|id| self.message(id, str_arg(&args, "task").unwrap_or_default(), wait_of(&args), call)).map(|m| text(&m))
            }
            "session_phases" => need(&args, "session").and_then(|id| self.project(id, wait_of(&args), call)).map(|p| text(&p)),
            "decide_phase" => self.decide_phase(&args, call),
            "list_approvals" => self.approvals(),
            "decide_approval" => (|| {
                let id = args.get("id").and_then(Value::as_i64).ok_or("missing `id`")?;
                let asked = need(&args, "decision")?;
                let (decision, always_command) = match asked {
                    "approve" => ("approved", false),
                    "deny" => ("denied", false),
                    "always" => ("always", false),
                    // Approved, and this command is never asked about again (it is reviewed).
                    "always_command" => ("approved", true),
                    other => return Err(format!("unknown decision `{other}` (approve, deny, always, always_command)")),
                };
                let mut req = json!({"id": id, "decision": decision});
                if always_command {
                    req["always_command"] = json!(true);
                }
                self.ask("approvals.decide", req).map(|_| text(&json!({"id": id, "decision": if always_command { asked } else { decision }})))
            })(),
            "list_sessions" => self.list_sessions(&args),
            "session_files" => self.session_files(&args),
            "get_file" => self.get_file(&args),
            "list_templates" => self.list_templates(&args),
            "list_skills" => self.list_skills(),
            "narrate" => self.narrate(&args),
            "app_screenshot" => self.app_screenshot(&args),
            "health" => self.health(),
            other => return Err(CallError::UnknownTool(format!("unknown tool `{other}` (tools/list names them)"))),
        };
        // What went wrong goes to the model, as text it can act on.
        Ok(answer.unwrap_or_else(ToolResult::error))
    }
}

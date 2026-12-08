//! `craftcrew run`: one prompt in one or more apps, as a batch of tasks in the daemon's queue, shown live.
//!
//! - `--mode per_app`: one agent per app, at the same time; `--mode single`: one agent for all.
//! - The output comes from the daemon's pushes: `[app·agent]` lines with the agent's text,
//!   the tool calls of the CraftCrew hub (`→ vectorcraft engine.execute shape.rectangle`), errors,
//!   screenshots and approval questions (asked in the terminal); at the end, a table.
//! - `--detach` returns the batch id at once. Ctrl+C cancels the batch (a second one leaves).

use std::collections::HashMap;
use std::io::{IsTerminal, Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use anstyle::{AnsiColor, Style};
use craftcrew_core::db::now_ms;
use craftcrew_ipc::Client;
use craftcrew_proto::ipc::{AgentValue, AppStatus, Enqueued, Push, TaskInfo, TaskSummary};
use craftcrew_proto::{AgentEvent, AgentKind, CraftApp, PermissionMode, RunMode, TaskState};
use serde_json::json;

use crate::exit::{self, Exit};

const RED: Style = Style::new().fg_color(Some(anstyle::Color::Ansi(AnsiColor::Red))).bold();
const YELLOW: Style = Style::new().fg_color(Some(anstyle::Color::Ansi(AnsiColor::Yellow)));
const DIM: Style = Style::new().dimmed();
const BOLD: Style = Style::new().bold();

/// What `craftcrew run` was asked.
#[derive(Debug, Clone)]
pub struct RunRequest {
    pub prompt: String,
    pub apps: Vec<CraftApp>,
    pub all: bool,
    pub mode: Option<RunMode>,
    pub agent: Option<AgentKind>,
    /// "Both": Claude and Codex, each in headless sessions of the apps' official CLIs.
    pub both: bool,
    /// A file every task gets a copy of, in its folder.
    pub input: Option<PathBuf>,
    /// Folders with the material to work from.
    pub folders: Vec<PathBuf>,
    /// Pictures the agent sees with the prompt (`--image`).
    pub images: Vec<PathBuf>,
    pub permission: Option<PermissionMode>,
    pub max_turns: Option<u32>,
    /// `--model`: one, or one per agent (`claude=opus`).
    pub model: Option<AgentValue>,
    /// `--effort`, as `model`.
    pub effort: Option<AgentValue>,
    pub detach: bool,
}

/// `--model` / `--effort` (`what`), repeatable: one value, or `<agent>=<value>` for each agent.
pub fn parse_choice(what: &str, values: &[String]) -> Result<Option<AgentValue>, String> {
    let values: Vec<&str> = values.iter().map(|v| v.trim()).filter(|v| !v.is_empty()).collect();
    let (per_agent, plain): (Vec<&str>, Vec<&str>) = values.iter().partition(|v| v.contains('='));
    match (plain.as_slice(), per_agent.is_empty()) {
        ([], true) => Ok(None),
        ([one], true) => Ok(Some(AgentValue::One((*one).to_owned()))),
        (_, true) => Err(format!("--{what} was given {} times; give it once, or as <agent>=… for each agent", plain.len())),
        ([], false) => {
            let mut map = std::collections::BTreeMap::new();
            for pair in per_agent {
                let (agent, value) = pair.split_once('=').unwrap_or((pair, ""));
                let agent: AgentKind = agent.trim().parse().map_err(|e| format!("--{what} {pair}: {e}"))?;
                if value.trim().is_empty() {
                    return Err(format!("--{what} {pair}: no {what} after ="));
                }
                if map.insert(agent, value.trim().to_owned()).is_some() {
                    return Err(format!("--{what} names {agent} twice"));
                }
            }
            Ok(Some(AgentValue::PerAgent(map)))
        }
        _ => Err(format!("give --{what} either once, or as <agent>=… for each agent, not both")),
    }
}

/// `--agent`: one agent, or both.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentChoice {
    One(AgentKind),
    Both,
}

/// `--agent claude|codex|both`.
pub fn parse_agent(text: &str) -> Result<AgentChoice, String> {
    match text.trim().to_ascii_lowercase().as_str() {
        "both" => Ok(AgentChoice::Both),
        other => other.parse::<AgentKind>().map(AgentChoice::One).map_err(|e| format!("{e}, or both")),
    }
}

/// The prompt: the argument, the file (`-f`), or stdin when it is not a terminal.
pub fn read_prompt(arg: Option<String>, file: Option<&Path>) -> Result<String, String> {
    let prompt = match (arg, file) {
        (Some(_), Some(_)) => return Err("the prompt was given both as an argument and as a file (-f); pick one".into()),
        (Some(p), None) => p,
        (None, Some(f)) => std::fs::read_to_string(f).map_err(|e| format!("{}: {e}", f.display()))?,
        (None, None) if !std::io::stdin().is_terminal() => {
            let mut text = String::new();
            std::io::stdin().read_to_string(&mut text).map_err(|e| format!("stdin: {e}"))?;
            text
        }
        (None, None) => return Err("missing prompt: `craftcrew run \"…\"`, `-f prompt.md` or through stdin".into()),
    };
    if prompt.trim().is_empty() {
        return Err("the prompt is empty".into());
    }
    Ok(prompt)
}

fn out(style: Style, text: &str) {
    let mut stdout = anstream::stdout();
    let _ = writeln!(stdout, "{style}{text}{style:#}");
}

/// The apps of the run: `--all` = every installed one; one that is not installed is an error.
fn apps(client: &Client, req: &RunRequest) -> Result<Vec<CraftApp>, String> {
    let statuses: Vec<AppStatus> = client.call("apps.list", &json!({})).map_err(|e| e.to_string())?;
    if req.all {
        let installed: Vec<CraftApp> = statuses.iter().filter(|s| s.installed).map(|s| s.app).collect();
        if installed.is_empty() {
            return Err("no ArtCraft app is installed (`craftcrew install <app>`)".into());
        }
        return Ok(installed);
    }
    if req.apps.is_empty() {
        return Err("name the apps (--apps vectorcraft,photocraft) or --all".into());
    }
    for app in &req.apps {
        if !statuses.iter().any(|s| s.app == *app && s.installed) {
            return Err(format!("{} is not installed; install it with `craftcrew install {app}`", app.display_name()));
        }
    }
    Ok(req.apps.clone())
}

/// `[vectorcraft·claude]`; a transfer without AI `[photocraft+vectorcraft·transfer]`.
pub fn prefix(t: &TaskSummary) -> String {
    let apps: Vec<&str> = t.apps.iter().map(|a| a.as_str()).collect();
    format!("[{}·{}]", apps.join("+"), who(t))
}

/// The agent, or what does the task without one.
fn who(t: &TaskSummary) -> &'static str {
    match (t.agent, t.kind) {
        (Some(agent), _) => agent.as_str(),
        (None, craftcrew_proto::TaskKind::Transfer) => "transfer",
        (None, _) => "—",
    }
}

pub use craftcrew_proto::text::tool_line;

pub fn state_label(state: TaskState) -> &'static str {
    state.label()
}

/// Over for good (a `Limited` task goes on by itself later).
pub fn finished(state: TaskState) -> bool {
    state.is_terminal() && state != TaskState::Limited
}

/// Run `req` and show it until every task of the batch is over.
/// Enqueue `req` and follow the batch.
pub fn run(client: &Client, req: &RunRequest) -> Result<(), String> {
    let apps = apps(client, req)?;
    // Before the tasks exist, so nothing they report is missed.
    let pushes = if req.detach { None } else { Some(client.subscribe().map_err(|e| e.to_string())?) };
    let batch = format!("r{:x}", now_ms());
    let spec = json!({
        "mode": req.mode, "apps": apps, "agent": req.agent, "prompt": req.prompt, "permission": req.permission,
        "max_turns": req.max_turns, "model": req.model, "effort": req.effort, "batch_id": batch, "both": req.both, "input": req.input,
        "folders": req.folders, "images": req.images,
    });
    let Enqueued { tasks, warnings } = client.call("tasks.enqueue", &spec).map_err(|e| e.to_string())?;
    for w in &warnings {
        out(YELLOW, &format!("⚠ {w}"));
    }
    let dangerous = tasks.iter().filter(|t| t.permission.is_dangerous()).count();
    if let Some(line) = craftcrew_core::permissions::danger_line(dangerous) {
        out(RED, &line);
    }
    if req.detach {
        outln!("batch {batch}: {}", tasks.iter().map(|t| format!("{} {}", prefix(t), t.id)).collect::<Vec<_>>().join(", "));
        outln!("Follow: `craftcrew tasks`; approvals: `craftcrew approvals`.");
        return Ok(());
    }
    let pushes = pushes.ok_or("no push connection")?;
    follow(client, &pushes, &tasks)
}

/// Show `tasks` live until each is over (a `Limited` one goes on by itself, so it is waited
/// for), then the table. `pushes` must have been subscribed before the tasks could report
/// anything worth showing.
pub fn follow(client: &Client, pushes: &mpsc::Receiver<Push>, tasks: &[TaskSummary]) -> Result<(), String> {
    follow_with(client, pushes, tasks, true)
}

/// [`follow`]; without `answers`, what each task said at its end is not printed and a task that
/// did not finish is no error: the caller says how the whole they are parts of ended.
pub fn follow_with(client: &Client, pushes: &mpsc::Receiver<Push>, tasks: &[TaskSummary], answers: bool) -> Result<(), String> {
    for t in tasks {
        out(DIM, &format!("{} task {} ({}, mode {})", prefix(t), t.id, state_label(t.state), t.permission));
    }
    let ids: Vec<String> = tasks.iter().map(|t| t.id.clone()).collect();

    // Approvals: asked in the terminal on a connection of their own.
    let interactive = std::io::stdin().is_terminal();
    if interactive {
        let ids = ids.clone();
        std::thread::spawn(move || {
            if let Ok(paths) = craftcrew_core::paths::Paths::from_env()
                && let Ok((c, _, _)) = crate::daemon_client::connect_or_start(&paths)
                && let Err(e) = crate::approval_prompt::watch(&c, Some(&ids))
            {
                eprintln!("approvals: {e}");
            }
        });
    }

    // Ctrl+C: cancel the batch; a second one leaves at once.
    let (stop_tx, stop_rx) = mpsc::channel::<()>();
    let presses = Arc::new(AtomicU32::new(0));
    let handler = {
        let presses = Arc::clone(&presses);
        ctrlc::set_handler(move || {
            if presses.fetch_add(1, Ordering::SeqCst) >= 1 {
                std::process::exit(130);
            }
            let _ = stop_tx.send(());
        })
    };
    if let Err(e) = handler {
        log_dim(&format!("Ctrl+C will not cancel the batch: {e}"));
    }

    let by_id: HashMap<String, TaskSummary> = tasks.iter().map(|t| (t.id.clone(), t.clone())).collect();
    let mut states: HashMap<String, TaskState> = tasks.iter().map(|t| (t.id.clone(), t.state)).collect();
    let cancelling = AtomicBool::new(false);
    let mut last_poll = Instant::now();
    loop {
        if stop_rx.try_recv().is_ok() && !cancelling.swap(true, Ordering::SeqCst) {
            out(YELLOW, "Ctrl+C: cancelling the batch (once more to leave at once)…");
            for id in &ids {
                let _ = client.call::<_, TaskSummary>("tasks.cancel", &json!({"id": id}));
            }
        }
        match pushes.recv_timeout(Duration::from_millis(250)) {
            Ok(Push::Event { task_id, event }) => {
                if let Some(t) = by_id.get(&task_id) {
                    show_event(t, &event, interactive);
                }
            }
            Ok(Push::Task(summary)) => {
                if let Some(t) = by_id.get(&summary.id)
                    && states.insert(summary.id.clone(), summary.state) != Some(summary.state)
                {
                    let style = match summary.state {
                        TaskState::Failed | TaskState::Cancelled => RED,
                        TaskState::Limited | TaskState::WaitingApproval => YELLOW,
                        _ => DIM,
                    };
                    out(style, &format!("{} {}", prefix(t), state_label(summary.state)));
                }
            }
            Ok(_) | Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => return Err("the connection to the daemon was lost".into()),
        }
        // A push may be missed (a slow terminal); the state is asked now and then.
        if last_poll.elapsed() > Duration::from_secs(2) {
            last_poll = Instant::now();
            for id in &ids {
                if let Ok(info) = client.call::<_, TaskInfo>("tasks.get", &json!({"id": id})) {
                    states.insert(id.clone(), info.summary.state);
                }
            }
        }
        if ids.iter().all(|id| states.get(id).is_some_and(|s| finished(*s))) {
            break;
        }
    }
    let infos: Vec<TaskInfo> = ids.iter().filter_map(|id| client.call("tasks.get", &json!({"id": id})).ok()).collect();
    out!("{}", table(&infos));
    if !answers {
        return Ok(());
    }
    let mut asks = false;
    for info in &infos {
        let p = prefix(&info.summary);
        match (&info.final_text, &info.error) {
            (Some(text), _) => asks |= print_answer(&p, text) && info.summary.state == TaskState::Done,
            (None, Some(e)) => out(RED, &format!("{p} {e}")),
            (None, None) => {}
        }
        out(DIM, &format!("{p} folder: {}", info.workdir));
    }
    let failed = infos.iter().filter(|i| i.summary.state != TaskState::Done).count();
    if failed > 0 {
        return Err(exit::with(Exit::TaskFailed, format!("{failed} of {} tasks failed", infos.len())));
    }
    // The agent asked instead of working: the work waits for the user's answer.
    if asks { Err(exit::waits()) } else { Ok(()) }
}

/// What an agent answered, for the terminal: a quick quiz as a list of questions, "shall I
/// start?" with how to say yes, or its words. Whether the answer waits for the user's (a quiz,
/// or "shall I start?").
pub fn print_answer(p: &str, text: &str) -> bool {
    if let Some(quiz) = craftcrew_proto::questions::parse(text) {
        let said = craftcrew_proto::questions::without_block(text);
        if !said.is_empty() {
            out(BOLD, &format!("{p} {said}"));
        }
        out(BOLD, &format!("{p} The agent asks before it starts:"));
        out!("{}", craftcrew_proto::questions::plain_text(&quiz));
        out(DIM, &format!("{p} Answer in the next message of the session (e.g. \"1a, 2: not sure\"); add files with --folder."));
        true
    } else if let Some(proposal) = craftcrew_proto::proposal::parse(text) {
        let said = craftcrew_proto::proposal::without_block(text);
        if !said.is_empty() {
            out(BOLD, &format!("{p} {said}"));
        }
        out!("{}", craftcrew_proto::proposal::plain_text(&proposal));
        true
    } else {
        out(BOLD, &format!("{p} {}", text.trim()));
        false
    }
}

fn log_dim(text: &str) {
    out(DIM, text);
}

fn show_event(t: &TaskSummary, event: &AgentEvent, interactive: bool) {
    show_event_as(&prefix(t), event, interactive);
}

/// An event of a task as a line after `p` (`[vectorcraft·claude]`, a recipe's `[step·app]`).
pub fn show_event_as(p: &str, event: &AgentEvent, interactive: bool) {
    match event {
        AgentEvent::Text { text } => {
            for line in text.lines().filter(|l| !l.trim().is_empty()) {
                outln!("{p} {line}");
            }
        }
        AgentEvent::ToolCall { name, input } => {
            if let Some(line) = tool_line(name, input) {
                out(DIM, &format!("{p} {line}"));
            }
        }
        AgentEvent::ToolResult { name, ok: false, summary } if !name.as_deref().is_some_and(|n| n.starts_with("mcp__craftcrew__")) => {
            out(RED, &format!("{p} ✗ {}: {summary}", name.as_deref().unwrap_or("tool")));
        }
        AgentEvent::Screenshot { path, .. } => out(DIM, &format!("{p} screenshot: {path}")),
        AgentEvent::Generated { path, generator, n, max, .. } => {
            out(DIM, &format!("{p} picture {n} of {max} made by {}: {path}", craftcrew_core::generate::generator_name(*generator)));
        }
        AgentEvent::Progress { text, .. } => out(DIM, &format!("{p} {}", craftcrew_proto::text::progress_line(text))),
        AgentEvent::ApprovalNeeded { request_id, subject, action } if !interactive => out(
            YELLOW,
            &format!(
                "{p} {} wants to: {action}. Waiting for approval #{request_id} (`craftcrew approve {request_id}`, `--deny` or `--always`)",
                subject.label()
            ),
        ),
        AgentEvent::LimitReached { resets_at_ms, .. } => {
            let when = resets_at_ms.map_or_else(|| "in about 30 minutes".to_owned(), |t| format!("after {}", craftcrew_core::time::utc_minute(t)));
            out(YELLOW, &format!("{p} plan limit reached; the task continues by itself {when}"));
        }
        AgentEvent::Error { message } => out(RED, &format!("{p} error: {message}")),
        _ => {}
    }
}

/// `1 min 05 s`, `12 s`.
pub fn duration(ms: i64) -> String {
    let s = ms.max(0) / 1000;
    if s >= 60 { format!("{} min {:02} s", s / 60, s % 60) } else { format!("{s} s") }
}

/// Files in a task folder (`screenshots` apart): `(screenshots, other files)`.
pub fn files(dir: &Path) -> (usize, Vec<String>) {
    let count = |d: &PathBuf| std::fs::read_dir(d).map(|r| r.filter_map(Result::ok).filter(|e| e.path().is_file()).count()).unwrap_or(0);
    let shots = count(&dir.join("screenshots"));
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .map(|r| r.filter_map(Result::ok).filter(|e| e.path().is_file()).map(|e| e.file_name().to_string_lossy().into_owned()).collect())
        .unwrap_or_default();
    names.sort();
    (shots, names)
}

/// The closing table: app, agent, mode, state, screenshots, files, duration.
pub fn table(infos: &[TaskInfo]) -> String {
    let mut rows = vec![["app", "agent", "mode", "state", "screenshots", "files", "duration"].map(str::to_owned)];
    for i in infos {
        let t = &i.summary;
        let (shots, names) = files(Path::new(&i.workdir));
        let shown = match names.len() {
            0 => "—".to_owned(),
            1..=3 => names.join(", "),
            n => format!("{} +{}", names.get(..3).unwrap_or_default().join(", "), n - 3),
        };
        let took = match (t.started_at, t.finished_at) {
            (Some(a), Some(b)) => duration(b - a),
            _ => "—".into(),
        };
        rows.push([
            t.apps.iter().map(|a| a.display_name()).collect::<Vec<_>>().join(", "),
            who(t).to_owned(),
            t.permission.label().to_owned(),
            state_label(t.state).to_owned(),
            shots.to_string(),
            shown,
            took,
        ]);
    }
    let widths: Vec<usize> = (0..7).map(|c| rows.iter().filter_map(|r| r.get(c)).map(|x| x.chars().count()).max().unwrap_or(0)).collect();
    let mut text = String::from("\n");
    for row in &rows {
        let cells: Vec<String> = row.iter().zip(&widths).map(|(c, w)| format!("{c:<w$}")).collect();
        text.push_str(cells.join("  ").trim_end());
        text.push('\n');
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn agents() {
        assert_eq!(parse_agent("claude"), Ok(AgentChoice::One(AgentKind::Claude)));
        assert_eq!(parse_agent("Codex"), Ok(AgentChoice::One(AgentKind::Codex)));
        assert_eq!((parse_agent("both"), parse_agent("Both")), (Ok(AgentChoice::Both), Ok(AgentChoice::Both)));
    }

    #[test]
    fn a_model_or_effort_once_or_per_agent() {
        let s = |v: &[&str]| v.iter().map(|x| (*x).to_owned()).collect::<Vec<_>>();
        assert_eq!(parse_choice("model", &[]), Ok(None));
        assert_eq!(parse_choice("model", &s(&["opus"])), Ok(Some(AgentValue::One("opus".into()))));
        let both = parse_choice("model", &s(&["claude=opus", "codex = gpt-6-sol"])).unwrap().unwrap();
        assert_eq!(
            (both.for_agent(AgentKind::Claude), both.for_agent(AgentKind::Codex), both.for_agent(AgentKind::Gemini)),
            (Some("opus"), Some("gpt-6-sol"), None)
        );
        assert!(parse_choice("model", &s(&["opus", "sonnet"])).unwrap_err().contains("given 2 times"));
        assert!(parse_choice("effort", &s(&["high", "codex=low"])).unwrap_err().contains("not both"));
        assert!(parse_choice("effort", &s(&["gpt=low"])).is_err());
        assert!(parse_choice("effort", &s(&["codex=low", "codex=high"])).unwrap_err().contains("twice"));
        assert!(parse_agent("gpt").is_err());
    }

    #[test]
    fn durations() {
        assert_eq!(duration(12_400), "12 s");
        assert_eq!(duration(65_000), "1 min 05 s");
    }
}

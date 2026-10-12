//! `ork run`: one prompt in one or more apps, as a batch of tasks in the daemon's queue, shown live.
//!
//! - `--mode per_app`: one agent per app, at the same time; `--mode single`: one agent for all.
//! - The output comes from the daemon's pushes: `[aplikacija·agent]` lines with the agent's text,
//!   the tool calls of the Orkestar hub (`→ vectorcraft engine.execute shape.rectangle`), errors,
//!   screenshots and approval questions (asked in the terminal); at the end, a table.
//! - `--detach` returns the batch id at once. Ctrl+C cancels the batch (a second one leaves).

use std::collections::HashMap;
use std::io::{IsTerminal, Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use anstyle::{AnsiColor, Style};
use orkestar_core::db::now_ms;
use orkestar_ipc::Client;
use orkestar_proto::ipc::{AppStatus, Push, TaskInfo, TaskSummary};
use orkestar_proto::{AgentEvent, AgentKind, CraftApp, PermissionMode, RunMode, TaskState};
use serde_json::{Value, json};

const RED: Style = Style::new().fg_color(Some(anstyle::Color::Ansi(AnsiColor::Red))).bold();
const YELLOW: Style = Style::new().fg_color(Some(anstyle::Color::Ansi(AnsiColor::Yellow)));
const DIM: Style = Style::new().dimmed();
const BOLD: Style = Style::new().bold();

/// What `ork run` was asked.
#[derive(Debug, Clone)]
pub struct RunRequest {
    pub prompt: String,
    pub apps: Vec<CraftApp>,
    pub all: bool,
    pub mode: Option<RunMode>,
    pub agent: Option<AgentKind>,
    pub permission: Option<PermissionMode>,
    pub max_turns: Option<u32>,
    pub model: Option<String>,
    pub detach: bool,
}

/// `--agent claude|codex|both`.
pub fn parse_agent(text: &str) -> Result<Option<AgentKind>, String> {
    match text.trim().to_ascii_lowercase().as_str() {
        "both" | "oba" => Err("„Oba“ (Claude i Codex na istom zadatku, pa poređenje) dolazi u Fazi 4, sa headless sesijama zvaničnih CLI-jeva. \
                           Za sada izaberi --agent claude ili --agent codex."
            .into()),
        other => other.parse::<AgentKind>().map(Some).map_err(|e| e.to_string()),
    }
}

/// The prompt: the argument, the file (`-f`), or stdin when it is not a terminal.
pub fn read_prompt(arg: Option<String>, file: Option<&Path>) -> Result<String, String> {
    let prompt = match (arg, file) {
        (Some(_), Some(_)) => return Err("prompt je zadat i kao argument i kao fajl (-f); izaberi jedno".into()),
        (Some(p), None) => p,
        (None, Some(f)) => std::fs::read_to_string(f).map_err(|e| format!("{}: {e}", f.display()))?,
        (None, None) if !std::io::stdin().is_terminal() => {
            let mut text = String::new();
            std::io::stdin().read_to_string(&mut text).map_err(|e| format!("stdin: {e}"))?;
            text
        }
        (None, None) => return Err("nedostaje prompt: `ork run \"…\"`, `-f prompt.md` ili preko stdin-a".into()),
    };
    if prompt.trim().is_empty() {
        return Err("prompt je prazan".into());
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
            return Err("nijedna ArtCraft aplikacija nije instalirana (`ork install <aplikacija>`)".into());
        }
        return Ok(installed);
    }
    if req.apps.is_empty() {
        return Err("navedi aplikacije (--apps vectorcraft,photocraft) ili --all".into());
    }
    for app in &req.apps {
        if !statuses.iter().any(|s| s.app == *app && s.installed) {
            return Err(format!("{} nije instaliran; instaliraj ga sa `ork install {app}`", app.display_name()));
        }
    }
    Ok(req.apps.clone())
}

/// `[vectorcraft·claude]`.
pub fn prefix(t: &TaskSummary) -> String {
    let apps: Vec<&str> = t.apps.iter().map(|a| a.as_str()).collect();
    format!("[{}·{}]", apps.join("+"), t.agent.map_or("?", AgentKind::as_str))
}

/// A tool call as a line: `→ vectorcraft engine.execute shape.rectangle`. The hub's own events
/// say it best; the agent's report of the same call (`mcp__orkestar__…`) is not shown twice.
pub fn tool_line(name: &str, input: &Value) -> Option<String> {
    if name.starts_with("mcp__orkestar__") {
        return None;
    }
    let s = |k: &str| input.get(k).and_then(Value::as_str).unwrap_or("?");
    let app = s("app");
    Some(match name {
        "app_execute" => format!("→ {app} engine.execute {}", s("command")),
        "app_call" => format!("→ {app} {}", s("method")),
        "app_inspect" => format!("→ {app} ui.inspect"),
        "app_screenshot" => format!("→ {app} ui.screenshot"),
        "app_commands" => format!("→ {app} engine.commands"),
        "app_ui" => match s("action") {
            "menu" => format!("→ {app} ui.menu.invoke {}", s("command")),
            action => format!("→ {app} ui.{action}"),
        },
        "apps_list" | "workspace_info" => format!("→ {name}"),
        other => match other.split_once("__") {
            // An official tool: `vectorcraft__command_run`.
            Some((app, tool)) if app.parse::<CraftApp>().is_ok() => {
                let id = ["id", "command"].iter().find_map(|k| input.get(*k).and_then(Value::as_str));
                id.map_or_else(|| format!("→ {app} {tool}"), |id| format!("→ {app} {tool} {id}"))
            }
            _ => {
                let what = ["file_path", "path", "pattern", "command"].iter().find_map(|k| input.get(*k).and_then(Value::as_str));
                what.map_or_else(|| format!("→ {other}"), |w| format!("→ {other} {w}"))
            }
        },
    })
}

pub fn state_label(state: TaskState) -> &'static str {
    match state {
        TaskState::Queued => "u redu",
        TaskState::Running => "radi",
        TaskState::WaitingApproval => "čeka odobrenje",
        TaskState::Done => "gotovo",
        TaskState::Failed => "neuspeh",
        TaskState::Limited => "čeka limit pretplate",
        TaskState::Cancelled => "otkazan",
    }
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
        "max_turns": req.max_turns, "model": req.model, "batch_id": batch,
    });
    let tasks: Vec<TaskSummary> = client.call("tasks.enqueue", &spec).map_err(|e| e.to_string())?;
    let dangerous = tasks.iter().filter(|t| t.permission.is_dangerous()).count();
    if let Some(line) = orkestar_core::permissions::danger_line(dangerous) {
        out(RED, &line);
    }
    if req.detach {
        println!("serija {batch}: {}", tasks.iter().map(|t| format!("{} {}", prefix(t), t.id)).collect::<Vec<_>>().join(", "));
        println!("Prati: `ork tasks`; odobrenja: `ork approvals`.");
        return Ok(());
    }
    let pushes = pushes.ok_or("nema push veze")?;
    follow(client, &pushes, &tasks)
}

/// Show `tasks` live until each is over (a `Limited` one goes on by itself, so it is waited
/// for), then the table. `pushes` must have been subscribed before the tasks could report
/// anything worth showing.
pub fn follow(client: &Client, pushes: &mpsc::Receiver<Push>, tasks: &[TaskSummary]) -> Result<(), String> {
    for t in tasks {
        out(DIM, &format!("{} zadatak {} ({}, režim {})", prefix(t), t.id, state_label(t.state), t.permission));
    }
    let ids: Vec<String> = tasks.iter().map(|t| t.id.clone()).collect();

    // Approvals: asked in the terminal on a connection of their own.
    let interactive = std::io::stdin().is_terminal();
    if interactive {
        let ids = ids.clone();
        std::thread::spawn(move || {
            if let Ok(paths) = orkestar_core::paths::Paths::from_env()
                && let Ok((c, _, _)) = crate::daemon_client::connect_or_start(&paths)
                && let Err(e) = crate::approval_prompt::watch(&c, Some(&ids))
            {
                eprintln!("odobrenja: {e}");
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
        log_dim(&format!("Ctrl+C neće otkazati seriju: {e}"));
    }

    let by_id: HashMap<String, TaskSummary> = tasks.iter().map(|t| (t.id.clone(), t.clone())).collect();
    let mut states: HashMap<String, TaskState> = tasks.iter().map(|t| (t.id.clone(), t.state)).collect();
    let cancelling = AtomicBool::new(false);
    let mut last_poll = Instant::now();
    loop {
        if stop_rx.try_recv().is_ok() && !cancelling.swap(true, Ordering::SeqCst) {
            out(YELLOW, "Ctrl+C: otkazujem seriju (još jednom za izlaz odmah)…");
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
            Err(mpsc::RecvTimeoutError::Disconnected) => return Err("veza sa daemon-om je prekinuta".into()),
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
    print!("{}", table(&infos));
    for info in &infos {
        let p = prefix(&info.summary);
        match (&info.final_text, &info.error) {
            (Some(text), _) => out(BOLD, &format!("{p} {}", text.trim())),
            (None, Some(e)) => out(RED, &format!("{p} {e}")),
            (None, None) => {}
        }
        out(DIM, &format!("{p} folder: {}", info.workdir));
    }
    let failed = infos.iter().filter(|i| i.summary.state != TaskState::Done).count();
    if failed == 0 { Ok(()) } else { Err(format!("{failed} od {} zadataka nije uspelo", infos.len())) }
}

fn log_dim(text: &str) {
    out(DIM, text);
}

fn show_event(t: &TaskSummary, event: &AgentEvent, interactive: bool) {
    let p = prefix(t);
    match event {
        AgentEvent::Text { text } => {
            for line in text.lines().filter(|l| !l.trim().is_empty()) {
                println!("{p} {line}");
            }
        }
        AgentEvent::ToolCall { name, input } => {
            if let Some(line) = tool_line(name, input) {
                out(DIM, &format!("{p} {line}"));
            }
        }
        AgentEvent::ToolResult { name, ok: false, summary } if !name.as_deref().is_some_and(|n| n.starts_with("mcp__orkestar__")) => {
            out(RED, &format!("{p} ✗ {}: {summary}", name.as_deref().unwrap_or("alat")));
        }
        AgentEvent::Screenshot { path, .. } => out(DIM, &format!("{p} snimak: {path}")),
        AgentEvent::ApprovalNeeded { request_id, app, action } if !interactive => out(
            YELLOW,
            &format!("{p} {} želi: {action}. Čeka odobrenje #{request_id} (`ork approve {request_id}`, `--deny` ili `--always`)", app.display_name()),
        ),
        AgentEvent::LimitReached { resets_at_ms, .. } => {
            let when = resets_at_ms.map_or_else(|| "za oko 30 minuta".to_owned(), |t| format!("posle {}", orkestar_core::time::utc_minute(t)));
            out(YELLOW, &format!("{p} limit pretplate je dostignut; zadatak se sam nastavlja {when}"));
        }
        AgentEvent::Error { message } => out(RED, &format!("{p} greška: {message}")),
        _ => {}
    }
}

/// `1 min 05 s`, `12 s`.
pub fn duration(ms: i64) -> String {
    let s = ms.max(0) / 1000;
    if s >= 60 { format!("{} min {:02} s", s / 60, s % 60) } else { format!("{s} s") }
}

/// Files in a task folder (`snimci` apart): `(screenshots, other files)`.
pub fn files(dir: &Path) -> (usize, Vec<String>) {
    let count = |d: &PathBuf| std::fs::read_dir(d).map(|r| r.filter_map(Result::ok).filter(|e| e.path().is_file()).count()).unwrap_or(0);
    let shots = count(&dir.join("snimci"));
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .map(|r| r.filter_map(Result::ok).filter(|e| e.path().is_file()).map(|e| e.file_name().to_string_lossy().into_owned()).collect())
        .unwrap_or_default();
    names.sort();
    (shots, names)
}

/// The closing table: app, agent, mode, state, screenshots, files, duration.
pub fn table(infos: &[TaskInfo]) -> String {
    let mut rows = vec![["aplikacija", "agent", "režim", "stanje", "snimci", "fajlovi", "trajanje"].map(str::to_owned)];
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
            t.agent.map_or("?", |a| a.as_str()).to_owned(),
            t.permission.label_sr().to_owned(),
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
    fn tool_lines() {
        let line = |name: &str, input: Value| tool_line(name, &input);
        assert_eq!(
            line("app_execute", json!({"app": "vectorcraft", "command": "shape.rectangle"})).unwrap(),
            "→ vectorcraft engine.execute shape.rectangle"
        );
        assert_eq!(line("app_call", json!({"app": "photocraft", "method": "document.inspect"})).unwrap(), "→ photocraft document.inspect");
        assert_eq!(
            line("app_ui", json!({"app": "vectorcraft", "action": "menu", "command": "file.new"})).unwrap(),
            "→ vectorcraft ui.menu.invoke file.new"
        );
        assert_eq!(line("app_ui", json!({"app": "vectorcraft", "action": "click"})).unwrap(), "→ vectorcraft ui.click");
        assert_eq!(line("vectorcraft__command_run", json!({"id": "file.new"})).unwrap(), "→ vectorcraft command_run file.new");
        assert_eq!(line("Read", json!({"file_path": "/a.svg"})).unwrap(), "→ Read /a.svg");
        assert_eq!(line("mcp__orkestar__app_execute", json!({})), None, "the hub reports it");
    }

    #[test]
    fn agents() {
        assert_eq!(parse_agent("claude"), Ok(Some(AgentKind::Claude)));
        assert_eq!(parse_agent("Codex"), Ok(Some(AgentKind::Codex)));
        assert!(parse_agent("both").unwrap_err().contains("Fazi 4"));
        assert!(parse_agent("gpt").is_err());
    }

    #[test]
    fn durations() {
        assert_eq!(duration(12_400), "12 s");
        assert_eq!(duration(65_000), "1 min 05 s");
    }
}

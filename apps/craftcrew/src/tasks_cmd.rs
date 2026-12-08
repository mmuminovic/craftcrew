//! `craftcrew tasks`, `craftcrew show`, `craftcrew attach`, `craftcrew continue`, `craftcrew resume`, `craftcrew cancel`,
//! `craftcrew open`: looking at tasks, going on with the same agent session, stopping them. Everything goes through the
//! daemon; a task id may be cut to a unique prefix.

use std::path::Path;

use craftcrew_ipc::Client;
use craftcrew_proto::ipc::{TaskInfo, TaskSummary};
use craftcrew_proto::{CraftApp, TaskState};
use serde_json::json;

use crate::run::{duration, files, follow, prefix, state_label};

fn get(client: &Client, id: &str) -> Result<TaskInfo, String> {
    client.call("tasks.get", &json!({"id": id})).map_err(|e| e.to_string())
}

/// `craftcrew tasks [--state …] [--app …] [--limit n] [--json]`: newest first.
pub fn list(client: &Client, state: Option<TaskState>, app: Option<CraftApp>, limit: u32, json: bool) -> Result<(), String> {
    let value = client.request("tasks.list", json!({"state": state, "app": app, "limit": limit})).map_err(|e| e.to_string())?;
    if json {
        println!("{}", serde_json::to_string_pretty(&value).map_err(|e| e.to_string())?);
        return Ok(());
    }
    let tasks: Vec<TaskSummary> = serde_json::from_value(value).map_err(|e| format!("unexpected answer from the daemon: {e}"))?;
    if tasks.is_empty() {
        println!("No tasks.");
        return Ok(());
    }
    let mut rows = vec![["id", "created (UTC)", "apps", "agent", "permissions", "state", "prompt"].map(str::to_owned)];
    for t in &tasks {
        rows.push([
            t.id.clone(),
            craftcrew_core::time::utc_minute(t.created_at).trim_end_matches(" UTC").to_owned(),
            t.apps.iter().map(|a| a.as_str()).collect::<Vec<_>>().join(","),
            t.agent.map_or("—", |a| a.as_str()).to_owned(),
            t.permission.as_str().to_owned(),
            state_label(t.state).to_owned(),
            t.title.lines().next().unwrap_or_default().chars().take(50).collect(),
        ]);
    }
    let widths: Vec<usize> = (0..7).map(|c| rows.iter().filter_map(|r| r.get(c)).map(|x| x.chars().count()).max().unwrap_or(0)).collect();
    for row in &rows {
        let cells: Vec<String> = row.iter().zip(&widths).map(|(c, w)| format!("{c:<w$}")).collect();
        println!("{}", cells.join("  ").trim_end());
    }
    Ok(())
}

/// `craftcrew show <id>`: everything about one task.
pub fn show(client: &Client, id: &str, json: bool) -> Result<(), String> {
    let info = get(client, id)?;
    if json {
        println!("{}", serde_json::to_string_pretty(&info).map_err(|e| e.to_string())?);
        return Ok(());
    }
    let t = &info.summary;
    println!("Task {} — {}", t.id, state_label(t.state));
    let line = |label: &str, value: &str| println!("  {:<14}{value}", format!("{label}: "));
    line("prompt", info.prompt.lines().next().unwrap_or_default());
    for more in info.prompt.lines().skip(1) {
        println!("  {:<14}{more}", "");
    }
    line("apps", &t.apps.iter().map(|a| a.display_name()).collect::<Vec<_>>().join(", "));
    let model = info.model.as_deref().map(|m| format!(", model {m}")).unwrap_or_default()
        + &info.effort.as_deref().map(|e| format!(", effort {e}")).unwrap_or_default();
    line("agent", &format!("{}{model}", t.agent.map_or("—", |a| a.as_str())));
    let source =
        info.permission_source.as_deref().and_then(|s| s.parse::<craftcrew_proto::PermissionSource>().ok()).map(|s| format!(" — {}", s.label()));
    line("mode", &format!("{} ({}){}", t.permission.label(), t.permission, source.unwrap_or_default()));
    if let Some(batch) = &info.batch_id {
        line("batch", batch);
    }
    if let Some(parent) = &info.parent {
        line("continues", &format!("task {parent}"));
    }
    line("created", &craftcrew_core::time::utc_minute(t.created_at));
    if let (Some(a), Some(b)) = (t.started_at, t.finished_at) {
        line("duration", &duration(b - a));
    }
    if let Some(session) = &info.session_id {
        line("session", session);
    }
    line("folder", &info.workdir);
    for folder in &info.folders {
        line("material", folder);
    }
    let dir = Path::new(&info.workdir);
    let shots: Vec<String> = std::fs::read_dir(dir.join("screenshots"))
        .map(|r| r.filter_map(Result::ok).map(|e| e.file_name().to_string_lossy().into_owned()).collect())
        .unwrap_or_default();
    let mut shots = shots;
    shots.sort();
    line(&format!("screenshots ({})", shots.len()), if shots.is_empty() { "—" } else { "" });
    for s in &shots {
        println!("    {}", dir.join("screenshots").join(s).display());
    }
    let (_, names) = files(dir);
    line("files", if names.is_empty() { "—" } else { "" });
    for n in &names {
        println!("    {}", dir.join(n).display());
    }
    let continued: Vec<TaskSummary> = client.call("tasks.list", &json!({"parent": t.id})).unwrap_or_default();
    if !continued.is_empty() {
        line("continued by", &continued.iter().map(|c| format!("{} ({})", c.id, state_label(c.state))).collect::<Vec<_>>().join(", "));
    }
    if let Some(text) = &info.final_text {
        println!("\nFinal text:\n{}", text.trim());
    }
    if let Some(e) = &info.error {
        println!("\nError: {e}");
    }
    if t.state.is_terminal() && info.session_id.is_some() {
        println!("\nContinue the same session: `craftcrew continue {} \"…\"`", t.id);
    }
    Ok(())
}

/// `craftcrew attach <id|batch>`: follow a task, or every task of a batch, live.
pub fn attach(client: &Client, what: &str) -> Result<(), String> {
    // Subscribed first: nothing that happens from now on is missed.
    let pushes = client.subscribe().map_err(|e| e.to_string())?;
    let tasks = match get(client, what) {
        Ok(info) => vec![info.summary],
        Err(not_a_task) => {
            let batch: Vec<TaskSummary> = client.call("tasks.list", &json!({"batch": what})).map_err(|e| e.to_string())?;
            if batch.is_empty() {
                return Err(not_a_task);
            }
            let mut batch = batch;
            batch.reverse();
            batch
        }
    };
    follow(client, &pushes, &tasks)
}

/// `craftcrew continue <id> "<prompt>"`: the same agent session goes on (Claude `--resume`, Codex
/// `exec resume`) in the same task folder; shown live unless `detach`.
pub fn continue_task(client: &Client, id: &str, prompt: &str, model: Option<String>, effort: Option<String>, detach: bool) -> Result<(), String> {
    let pushes = if detach { None } else { Some(client.subscribe().map_err(|e| e.to_string())?) };
    let child: TaskSummary =
        client.call("tasks.continue", &json!({"id": id, "prompt": prompt, "model": model, "effort": effort})).map_err(|e| e.to_string())?;
    match pushes {
        None => {
            println!("{} continued: task {}", prefix(&child), child.id);
            Ok(())
        }
        Some(pushes) => follow(client, &pushes, std::slice::from_ref(&child)),
    }
}

/// `craftcrew resume <id> [--detach]`: an interrupted, cancelled or limited task goes back into the
/// queue and its agent resumes the session it had.
pub fn resume(client: &Client, id: &str, detach: bool) -> Result<(), String> {
    let pushes = if detach { None } else { Some(client.subscribe().map_err(|e| e.to_string())?) };
    let task: TaskSummary = client.call("tasks.resume", &json!({"id": id})).map_err(|e| e.to_string())?;
    match pushes {
        None => {
            println!("{} resumed: task {} is {}", prefix(&task), task.id, state_label(task.state));
            Ok(())
        }
        Some(pushes) => follow(client, &pushes, std::slice::from_ref(&task)),
    }
}

/// `craftcrew cancel <id>` / `craftcrew cancel --all`.
pub fn cancel(client: &Client, id: Option<&str>) -> Result<(), String> {
    let cancelled: Vec<TaskSummary> = match id {
        Some(id) => vec![client.call("tasks.cancel", &json!({"id": id})).map_err(|e| e.to_string())?],
        None => client.call("tasks.cancel_all", &json!({})).map_err(|e| e.to_string())?,
    };
    if cancelled.is_empty() {
        println!("No task is running or waiting.");
    }
    for t in &cancelled {
        println!("{} {}: {}", prefix(t), t.id, if t.state == TaskState::Cancelled { "cancelled" } else { "cancelling…" });
    }
    Ok(())
}

/// `craftcrew open <id>`: the task folder in Finder (`open`), Explorer on Windows, `xdg-open` elsewhere
/// (`CRAFTCREW_OPEN` replaces it in tests).
pub fn open(client: &Client, id: &str) -> Result<(), String> {
    let info = get(client, id)?;
    let dir = Path::new(&info.workdir);
    if !dir.is_dir() {
        return Err(format!("folder {} does not exist yet: task {} has not started", dir.display(), info.summary.id));
    }
    let tool = std::env::var_os("CRAFTCREW_OPEN").filter(|v| !v.is_empty()).unwrap_or_else(|| {
        if cfg!(target_os = "macos") {
            "/usr/bin/open"
        } else if cfg!(windows) {
            "explorer"
        } else {
            "xdg-open"
        }
        .into()
    });
    let status = std::process::Command::new(&tool).arg(dir).status().map_err(|e| format!("{}: {e}", Path::new(&tool).display()))?;
    // Explorer answers 1 also when it opened the folder.
    if !status.success() && !cfg!(windows) {
        return Err(format!("`open {}` failed ({status})", dir.display()));
    }
    println!("{}", dir.display());
    Ok(())
}

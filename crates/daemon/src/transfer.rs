//! `transfer`, `transfer.options` and `exchange.clean`.
//!
//! A transfer without AI is a task of its own (`kind = transfer`): made at once and run on a
//! thread of its own by the scheduler, through the CraftCrew hub's backend for that task
//! (`craftcrew_core::transfer`), so its requests are decided by the same permission policy and
//! recorded as its events. With `with_agent`, or when an app cannot do a step without AI, an
//! agent task ("one agent for all", both apps) is enqueued instead, told what to do; one found
//! out only while running continues the failed transfer task (`parent`).
//!
//! `transfer.options {app}` says what the Transfer screen offers for an app: its open documents
//! (`ui.inspect`, read only while it runs with its channel; it is not started for this, and the
//! call is not recorded as a task), the formats it exports and whether it places and opens,
//! checked against its installed version's commands when they are stored.
//!
//! `exchange.clean` deletes the files in `~/CraftCrew/exchange/` older than a number of days (or
//! only lists them); nothing else ever deletes them.

use std::collections::BTreeSet;
use std::time::{Duration, SystemTime};

use craftcrew_core::config::load_config;
use craftcrew_core::paths::Dir;
use craftcrew_core::permissions::{record_dangerous_run, resolve_permission};
use craftcrew_core::repo::{NewTask, TaskOutcome, finish_task, get_task, insert_audit, insert_task, set_task_state};
use craftcrew_core::runner::TaskSpec;
use craftcrew_core::transfer::{TransferError, agent_prompt, apps, format_name, source_text, supported, validate};
use craftcrew_proto::ipc::{AppState, ExchangeCleaned, TransferOptions, TransferRequest, TransferStarted};
use craftcrew_proto::{AgentEvent, CraftApp, RunMode, TaskKind, TaskState};
use serde_json::json;

use crate::Daemon;

/// The prompt of a transfer task, as the history shows it.
fn title(t: &TransferRequest) -> String {
    let mut text = match t.from {
        Some(_) => format!("Transfer {} → {}: {}, {}", source_text(t), t.to.display_name(), format_name(&t.format), t.as_.label()),
        None => format!("Transfer: {} → {}, {}", source_text(t), t.to.display_name(), t.as_.label()),
    };
    if let Some(name) = &t.name {
        text.push_str(&format!(", name \"{name}\""));
    }
    text
}

/// The stored commands of `app`'s installed version, when there are any (the app is not
/// started for this).
fn stored_ids(d: &Daemon, app: CraftApp) -> Option<BTreeSet<String>> {
    crate::commands::commands(d, app, None, false, None).ok().map(|c| c.commands.into_iter().map(|c| c.id).collect())
}

/// Where a transfer comes from when it is not asked for on its own: a recipe step.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Origin {
    /// The step's mode (after an explicit choice, before the apps' defaults).
    pub step_permission: Option<craftcrew_proto::PermissionMode>,
    /// The tasks it makes go into this batch (the recipe run).
    pub batch_id: Option<String>,
}

/// `transfer`: start it, without AI or through an agent.
pub fn start(d: &Daemon, t: TransferRequest) -> Result<TransferStarted, String> {
    start_in(d, t, &Origin::default())
}

/// [`start`] for a recipe step.
pub fn start_in(d: &Daemon, t: TransferRequest, origin: &Origin) -> Result<TransferStarted, String> {
    validate(&t)?;
    // What the installed versions cannot do is known before anything is asked of them.
    let from = match t.from {
        Some(app) => stored_ids(d, app),
        None => Some(BTreeSet::new()),
    };
    let unsupported = match (from, stored_ids(d, t.to)) {
        (Some(from), Some(to)) => supported(&t, &from, &to).err(),
        _ => None,
    };
    if t.with_agent || unsupported.is_some() {
        let task = to_agent(d, &t, unsupported.as_deref(), None, origin)?;
        let reason = unsupported
            .map_or_else(|| "a transfer with an agent was chosen".to_owned(), |why| format!("transfer without AI is not supported: {why}"));
        return Ok(TransferStarted { task, agent_reason: Some(reason) });
    }
    let config = load_config(&d.paths).map_err(|e| e.to_string())?;
    let apps = apps(&t);
    let (permission, source) = resolve_permission(t.permission, origin.step_permission, &apps, &config);
    let new = NewTask {
        batch_id: origin.batch_id.clone(),
        kind: TaskKind::Transfer,
        mode: None,
        apps,
        agent: None,
        permission,
        permission_source: Some(source.as_str().to_owned()),
        prompt: title(&t),
        workdir: None,
        parent_task_id: None,
    };
    let task =
        d.db.transaction(|tx| {
            let task = insert_task(tx, &new)?;
            set_task_state(tx, &task.id, TaskState::Running)?;
            record_dangerous_run(tx, &task)?;
            get_task(tx, &task.id).map(|t| t.unwrap_or(task))
        })
        .map_err(|e| e.to_string())?;
    log::info!("task {}: {}", task.id, task.prompt);
    let summary = crate::runner::summary(&task);
    d.server.push(&craftcrew_proto::ipc::Push::Task(summary.clone()));
    crate::runner::start_job(d, crate::runner::Job::Transfer { id: task.id.clone(), request: t, origin: origin.clone() });
    Ok(TransferStarted { task: summary, agent_reason: None })
}

/// Enqueue an agent task for `t`: one agent for both apps.
fn to_agent(
    d: &Daemon,
    t: &TransferRequest,
    why: Option<&str>,
    parent: Option<String>,
    origin: &Origin,
) -> Result<craftcrew_proto::ipc::TaskSummary, String> {
    let config = load_config(&d.paths).map_err(|e| e.to_string())?;
    let spec = TaskSpec {
        mode: RunMode::Single,
        apps: apps(t),
        agent: t.agent.unwrap_or(config.default_agent),
        prompt: agent_prompt(t, &d.paths.dir(Dir::Exchange), why),
        permission: t.permission,
        max_turns: None,
        model: None,
        effort: None,
        batch_id: origin.batch_id.clone(),
        parent,
        step_permission: origin.step_permission,
        both: false,
        headless: false,
        input: None,
        folders: Vec::new(),
    };
    crate::runner::submit(d, &spec)?.into_iter().next().ok_or_else(|| "the agent task was not created".to_owned())
}

/// The transfer task `id`, on its own thread.
pub fn run_task(d: &Daemon, id: &str, t: &TransferRequest, origin: &Origin) {
    let event = |e: AgentEvent| crate::app_calls::record_event(d, id, e);
    let outcome = crate::hub::for_task(d, id).map(|(hub, mut backend)| craftcrew_core::transfer::run(&hub, &mut backend, t));
    let (state, final_text, error) = match outcome {
        Ok(Ok(done)) => {
            let text = done.summary_text(t);
            event(AgentEvent::Done { ok: true, final_text: Some(text.clone()) });
            (TaskState::Done, Some(text), None)
        }
        Ok(Err(TransferError::Unsupported(why))) => {
            let error = match to_agent(d, t, Some(&why), Some(id.to_owned()), origin) {
                Ok(agent) => format!("transfer without AI is not supported: {why}; an agent continues in task {}", agent.id),
                Err(e) => format!("transfer without AI is not supported: {why}; the agent was not started: {e}"),
            };
            event(AgentEvent::Error { message: error.clone() });
            (TaskState::Failed, None, Some(error))
        }
        Ok(Err(TransferError::Failed(e))) | Err(e) => {
            event(AgentEvent::Error { message: e.clone() });
            (TaskState::Failed, None, Some(e))
        }
    };
    // Cancelled meanwhile: it stays so.
    let cancelled = d.db.with(|c| get_task(c, id)).ok().flatten().is_some_and(|task| task.state == TaskState::Cancelled);
    if !cancelled {
        let done = TaskOutcome { state, final_text, error, usage: None };
        if let Err(e) = d.db.with(|c| finish_task(c, id, &done)) {
            log::warn!("task {id}: finish: {e}");
        }
    }
    crate::runner::push_task(d, id);
    log::info!("task {id}: {state}");
}

/// `transfer.options {app}`.
pub fn options(d: &Daemon, app: CraftApp) -> Result<TransferOptions, String> {
    let ids = stored_ids(d, app);
    let mut options = craftcrew_core::transfer::options(app, ids.as_ref());
    let status = craftcrew_craft::status_of(&crate::methods::manage_config(d)?.scan, app);
    let name = app.display_name();
    match status.state {
        AppState::RunningWithChannel => match crate::app_calls::channel_call(d, app, "ui.inspect", json!({}), true) {
            Ok(inspect) => {
                options.documents = craftcrew_core::transfer::documents(&inspect);
                if options.documents.is_empty() {
                    options.documents_note = Some(format!("{name} has no open documents."));
                }
            }
            Err(e) => options.documents_note = Some(format!("{name} did not say what is open: {e}")),
        },
        AppState::NotInstalled => options.documents_note = Some(format!("{name} is not installed.")),
        AppState::NotRunning => options.documents_note = Some(format!("{name} is not running; the transfer starts it.")),
        AppState::RunningWithoutChannel => {
            options.documents_note = Some(format!("{name} is running without the control channel; the transfer needs it restarted with it."));
        }
    }
    Ok(options)
}

/// `exchange.clean`: the files in `exchange/` older than `older_than_days`, deleted unless
/// `dry_run`. Written to the audit log when something is deleted.
pub fn clean(d: &Daemon, older_than_days: u32, dry_run: bool) -> Result<ExchangeCleaned, String> {
    let dir = d.paths.dir(Dir::Exchange);
    let age = Duration::from_secs(u64::from(older_than_days) * 86_400);
    let stale = craftcrew_core::transfer::stale_files(&dir, age, SystemTime::now())?;
    let mut files = Vec::new();
    let mut bytes = 0;
    for (path, len) in &stale {
        if !dry_run && let Err(e) = std::fs::remove_file(path) {
            if e.kind() == std::io::ErrorKind::NotFound {
                continue;
            }
            return Err(format!("{}: {e}", path.display()));
        }
        files.push(path.display().to_string());
        bytes += len;
    }
    if !dry_run && !files.is_empty() {
        let details = json!({"dir": dir, "older_than_days": older_than_days, "files": files.len(), "bytes": bytes});
        if let Err(e) = d.db.with(|c| insert_audit(c, "exchange_clean", None, &details)) {
            log::warn!("audit exchange_clean: {e}");
        }
        log::info!("exchange folder: deleted {} files older than {older_than_days} days", files.len());
    }
    Ok(ExchangeCleaned { dir: dir.display().to_string(), files, bytes, deleted: !dry_run })
}

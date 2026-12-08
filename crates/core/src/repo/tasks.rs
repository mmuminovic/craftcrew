//! `tasks`: every agent run, app command, transfer and recipe step.

use std::hash::{BuildHasher, Hasher, RandomState};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use craftcrew_proto::ending::EndReason;
use craftcrew_proto::{AgentKind, CraftApp, PermissionMode, RunMode, TaskKind, TaskState};
use rusqlite::{Connection, OptionalExtension, Row, params, params_from_iter};
use serde_json::Value;

use super::{json, json_opt, limit, parse, parse_opt, path_opt, to_json};
use crate::db::{DbError, now_ms};

/// Length of a task ID: 6 characters `[a-z0-9]`, short enough to type.
pub const ID_LEN: usize = 6;

/// Tries before giving up on finding an unused ID (36⁶ ≈ 2 billion, so one almost always does).
const ID_ATTEMPTS: usize = 16;

/// A task to add; it starts `Queued`.
#[derive(Debug, Clone, PartialEq)]
pub struct NewTask {
    /// Tasks started together by one prompt share it.
    pub batch_id: Option<String>,
    pub kind: TaskKind,
    pub mode: Option<RunMode>,
    pub apps: Vec<CraftApp>,
    pub agent: Option<AgentKind>,
    pub permission: PermissionMode,
    /// Where `permission` came from (explicit choice, recipe step, app default, global).
    pub permission_source: Option<String>,
    pub prompt: String,
    /// `~/CraftCrew/tasks/<id>/`.
    pub workdir: Option<PathBuf>,
    pub parent_task_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Task {
    pub id: String,
    pub batch_id: Option<String>,
    pub kind: TaskKind,
    pub mode: Option<RunMode>,
    pub apps: Vec<CraftApp>,
    pub agent: Option<AgentKind>,
    pub permission: PermissionMode,
    pub permission_source: Option<String>,
    pub prompt: String,
    pub state: TaskState,
    /// The agent's session, for resuming it.
    pub session_id: Option<String>,
    pub workdir: Option<PathBuf>,
    pub parent_task_id: Option<String>,
    pub created_at: i64,
    pub started_at: Option<i64>,
    pub finished_at: Option<i64>,
    pub final_text: Option<String>,
    pub error: Option<String>,
    pub usage: Option<Value>,
    /// The model asked for; `None`: `[agents.<agent>] model`, then the CLI's own.
    pub model: Option<String>,
    /// The effort asked for; `None`: `[agents.<agent>] effort`, then the CLI's own.
    pub effort: Option<String>,
    /// Most turns; `None`: the config's `max_turns`.
    pub max_turns: Option<u32>,
    /// It works in headless sessions (`<app>-cli mcp`), not in the apps' windows.
    pub headless: bool,
    /// Folders with the material it works from (absolute).
    pub folders: Vec<PathBuf>,
    /// The session it is a message of (`sessions`), not the agent's own session.
    pub crew_session: Option<String>,
    /// Why a message of a session did not resume the agent's conversation of the one before:
    /// `context` (it had grown too big) or `user` (asked for); `None`: it resumed, or there was
    /// nothing to resume.
    pub fresh_reason: Option<String>,
    /// Its part in a message done by a crew (a session with an agent per app): `coordinator`,
    /// `step` or `merge`; the message's tasks share `batch_id` (the coordinator's id).
    pub crew_role: Option<String>,
    /// A `step`: its id in the coordinator's plan.
    pub crew_step: Option<String>,
    /// A `coordinator`: what its steps need of the message (JSON; `craftcrew_daemon::crew`).
    pub crew_json: Option<String>,
    /// The conversation of its session it belongs to: `single`, `app:<id>`, `coordinator`, `plan`;
    /// `None`: a task from before migration 19, or one outside a session.
    pub lane: Option<String>,
    /// What the user marked a session's message as: `talk` (talk only: nothing is made) or
    /// `review` (written while a plan or a phase waits for a decision: answered, nothing changed);
    /// `None`: the agent tells talk from work itself.
    pub intent: Option<String>,
    /// Its part in its session's work in phases: `plan:<project>`, `phase:<project>:<n>:<run>` or
    /// `talk:<project>` (`craftcrew_proto::ipc::PhasePart`); `None`: none.
    pub phase: Option<String>,
    /// The prompt template the message was sent with (its id).
    pub template: Option<String>,
    /// Why its last run ended without finishing; `None`: it ended well, or has not run.
    pub end_reason: Option<EndReason>,
    /// How many times CraftCrew sent it back to go on by itself (out of turns, the daemon stopped
    /// under it) since the user last started it.
    pub auto_continued: u32,
}

/// How a task ended.
#[derive(Debug, Clone, PartialEq)]
pub struct TaskOutcome {
    pub state: TaskState,
    pub final_text: Option<String>,
    pub error: Option<String>,
    pub usage: Option<Value>,
}

/// Which tasks `list_tasks` returns; empty means all.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TaskFilter {
    pub state: Option<TaskState>,
    pub batch_id: Option<String>,
    /// The batch id starts with this (what people type of it).
    pub batch_prefix: Option<String>,
    pub parent_task_id: Option<String>,
    /// One of the task's apps.
    pub app: Option<CraftApp>,
    pub limit: Option<u32>,
}

pub const COLUMNS: &str = "id, batch_id, kind, mode, apps_json, agent, permission, permission_source, prompt, state, session_id, workdir, \
                       parent_task_id, created_at, started_at, finished_at, final_text, error, usage_json, model, effort, max_turns, headless, folders_json, crew_session_id, \
                       fresh_reason, crew_role, crew_step, crew_json, lane, intent, phase, template, end_reason, auto_continued";

pub(super) fn from_row(row: &Row<'_>) -> rusqlite::Result<Task> {
    Ok(Task {
        id: row.get("id")?,
        batch_id: row.get("batch_id")?,
        kind: parse(row, "kind")?,
        mode: parse_opt(row, "mode")?,
        apps: json(row, "apps_json")?,
        agent: parse_opt(row, "agent")?,
        permission: parse(row, "permission")?,
        permission_source: row.get("permission_source")?,
        prompt: row.get("prompt")?,
        state: parse(row, "state")?,
        session_id: row.get("session_id")?,
        workdir: path_opt(row, "workdir")?,
        parent_task_id: row.get("parent_task_id")?,
        created_at: row.get("created_at")?,
        started_at: row.get("started_at")?,
        finished_at: row.get("finished_at")?,
        final_text: row.get("final_text")?,
        error: row.get("error")?,
        usage: json_opt(row, "usage_json")?,
        model: row.get("model")?,
        effort: row.get("effort")?,
        max_turns: row.get("max_turns")?,
        headless: row.get::<_, i64>("headless")? != 0,
        folders: json(row, "folders_json")?,
        crew_session: row.get("crew_session_id")?,
        fresh_reason: row.get("fresh_reason")?,
        crew_role: row.get("crew_role")?,
        crew_step: row.get("crew_step")?,
        crew_json: row.get("crew_json")?,
        lane: row.get("lane")?,
        intent: row.get("intent")?,
        phase: row.get("phase")?,
        template: row.get("template")?,
        end_reason: parse_opt(row, "end_reason")?,
        auto_continued: row.get("auto_continued")?,
    })
}

/// A fresh random ID: 6 characters `[a-z0-9]`.
pub(super) fn new_task_id() -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    // RandomState is seeded from the OS; the time and counter make every call different.
    let mut hasher = RandomState::new().build_hasher();
    hasher.write_u128(SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos()));
    hasher.write_u64(COUNTER.fetch_add(1, Ordering::Relaxed));
    let mut n = hasher.finish();
    (0..ID_LEN)
        .map(|_| {
            let digit = (n % 36) as u32;
            n /= 36;
            char::from_digit(digit, 36).unwrap_or('0')
        })
        .collect()
}

/// Add a task with a new ID; it starts `Queued`.
pub fn insert_task(conn: &Connection, task: &NewTask) -> Result<Task, DbError> {
    for _ in 0..ID_ATTEMPTS {
        match insert_task_with_id(conn, &new_task_id(), task) {
            Err(DbError::Sqlite(e)) if e.sqlite_error().is_some_and(|e| e.extended_code == rusqlite::ffi::SQLITE_CONSTRAINT_PRIMARYKEY) => {}
            other => return other,
        }
    }
    Err(DbError::NoFreeTaskId)
}

fn insert_task_with_id(conn: &Connection, id: &str, task: &NewTask) -> Result<Task, DbError> {
    conn.prepare_cached(
        "INSERT INTO tasks (id, batch_id, kind, mode, apps_json, agent, permission, permission_source, prompt, state, workdir,
             parent_task_id, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
    )?
    .execute(params![
        id,
        task.batch_id,
        task.kind.as_str(),
        task.mode.map(RunMode::as_str),
        to_json(&task.apps)?,
        task.agent.map(AgentKind::as_str),
        task.permission.as_str(),
        task.permission_source,
        task.prompt,
        TaskState::Queued.as_str(),
        task.workdir.as_ref().map(|p| p.to_string_lossy()),
        task.parent_task_id,
        now_ms(),
    ])?;
    get_task(conn, id)?.ok_or_else(|| DbError::TaskNotFound(id.to_owned()))
}

pub fn get_task(conn: &Connection, id: &str) -> Result<Option<Task>, DbError> {
    Ok(conn.prepare_cached(&format!("SELECT {COLUMNS} FROM tasks WHERE id = ?1"))?.query_row([id], from_row).optional()?)
}

/// Tasks matching `filter`, newest first: one query, with every filter and the limit in it, so
/// a list of a hundred reads a hundred rows however long the history is.
pub fn list_tasks(conn: &Connection, filter: &TaskFilter) -> Result<Vec<Task>, DbError> {
    let (sql, args) = list_query(filter);
    let mut stmt = conn.prepare_cached(&sql)?;
    Ok(stmt.query_map(params_from_iter(args), from_row)?.collect::<Result<_, _>>()?)
}

/// The query of [`list_tasks`] and its arguments.
fn list_query(filter: &TaskFilter) -> (String, Vec<rusqlite::types::Value>) {
    let mut sql = format!("SELECT {COLUMNS} FROM tasks WHERE 1 = 1");
    let mut args: Vec<rusqlite::types::Value> = Vec::new();
    if let Some(state) = filter.state {
        sql.push_str(" AND state = ?");
        args.push(state.as_str().to_owned().into());
    }
    if let Some(batch) = &filter.batch_id {
        sql.push_str(" AND batch_id = ?");
        args.push(batch.clone().into());
    }
    if let Some(prefix) = &filter.batch_prefix {
        // Exactly as typed (LIKE would ignore case and read `%` and `_` as patterns).
        sql.push_str(" AND substr(batch_id, 1, length(?)) = ?");
        args.push(prefix.clone().into());
        args.push(prefix.clone().into());
    }
    if let Some(parent) = &filter.parent_task_id {
        sql.push_str(" AND parent_task_id = ?");
        args.push(parent.clone().into());
    }
    if let Some(app) = filter.app {
        // `apps_json` is a list of names: ["vectorcraft","photocraft"].
        sql.push_str(" AND apps_json LIKE ?");
        args.push(format!("%\"{}\"%", app.as_str()).into());
    }
    sql.push_str(" ORDER BY created_at DESC, rowid DESC LIMIT ?");
    args.push(limit(filter.limit).into());
    (sql, args)
}

/// The states of a task that is over for good (`limited` waits for the plan's limit and goes on).
const ENDED: &str = "'done', 'failed', 'cancelled'";

/// Fill `temp.prune_keep` with the tasks whose events a cleanup never removes, and say how many:
/// every task that has not ended, and the tasks of each session's last message (the session's
/// newest task; done by a crew: every task of that crew, as `craftcrew_daemon::sessions` tells
/// messages apart). The table lives with the connection and is filled again by the next call.
pub fn mark_kept_tasks(conn: &Connection) -> Result<u64, DbError> {
    conn.execute_batch("CREATE TEMP TABLE IF NOT EXISTS prune_keep (id TEXT PRIMARY KEY) WITHOUT ROWID; DELETE FROM temp.prune_keep;")?;
    conn.execute(&format!("INSERT OR IGNORE INTO temp.prune_keep SELECT id FROM tasks WHERE state NOT IN ({ENDED})"), [])?;
    conn.execute(
        "INSERT OR IGNORE INTO temp.prune_keep
         WITH last AS (
             SELECT crew_session_id AS session, id, crew_role, COALESCE(batch_id, id) AS crew,
                    ROW_NUMBER() OVER (PARTITION BY crew_session_id ORDER BY created_at DESC, rowid DESC) AS n
             FROM tasks WHERE crew_session_id IS NOT NULL
         )
         SELECT t.id FROM tasks t JOIN last l ON l.n = 1 AND t.crew_session_id = l.session
         WHERE t.id = l.id OR (t.crew_role IS NOT NULL AND l.crew_role IS NOT NULL AND COALESCE(t.batch_id, t.id) = l.crew)",
        [],
    )?;
    let kept: i64 = conn.query_row("SELECT COUNT(*) FROM temp.prune_keep", [], |r| r.get(0))?;
    Ok(u64::try_from(kept).unwrap_or_default())
}

/// The condition of an app command old enough to go: ended, made before `?1`, not kept.
const OLD_APP_COMMAND: &str =
    "kind = 'app_command' AND created_at < ?1 AND state IN ('done', 'failed', 'cancelled') AND id NOT IN (SELECT id FROM temp.prune_keep)";

/// How many app-command tasks made before `before` a cleanup removes ([`mark_kept_tasks`] first).
pub fn count_old_app_commands(conn: &Connection, before: i64) -> Result<u64, DbError> {
    let count: i64 = conn.query_row(&format!("SELECT COUNT(*) FROM tasks WHERE {OLD_APP_COMMAND}"), [before], |r| r.get(0))?;
    Ok(u64::try_from(count).unwrap_or_default())
}

/// Remove at most `max` of them, with their events and approvals; returns how many tasks went
/// and how many events with them. Call it in a transaction, so both numbers are of the same rows.
pub fn delete_old_app_commands(conn: &Connection, before: i64, max: u32) -> Result<(usize, u64), DbError> {
    let step = format!("SELECT id FROM tasks WHERE {OLD_APP_COMMAND} ORDER BY rowid LIMIT ?2");
    let events: i64 = conn.query_row(&format!("SELECT COUNT(*) FROM events WHERE task_id IN ({step})"), params![before, max], |r| r.get(0))?;
    let tasks = conn.execute(&format!("DELETE FROM tasks WHERE id IN ({step})"), params![before, max])?;
    Ok((tasks, u64::try_from(events).unwrap_or_default()))
}

/// The tasks whose files in `prompts/` are still of use: not ended, or ended at or after `since`.
pub fn tasks_in_use(conn: &Connection, since: i64) -> Result<std::collections::HashSet<String>, DbError> {
    let mut stmt = conn.prepare(&format!("SELECT id FROM tasks WHERE state NOT IN ({ENDED}) OR COALESCE(finished_at, created_at) >= ?1"))?;
    Ok(stmt.query_map([since], |r| r.get::<_, String>(0))?.collect::<Result<_, _>>()?)
}

/// Move the task to `state`. The first `Running` sets `started_at`; a terminal state sets
/// `finished_at`.
pub fn set_task_state(conn: &Connection, id: &str, state: TaskState) -> Result<(), DbError> {
    let changed = conn
        .prepare_cached(
            "UPDATE tasks SET state = ?2,
                 started_at = CASE WHEN ?3 THEN COALESCE(started_at, ?5) ELSE started_at END,
                 finished_at = CASE WHEN ?4 THEN ?5 ELSE finished_at END
             WHERE id = ?1",
        )?
        .execute(params![id, state.as_str(), state == TaskState::Running, state.is_terminal(), now_ms()])?;
    found(changed, id)
}

/// The scheduler takes a task that waits: `queued` or `limited` → `running` (the first time sets
/// `started_at`). `false`: it no longer waits (cancelled or taken since the queue was read), so it
/// must not be started.
pub fn claim_task(conn: &Connection, id: &str) -> Result<bool, DbError> {
    let changed = conn
        .prepare_cached(
            "UPDATE tasks SET state = 'running', started_at = COALESCE(started_at, ?2)
             WHERE id = ?1 AND state IN ('queued', 'limited')",
        )?
        .execute(params![id, now_ms()])?;
    changed_or_missing(conn, changed, id)
}

/// `from` → `to`, only while the task is still `from` (waiting for an approval and back: a task
/// that ended meanwhile stays ended). `false`: it was in another state, and nothing changed.
pub fn move_task_state(conn: &Connection, id: &str, from: TaskState, to: TaskState) -> Result<bool, DbError> {
    let changed = conn
        .prepare_cached(
            "UPDATE tasks SET state = ?3,
                 started_at = CASE WHEN ?4 THEN COALESCE(started_at, ?6) ELSE started_at END,
                 finished_at = CASE WHEN ?5 THEN ?6 ELSE finished_at END
             WHERE id = ?1 AND state = ?2",
        )?
        .execute(params![id, from.as_str(), to.as_str(), to == TaskState::Running, to.is_terminal(), now_ms()])?;
    changed_or_missing(conn, changed, id)
}

/// The model, effort and most turns an agent task asked for.
pub fn set_task_options(conn: &Connection, id: &str, model: Option<&str>, effort: Option<&str>, max_turns: Option<u32>) -> Result<(), DbError> {
    let changed = conn
        .prepare_cached("UPDATE tasks SET model = ?2, effort = ?3, max_turns = ?4 WHERE id = ?1")?
        .execute(params![id, model, effort, max_turns])?;
    found(changed, id)
}

/// Make a task work in headless sessions (or not).
pub fn set_task_headless(conn: &Connection, id: &str, headless: bool) -> Result<(), DbError> {
    let changed = conn.prepare_cached("UPDATE tasks SET headless = ?2 WHERE id = ?1")?.execute(params![id, i64::from(headless)])?;
    found(changed, id)
}

/// The folders with a task's material.
pub fn set_task_folders(conn: &Connection, id: &str, folders: &[PathBuf]) -> Result<(), DbError> {
    let changed = conn.prepare_cached("UPDATE tasks SET folders_json = ?2 WHERE id = ?1")?.execute(params![id, to_json(&folders)?])?;
    found(changed, id)
}

/// Every file and folder any task was given as material, each once (`media.info` and
/// `media.poster` read only there and in the workspace).
pub fn material_paths(conn: &Connection) -> Result<Vec<PathBuf>, DbError> {
    let mut stmt = conn.prepare_cached("SELECT DISTINCT folders_json FROM tasks WHERE folders_json != '[]'")?;
    let rows = stmt.query_map([], |row| json::<Vec<PathBuf>>(row, "folders_json"))?;
    let mut all: Vec<PathBuf> = Vec::new();
    for folders in rows {
        for path in folders? {
            if !all.contains(&path) {
                all.push(path);
            }
        }
    }
    Ok(all)
}

/// Why a message of a session starts a fresh agent conversation (`context` | `user`).
pub fn set_task_fresh_reason(conn: &Connection, id: &str, reason: &str) -> Result<(), DbError> {
    let changed = conn.prepare_cached("UPDATE tasks SET fresh_reason = ?2 WHERE id = ?1")?.execute(params![id, reason])?;
    found(changed, id)
}

/// Its part in a message done by a crew: `role` (`coordinator` | `step` | `merge`), the message
/// (`batch_id` = the coordinator's id), a step's id, the coordinator's JSON.
pub fn set_task_crew(conn: &Connection, id: &str, role: &str, batch: &str, step: Option<&str>, json: Option<&str>) -> Result<(), DbError> {
    let changed = conn
        .prepare_cached("UPDATE tasks SET crew_role = ?2, batch_id = ?3, crew_step = ?4, crew_json = ?5 WHERE id = ?1")?
        .execute(params![id, role, batch, step, json])?;
    found(changed, id)
}

/// The conversation of its session a task belongs to, and what the user marked it as.
pub fn set_task_lane(conn: &Connection, id: &str, lane: &str, intent: Option<&str>) -> Result<(), DbError> {
    let changed = conn.prepare_cached("UPDATE tasks SET lane = ?2, intent = ?3 WHERE id = ?1")?.execute(params![id, lane, intent])?;
    found(changed, id)
}

/// A task's part in its session's work in phases (`tasks.phase`).
pub fn set_task_phase(conn: &Connection, id: &str, phase: &str) -> Result<(), DbError> {
    let changed = conn.prepare_cached("UPDATE tasks SET phase = ?2 WHERE id = ?1")?.execute(params![id, phase])?;
    found(changed, id)
}

/// The prompt template a message was sent with (`tasks.template`).
pub fn set_task_template(conn: &Connection, id: &str, template: &str) -> Result<(), DbError> {
    let changed = conn.prepare_cached("UPDATE tasks SET template = ?2 WHERE id = ?1")?.execute(params![id, template])?;
    found(changed, id)
}

/// Back in the queue: started anew by the runner, resuming its session if it has one. Only a
/// task that failed, was cancelled or is limited; `false`: it is in another state (it works, or it
/// is in the queue already), and nothing changed. The user's own restart counts anew: why its
/// last run ended and how often it went on by itself are forgotten.
pub fn requeue_task(conn: &Connection, id: &str) -> Result<bool, DbError> {
    let changed = conn
        .prepare_cached(
            "UPDATE tasks SET state = 'queued', finished_at = NULL, error = NULL, auto_continued = 0, end_reason = NULL
             WHERE id = ?1 AND state IN ('failed', 'cancelled', 'limited')",
        )?
        .execute([id])?;
    changed_or_missing(conn, changed, id)
}

/// A task found working when the daemon starts (it stopped under it) goes back in the queue to go
/// on by itself, with `end_reason = interrupted` on it: once, so a task the daemon keeps stopping
/// under does not go round for ever. `false`: it does not work, or it was sent on like this
/// already (its `end_reason` is still `interrupted`), and nothing changed.
pub fn requeue_interrupted(conn: &Connection, id: &str) -> Result<bool, DbError> {
    let changed = conn
        .prepare_cached(
            "UPDATE tasks SET state = 'queued', end_reason = 'interrupted'
             WHERE id = ?1 AND state IN ('running', 'waiting_approval') AND COALESCE(end_reason, '') != 'interrupted'",
        )?
        .execute([id])?;
    changed_or_missing(conn, changed, id)
}

/// The user asked to stop a task that works: `end_reason = cancelled` on it at once, before its
/// agent has stopped, so a daemon that goes down in between ends it as cancelled at its next
/// start instead of sending it on. `false`: it does not work (any more), and nothing changed.
pub fn mark_cancelling(conn: &Connection, id: &str) -> Result<bool, DbError> {
    let changed =
        conn.prepare_cached("UPDATE tasks SET end_reason = 'cancelled' WHERE id = ?1 AND state IN ('running', 'waiting_approval')")?.execute([id])?;
    changed_or_missing(conn, changed, id)
}

/// What a task that still works used so far (its run was stopped with the daemon; how it ends is
/// written at the next start). `false`: it does not work, and nothing changed.
pub fn set_task_usage(conn: &Connection, id: &str, usage: &Value) -> Result<bool, DbError> {
    let changed = conn
        .prepare_cached("UPDATE tasks SET usage_json = ?2 WHERE id = ?1 AND state IN ('running', 'waiting_approval')")?
        .execute(params![id, to_json(usage)?])?;
    changed_or_missing(conn, changed, id)
}

/// A task whose run stopped short with its agent's conversation whole (out of turns, the daemon
/// stopped under it) goes back in the queue to go on by itself: `queued`, `reason` on it, one more
/// in `auto_continued`, what it used so far kept. Only while it still works (`running`,
/// `waiting_approval`): one that ended meanwhile stays ended. `false`: nothing changed.
pub fn continue_task_later(conn: &Connection, id: &str, reason: EndReason, usage: Option<&Value>) -> Result<bool, DbError> {
    let usage = usage.map(to_json).transpose()?;
    let changed = conn
        .prepare_cached(
            "UPDATE tasks SET state = 'queued', end_reason = ?2, auto_continued = auto_continued + 1, usage_json = COALESCE(?3, usage_json)
             WHERE id = ?1 AND state IN ('running', 'waiting_approval')",
        )?
        .execute(params![id, reason.as_str(), usage])?;
    changed_or_missing(conn, changed, id)
}

/// Remember the agent's session (for resuming).
pub fn set_task_session(conn: &Connection, id: &str, session_id: &str) -> Result<(), DbError> {
    let changed = conn.prepare_cached("UPDATE tasks SET session_id = ?2 WHERE id = ?1")?.execute(params![id, session_id])?;
    found(changed, id)
}

/// The states of a task that has not ended: it waits, works, or goes on by itself after a limit.
pub const OPEN_STATES: [TaskState; 4] = [TaskState::Queued, TaskState::Running, TaskState::WaitingApproval, TaskState::Limited];

/// Record how the task ended and set `finished_at`, only while it has not ended
/// ([`OPEN_STATES`]): how a task ended is written once, so one that was cancelled is not done
/// afterwards. `false`: it had ended already, and nothing changed.
pub fn finish_task(conn: &Connection, id: &str, outcome: &TaskOutcome) -> Result<bool, DbError> {
    finish_task_from(conn, id, &OPEN_STATES, outcome)
}

/// [`finish_task`] of a task that is in one of the states `from` (a crew's finished plan that is
/// cancelled with its message: `done`). `false`: it was in another state, and nothing changed.
/// Its `end_reason` is the state's own ([`EndReason::of_state`]: `error`, `cancelled`, `limit`,
/// none for `done`).
pub fn finish_task_from(conn: &Connection, id: &str, from: &[TaskState], outcome: &TaskOutcome) -> Result<bool, DbError> {
    finish_task_as(conn, id, from, outcome, EndReason::of_state(outcome.state))
}

/// [`finish_task_from`] with the reason said (`out_of_turns`, `interrupted`, `timed_out`: a
/// failure that is more than an error); `None` for a task that is done.
pub fn finish_task_as(conn: &Connection, id: &str, from: &[TaskState], outcome: &TaskOutcome, reason: Option<EndReason>) -> Result<bool, DbError> {
    let usage = outcome.usage.as_ref().map(to_json).transpose()?;
    // The states are the enum's own names: nothing of the caller's goes into the SQL.
    let states = from.iter().map(|s| format!("'{}'", s.as_str())).collect::<Vec<_>>().join(", ");
    let sql = format!(
        "UPDATE tasks SET state = ?2, final_text = ?3, error = ?4, usage_json = ?5, finished_at = ?6, end_reason = ?7 WHERE id = ?1 AND state IN ({states})"
    );
    let changed = conn.prepare_cached(&sql)?.execute(params![
        id,
        outcome.state.as_str(),
        outcome.final_text,
        outcome.error,
        usage,
        now_ms(),
        reason.map(EndReason::as_str)
    ])?;
    changed_or_missing(conn, changed, id)
}

/// Delete the task with its events and approvals (audit records stay); `false` if there was
/// no such task.
pub fn delete_task(conn: &Connection, id: &str) -> Result<bool, DbError> {
    Ok(conn.prepare_cached("DELETE FROM tasks WHERE id = ?1")?.execute([id])? > 0)
}

/// The full ID of the one task whose ID starts with `prefix` (case-insensitive).
pub fn resolve_task_id(conn: &Connection, prefix: &str) -> Result<String, DbError> {
    let prefix = prefix.trim().to_ascii_lowercase();
    if prefix.is_empty() || !prefix.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()) {
        return Err(DbError::InvalidTaskId(prefix));
    }
    // IDs use only [a-z0-9], all below '{', so the range is exactly the IDs with this prefix
    // (and uses the primary key index).
    let mut stmt = conn.prepare_cached("SELECT id FROM tasks WHERE id >= ?1 AND id < ?2 ORDER BY id LIMIT 5")?;
    let matches: Vec<String> = stmt.query_map(params![prefix, format!("{prefix}{{")], |row| row.get(0))?.collect::<Result<_, _>>()?;
    match matches.as_slice() {
        [] => Err(DbError::TaskNotFound(prefix)),
        [id] => Ok(id.clone()),
        _ => Err(DbError::AmbiguousTaskId { prefix, matches }),
    }
}

fn found(changed: usize, id: &str) -> Result<(), DbError> {
    if changed == 0 { Err(DbError::TaskNotFound(id.to_owned())) } else { Ok(()) }
}

/// Whether a guarded change changed the task; no such task is an error.
fn changed_or_missing(conn: &Connection, changed: usize, id: &str) -> Result<bool, DbError> {
    if changed > 0 {
        return Ok(true);
    }
    let exists = conn.prepare_cached("SELECT 1 FROM tasks WHERE id = ?1")?.exists([id])?;
    if exists { Ok(false) } else { Err(DbError::TaskNotFound(id.to_owned())) }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use serde_json::json;

    use super::*;
    use crate::repo::testing::temp_db;

    pub fn agent_task(prompt: &str) -> NewTask {
        NewTask {
            batch_id: Some("b1".into()),
            kind: TaskKind::Agent,
            mode: Some(RunMode::PerApp),
            apps: vec![CraftApp::VectorCraft, CraftApp::PhotoCraft],
            agent: Some(AgentKind::Claude),
            permission: PermissionMode::Dangerous,
            permission_source: Some("global".into()),
            prompt: prompt.into(),
            workdir: Some("/tmp/CraftCrew/tasks/x".into()),
            parent_task_id: None,
        }
    }

    #[test]
    fn ids_are_six_lowercase_alphanumerics() {
        let ids: HashSet<String> = (0..10_000).map(|_| new_task_id()).collect();
        // Random over 36^6: about one repeat in 50 runs of 10 000 is expected (and `insert_task`
        // simply tries another); far more would mean the IDs are not random.
        assert!(ids.len() >= 9_995, "{} unique of 10 000", ids.len());
        for id in &ids {
            assert_eq!(id.len(), ID_LEN, "{id}");
            assert!(id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()), "{id}");
        }
    }

    #[test]
    fn crud() {
        let (_tmp, db) = temp_db();
        db.with(|c| {
            let before = now_ms();
            let task = insert_task(c, &agent_task("Draw a logo"))?;
            assert_eq!(task.id.len(), ID_LEN);
            assert_eq!(task.state, TaskState::Queued);
            assert!(task.created_at >= before);
            assert_eq!((task.started_at, task.finished_at, task.session_id.as_deref()), (None, None, None));
            assert_eq!(task.apps, [CraftApp::VectorCraft, CraftApp::PhotoCraft]);
            assert_eq!(task.permission, PermissionMode::Dangerous);
            assert_eq!(get_task(c, &task.id)?, Some(task.clone()));
            assert_eq!(get_task(c, "nema00")?, None);

            set_task_state(c, &task.id, TaskState::Running)?;
            set_task_session(c, &task.id, "sess-1")?;
            let running = get_task(c, &task.id)?.unwrap();
            assert_eq!(running.state, TaskState::Running);
            assert_eq!(running.session_id.as_deref(), Some("sess-1"));
            let started = running.started_at.unwrap();
            assert!(started >= task.created_at);

            // Waiting and running again keeps the first start.
            set_task_state(c, &task.id, TaskState::WaitingApproval)?;
            set_task_state(c, &task.id, TaskState::Running)?;
            assert_eq!(get_task(c, &task.id)?.unwrap().started_at, Some(started));
            assert_eq!(get_task(c, &task.id)?.unwrap().finished_at, None);

            let outcome = TaskOutcome {
                state: TaskState::Done,
                final_text: Some("Done.".into()),
                error: None,
                usage: Some(json!({"input_tokens": 10, "output_tokens": 20, "turns": 3})),
            };
            finish_task(c, &task.id, &outcome)?;
            let done = get_task(c, &task.id)?.unwrap();
            assert_eq!(done.state, TaskState::Done);
            assert_eq!(done.final_text.as_deref(), Some("Done."));
            assert_eq!(done.usage, outcome.usage);
            assert!(done.finished_at.unwrap() >= started);

            assert!(matches!(set_task_state(c, "nema00", TaskState::Running), Err(DbError::TaskNotFound(_))));
            assert!(matches!(finish_task(c, "nema00", &outcome), Err(DbError::TaskNotFound(_))));

            assert!(delete_task(c, &task.id)?);
            assert!(!delete_task(c, &task.id)?);
            assert_eq!(get_task(c, &task.id)?, None);
            Ok(())
        })
        .unwrap();
    }

    fn state_of(c: &Connection, id: &str) -> TaskState {
        get_task(c, id).unwrap().unwrap().state
    }

    fn ended(state: TaskState) -> TaskOutcome {
        TaskOutcome { state, final_text: None, error: Some(state.as_str().to_owned()), usage: None }
    }

    #[test]
    fn the_scheduler_claims_only_a_task_that_waits() {
        let (_tmp, db) = temp_db();
        db.with(|c| {
            let t = insert_task(c, &agent_task("a"))?;
            assert!(claim_task(c, &t.id)?, "queued → running");
            let started = get_task(c, &t.id)?.unwrap().started_at;
            assert!((state_of(c, &t.id), started.is_some()) == (TaskState::Running, true));
            assert!(!claim_task(c, &t.id)?, "taken already");
            // A limited one goes on, with its first start kept.
            assert!(finish_task(c, &t.id, &ended(TaskState::Limited))?);
            assert!(claim_task(c, &t.id)?);
            assert_eq!(get_task(c, &t.id)?.unwrap().started_at, started);
            // One cancelled while it waited is never started; neither is one that ended otherwise.
            for state in [TaskState::Cancelled, TaskState::Done, TaskState::Failed] {
                let t = insert_task(c, &agent_task("b"))?;
                assert!(finish_task(c, &t.id, &ended(state))?);
                assert!(!claim_task(c, &t.id)?, "{state}");
                assert_eq!(state_of(c, &t.id), state);
            }
            let waiting = insert_task(c, &agent_task("c"))?;
            set_task_state(c, &waiting.id, TaskState::WaitingApproval)?;
            assert!(!claim_task(c, &waiting.id)?);
            assert!(matches!(claim_task(c, "nema00"), Err(DbError::TaskNotFound(_))));
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn how_a_task_ended_is_written_once() {
        let (_tmp, db) = temp_db();
        db.with(|c| {
            // Every state it has not ended in can end…
            for from in OPEN_STATES {
                let t = insert_task(c, &agent_task("a"))?;
                set_task_state(c, &t.id, from)?;
                assert!(finish_task(c, &t.id, &ended(TaskState::Cancelled))?, "{from}");
                assert_eq!(state_of(c, &t.id), TaskState::Cancelled);
            }
            // …and an ended one stays as it ended: a cancelled task is not done afterwards.
            for was in [TaskState::Cancelled, TaskState::Done, TaskState::Failed] {
                let t = insert_task(c, &agent_task("b"))?;
                assert!(finish_task(c, &t.id, &ended(was))?);
                let before = get_task(c, &t.id)?.unwrap();
                let other = if was == TaskState::Done { TaskState::Failed } else { TaskState::Done };
                assert!(!finish_task(c, &t.id, &TaskOutcome { final_text: Some("late".into()), ..ended(other) })?, "{was}");
                assert_eq!(get_task(c, &t.id)?.unwrap(), before);
            }
            // From a named state only: a crew's finished plan is cancelled with its message.
            let plan = insert_task(c, &agent_task("plan"))?;
            assert!(!finish_task_from(c, &plan.id, &[TaskState::Done], &ended(TaskState::Cancelled))?, "it is queued, not done");
            assert_eq!(state_of(c, &plan.id), TaskState::Queued);
            assert!(finish_task(c, &plan.id, &TaskOutcome { final_text: Some("The plan.".into()), ..ended(TaskState::Done) })?);
            assert!(finish_task_from(c, &plan.id, &[TaskState::Done], &ended(TaskState::Cancelled))?);
            assert_eq!(state_of(c, &plan.id), TaskState::Cancelled);
            assert!(matches!(finish_task_from(c, "nema00", &[TaskState::Done], &ended(TaskState::Failed)), Err(DbError::TaskNotFound(_))));
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn a_state_moves_only_from_the_one_named() {
        let (_tmp, db) = temp_db();
        db.with(|c| {
            let t = insert_task(c, &agent_task("a"))?;
            assert!(!move_task_state(c, &t.id, TaskState::Running, TaskState::WaitingApproval)?, "it is queued");
            assert!(claim_task(c, &t.id)?);
            assert!(move_task_state(c, &t.id, TaskState::Running, TaskState::WaitingApproval)?);
            assert!(move_task_state(c, &t.id, TaskState::WaitingApproval, TaskState::Running)?);
            // Cancelled while it waited for an approval: coming back from the approval changes nothing.
            assert!(move_task_state(c, &t.id, TaskState::Running, TaskState::WaitingApproval)?);
            assert!(finish_task(c, &t.id, &ended(TaskState::Cancelled))?);
            assert!(!move_task_state(c, &t.id, TaskState::WaitingApproval, TaskState::Running)?);
            assert_eq!(state_of(c, &t.id), TaskState::Cancelled);
            assert!(matches!(move_task_state(c, "nema00", TaskState::Running, TaskState::Done), Err(DbError::TaskNotFound(_))));
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn only_an_ended_task_goes_back_in_the_queue() {
        let (_tmp, db) = temp_db();
        db.with(|c| {
            for was in [TaskState::Failed, TaskState::Cancelled, TaskState::Limited] {
                let t = insert_task(c, &agent_task("a"))?;
                assert!(finish_task(c, &t.id, &ended(was))?);
                assert!(requeue_task(c, &t.id)?, "{was}");
                let now = get_task(c, &t.id)?.unwrap();
                assert_eq!((now.state, now.finished_at, now.error), (TaskState::Queued, None, None));
                assert!(!requeue_task(c, &t.id)?, "in the queue already");
            }
            // One that works, or is done, is left alone.
            let t = insert_task(c, &agent_task("b"))?;
            assert!(claim_task(c, &t.id)?);
            assert!(!requeue_task(c, &t.id)?);
            assert_eq!(state_of(c, &t.id), TaskState::Running);
            assert!(finish_task(c, &t.id, &ended(TaskState::Done))?);
            assert!(!requeue_task(c, &t.id)?);
            assert_eq!(state_of(c, &t.id), TaskState::Done);
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn a_list_is_one_query_with_its_filters_and_its_limit() {
        // The query itself: every filter is a condition of it and the limit its last argument.
        let filter = TaskFilter {
            state: Some(TaskState::Done),
            app: Some(CraftApp::PhotoCraft),
            batch_prefix: Some("b".into()),
            parent_task_id: Some("p1".into()),
            limit: Some(3),
            ..TaskFilter::default()
        };
        let (sql, args) = list_query(&filter);
        let conditions = sql.split_once(" WHERE ").unwrap().1;
        assert_eq!(
            conditions,
            "1 = 1 AND state = ? AND substr(batch_id, 1, length(?)) = ? AND parent_task_id = ? AND apps_json LIKE ? ORDER BY created_at DESC, rowid DESC LIMIT ?"
        );
        assert_eq!(args.last(), Some(&rusqlite::types::Value::Integer(3)));
        assert_eq!(args.len(), sql.matches('?').count());
        assert_eq!(sql.matches("SELECT").count(), 1);

        // And what it finds: the newest three of an app, though hundreds of other tasks are newer.
        let (_tmp, db) = temp_db();
        db.transaction(|tx| {
            let photo = NewTask { apps: vec![CraftApp::PhotoCraft], batch_id: Some("photo-1".into()), ..agent_task("p") };
            let vector = NewTask { apps: vec![CraftApp::VectorCraft], batch_id: Some("Photo_x".into()), ..agent_task("v") };
            let mut photos = Vec::new();
            for n in 0..5_i64 {
                let t = insert_task(tx, &photo)?;
                tx.execute("UPDATE tasks SET created_at = ?2 WHERE id = ?1", params![t.id, n])?;
                photos.push(t.id);
            }
            for n in 0..300_i64 {
                let t = insert_task(tx, &vector)?;
                tx.execute("UPDATE tasks SET created_at = ?2 WHERE id = ?1", params![t.id, 1000 + n])?;
            }
            let of_app = TaskFilter { app: Some(CraftApp::PhotoCraft), limit: Some(3), ..TaskFilter::default() };
            let found: Vec<String> = list_tasks(tx, &of_app)?.into_iter().map(|t| t.id).collect();
            let newest: Vec<String> = photos.iter().rev().take(3).cloned().collect();
            assert_eq!(found, newest);
            // A batch by how it starts, exactly as typed: `_` and capitals mean themselves.
            let by = |prefix: &str| list_tasks(tx, &TaskFilter { batch_prefix: Some(prefix.into()), ..TaskFilter::default() }).map(|t| t.len());
            assert_eq!((by("photo")?, by("Photo_")?, by("photo_")?, by("%")?, by("photo-1")?, by("photo-12")?), (5, 300, 0, 0, 5, 0));
            assert_eq!(list_tasks(tx, &TaskFilter { limit: Some(100), ..TaskFilter::default() })?.len(), 100);
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn a_task_the_daemon_stopped_under_goes_on_once_and_a_cancel_is_kept() {
        let (_tmp, db) = temp_db();
        db.with(|c| {
            let t = insert_task(c, &agent_task("a"))?;
            assert!(!requeue_interrupted(c, &t.id)?, "it does not work yet");
            assert!(!set_task_usage(c, &t.id, &json!({"turns": 1}))?);
            assert!(!mark_cancelling(c, &t.id)?);
            // Found working: back in the queue, with what it used, once.
            assert!(claim_task(c, &t.id)?);
            let used = json!({"input_tokens": 3, "turns": 2});
            assert!(set_task_usage(c, &t.id, &used)?);
            assert!(requeue_interrupted(c, &t.id)?);
            let now = get_task(c, &t.id)?.unwrap();
            assert_eq!((now.state, now.end_reason, now.usage, now.finished_at), (TaskState::Queued, Some(EndReason::Interrupted), Some(used), None));
            assert!(claim_task(c, &t.id)?);
            assert!(!requeue_interrupted(c, &t.id)?, "the second time it is not sent on");
            assert_eq!(get_task(c, &t.id)?.unwrap().state, TaskState::Running);
            // After the user's own restart it may go on once again.
            assert!(finish_task_as(c, &t.id, &OPEN_STATES, &ended(TaskState::Failed), Some(EndReason::Interrupted))?);
            assert!(requeue_task(c, &t.id)?);
            assert!(claim_task(c, &t.id)?);
            assert!(requeue_interrupted(c, &t.id)?);
            // A cancel that was asked for is on the task while it still works.
            assert!(claim_task(c, &t.id)?);
            assert!(mark_cancelling(c, &t.id)?);
            let now = get_task(c, &t.id)?.unwrap();
            assert_eq!((now.state, now.end_reason), (TaskState::Running, Some(EndReason::Cancelled)));
            assert!(finish_task(c, &t.id, &ended(TaskState::Cancelled))?);
            assert!(!mark_cancelling(c, &t.id)?, "it has ended");
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn why_a_run_ended_and_a_task_that_goes_on_by_itself() {
        let (_tmp, db) = temp_db();
        db.with(|c| {
            // The state's own reason when nobody says more; none for a task that is done.
            for (state, reason) in [
                (TaskState::Failed, Some(EndReason::Error)),
                (TaskState::Cancelled, Some(EndReason::Cancelled)),
                (TaskState::Limited, Some(EndReason::Limit)),
                (TaskState::Done, None),
            ] {
                let t = insert_task(c, &agent_task("a"))?;
                assert_eq!((t.end_reason, t.auto_continued), (None, 0));
                assert!(finish_task(c, &t.id, &ended(state))?);
                assert_eq!(get_task(c, &t.id)?.unwrap().end_reason, reason, "{state}");
            }
            // Out of turns: back in the queue, the reason on it, counted, what it used kept.
            let t = insert_task(c, &agent_task("b"))?;
            assert!(!continue_task_later(c, &t.id, EndReason::OutOfTurns, None)?, "it does not work yet");
            assert!(claim_task(c, &t.id)?);
            let started = get_task(c, &t.id)?.unwrap().started_at;
            let used = json!({"input_tokens": 9, "output_tokens": 1, "turns": 80});
            assert!(continue_task_later(c, &t.id, EndReason::OutOfTurns, Some(&used))?);
            let now = get_task(c, &t.id)?.unwrap();
            assert_eq!((now.state, now.end_reason, now.auto_continued), (TaskState::Queued, Some(EndReason::OutOfTurns), 1));
            assert_eq!(
                (now.usage, now.finished_at, now.started_at),
                (Some(used.clone()), None, started),
                "it has not ended, and started when it first did"
            );
            // It goes on, runs out again, and without new numbers the old ones stay.
            assert!(claim_task(c, &t.id)?);
            assert!(continue_task_later(c, &t.id, EndReason::OutOfTurns, None)?);
            let now = get_task(c, &t.id)?.unwrap();
            assert_eq!((now.auto_continued, now.usage), (2, Some(used)));
            // Then it fails for good, with the reason said; the user's own restart counts anew.
            assert!(claim_task(c, &t.id)?);
            assert!(finish_task_as(c, &t.id, &OPEN_STATES, &ended(TaskState::Failed), Some(EndReason::OutOfTurns))?);
            assert_eq!(get_task(c, &t.id)?.unwrap().end_reason, Some(EndReason::OutOfTurns));
            assert!(!continue_task_later(c, &t.id, EndReason::OutOfTurns, None)?, "it has ended");
            assert!(requeue_task(c, &t.id)?);
            let now = get_task(c, &t.id)?.unwrap();
            assert_eq!((now.state, now.auto_continued, now.end_reason), (TaskState::Queued, 0, None));
            // Done in the end: no reason is left on it.
            assert!(claim_task(c, &t.id)?);
            assert!(finish_task(c, &t.id, &ended(TaskState::Done))?);
            assert_eq!(get_task(c, &t.id)?.unwrap().end_reason, None);
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn material_of_every_task_once() {
        let (_tmp, db) = temp_db();
        db.with(|c| {
            assert_eq!(material_paths(c)?, Vec::<PathBuf>::new());
            let (a, b, _none) = (insert_task(c, &agent_task("a"))?, insert_task(c, &agent_task("b"))?, insert_task(c, &agent_task("c"))?);
            set_task_folders(c, &a.id, &["/shoot".into(), "/logo.svg".into()])?;
            set_task_folders(c, &b.id, &["/shoot".into(), "/music".into()])?;
            let mut all = material_paths(c)?;
            all.sort();
            assert_eq!(all, [PathBuf::from("/logo.svg"), PathBuf::from("/music"), PathBuf::from("/shoot")]);
            Ok::<_, DbError>(())
        })
        .unwrap();
    }

    #[test]
    fn app_command_task_without_agent() {
        let (_tmp, db) = temp_db();
        let new = NewTask {
            batch_id: None,
            kind: TaskKind::AppCommand,
            mode: None,
            apps: vec![CraftApp::LightCraft],
            agent: None,
            permission: PermissionMode::Standard,
            permission_source: None,
            prompt: "engine.execute image.flip".into(),
            workdir: None,
            parent_task_id: None,
        };
        let task = db.with(|c| insert_task(c, &new)).unwrap();
        assert_eq!((task.agent, task.mode, task.workdir), (None, None, None));
        assert_eq!(task.kind, TaskKind::AppCommand);
    }

    #[test]
    fn listing_and_filters() {
        let (_tmp, db) = temp_db();
        db.with(|c| {
            let a = insert_task(c, &agent_task("a"))?;
            let b = insert_task(c, &NewTask { batch_id: Some("b2".into()), ..agent_task("b") })?;
            let child = insert_task(c, &NewTask { kind: TaskKind::RecipeStep, parent_task_id: Some(a.id.clone()), ..agent_task("c") })?;
            set_task_state(c, &b.id, TaskState::Failed)?;

            let all: Vec<String> = list_tasks(c, &TaskFilter::default())?.into_iter().map(|t| t.id).collect();
            assert_eq!(all, [child.id.clone(), b.id.clone(), a.id.clone()], "newest first");
            let failed = list_tasks(c, &TaskFilter { state: Some(TaskState::Failed), ..TaskFilter::default() })?;
            assert_eq!(failed.iter().map(|t| &t.id).collect::<Vec<_>>(), [&b.id]);
            assert_eq!(list_tasks(c, &TaskFilter { batch_id: Some("b1".into()), ..TaskFilter::default() })?.len(), 2);
            let children = list_tasks(c, &TaskFilter { parent_task_id: Some(a.id.clone()), ..TaskFilter::default() })?;
            assert_eq!(children.iter().map(|t| &t.id).collect::<Vec<_>>(), [&child.id]);
            assert_eq!(list_tasks(c, &TaskFilter { limit: Some(1), ..TaskFilter::default() })?.len(), 1);

            // Deleting the parent keeps the child, without a parent.
            delete_task(c, &a.id)?;
            assert_eq!(get_task(c, &child.id)?.unwrap().parent_task_id, None);
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn why_a_message_started_afresh() {
        let (_tmp, db) = temp_db();
        db.with(|c| {
            let t = insert_task(c, &agent_task("fresh"))?;
            assert_eq!(get_task(c, &t.id)?.and_then(|t| t.fresh_reason), None);
            set_task_fresh_reason(c, &t.id, "context")?;
            assert_eq!(get_task(c, &t.id)?.and_then(|t| t.fresh_reason).as_deref(), Some("context"));
            assert!(matches!(set_task_fresh_reason(c, "nope00", "user"), Err(DbError::TaskNotFound(_))));
            // Its part in a crew's message.
            set_task_crew(c, &t.id, "step", "coord1", Some("logo"), None)?;
            let back = get_task(c, &t.id)?.unwrap();
            assert_eq!(
                (back.crew_role.as_deref(), back.batch_id.as_deref(), back.crew_step.as_deref(), back.crew_json),
                (Some("step"), Some("coord1"), Some("logo"), None)
            );
            assert!(matches!(set_task_crew(c, "nope00", "merge", "x", None, None), Err(DbError::TaskNotFound(_))));
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn unknown_kind_is_refused_by_the_schema() {
        let (_tmp, db) = temp_db();
        let r = db.with(|c| {
            Ok(c.execute(
                "INSERT INTO tasks (id, kind, apps_json, permission, prompt, state, created_at) VALUES ('x', 'lunch', '[]', 'read', '', 'queued', 0)",
                [],
            )?)
        });
        assert!(r.is_err());
    }

    #[test]
    fn resolve_by_prefix() {
        let (_tmp, db) = temp_db();
        db.with(|c| {
            for id in ["abc123", "abd456", "zz0000"] {
                insert_task_with_id(c, id, &agent_task(id))?;
            }
            assert_eq!(resolve_task_id(c, "abc")?, "abc123");
            assert_eq!(resolve_task_id(c, "ABD")?, "abd456");
            assert_eq!(resolve_task_id(c, "zz0000")?, "zz0000");
            assert_eq!(resolve_task_id(c, "z")?, "zz0000");

            let e = resolve_task_id(c, "ab").unwrap_err();
            assert!(matches!(&e, DbError::AmbiguousTaskId { matches, .. } if matches == &["abc123", "abd456"]), "{e:?}");
            assert_eq!(e.to_string(), "\"ab\" matches several tasks (abc123, abd456); type more characters");

            assert!(matches!(resolve_task_id(c, "q"), Err(DbError::TaskNotFound(_))));
            assert!(matches!(resolve_task_id(c, "abc1234"), Err(DbError::TaskNotFound(_))));
            assert!(matches!(resolve_task_id(c, ""), Err(DbError::InvalidTaskId(_))));
            assert!(matches!(resolve_task_id(c, "ab%"), Err(DbError::InvalidTaskId(_))));
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn id_collision_picks_another_id() {
        let (_tmp, db) = temp_db();
        db.with(|c| {
            let first = insert_task(c, &agent_task("a"))?;
            assert!(matches!(insert_task_with_id(c, &first.id, &agent_task("b")), Err(DbError::Sqlite(_))));
            // `insert_task` retries on exactly that error.
            assert_ne!(insert_task(c, &agent_task("b"))?.id, first.id);
            Ok(())
        })
        .unwrap();
    }
}

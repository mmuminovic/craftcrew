//! `recipe_runs`, `recipe_steps`: recipe runs and their steps, as the IPC types say them.

use std::collections::BTreeMap;

use orkestar_proto::ipc::{RecipeRunInfo, RecipeRunSummary, RecipeStepInfo};
use orkestar_proto::{PermissionMode, RecipeStepState, TaskState};
use rusqlite::{Connection, OptionalExtension, Row, params};

use super::{json, limit, parse, parse_opt, to_json};
use crate::db::{DbError, now_ms};

/// A run to add; it starts `Queued`, its steps `Pending`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewRun {
    pub name: String,
    pub source: String,
    pub path: Option<String>,
    pub vars: BTreeMap<String, String>,
    pub permission: Option<PermissionMode>,
    /// `(id, kind)` in the order they can run.
    pub steps: Vec<(String, String)>,
}

const RUN_COLUMNS: &str = "id, name, source, path, vars_json, permission, state, created_at, started_at, finished_at, error";
const STEP_COLUMNS: &str = "step_id, kind, state, apps_json, tasks_json, output, files_json, error, started_at, finished_at";

/// A run as stored: its summary, and what it needs to run again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipeRun {
    pub summary: RecipeRunSummary,
    pub source: String,
    pub path: Option<String>,
    pub vars: BTreeMap<String, String>,
}

fn run_row(row: &Row<'_>) -> rusqlite::Result<RecipeRun> {
    Ok(RecipeRun {
        summary: RecipeRunSummary {
            id: row.get("id")?,
            name: row.get("name")?,
            state: parse(row, "state")?,
            permission: parse_opt(row, "permission")?,
            created_at: row.get("created_at")?,
            started_at: row.get("started_at")?,
            finished_at: row.get("finished_at")?,
            error: row.get("error")?,
        },
        source: row.get("source")?,
        path: row.get("path")?,
        vars: json(row, "vars_json")?,
    })
}

fn step_row(row: &Row<'_>) -> rusqlite::Result<RecipeStepInfo> {
    Ok(RecipeStepInfo {
        id: row.get("step_id")?,
        kind: row.get("kind")?,
        state: parse(row, "state")?,
        apps: json(row, "apps_json")?,
        tasks: json(row, "tasks_json")?,
        output: row.get("output")?,
        files: json(row, "files_json")?,
        error: row.get("error")?,
        started_at: row.get("started_at")?,
        finished_at: row.get("finished_at")?,
    })
}

/// Add a run and its steps.
pub fn insert_run(conn: &Connection, run: &NewRun) -> Result<RecipeRun, DbError> {
    let mut id = super::tasks::new_task_id();
    for _ in 0..16 {
        if get_run(conn, &id)?.is_none() {
            break;
        }
        id = super::tasks::new_task_id();
    }
    conn.prepare_cached(
        "INSERT INTO recipe_runs (id, name, source, path, vars_json, permission, state, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
    )?
    .execute(params![
        id,
        run.name,
        run.source,
        run.path,
        to_json(&run.vars)?,
        run.permission.map(PermissionMode::as_str),
        TaskState::Queued.as_str(),
        now_ms()
    ])?;
    for (position, (step, kind)) in run.steps.iter().enumerate() {
        conn.prepare_cached("INSERT INTO recipe_steps (run_id, step_id, position, kind, state) VALUES (?1, ?2, ?3, ?4, ?5)")?.execute(params![
            id,
            step,
            i64::try_from(position).unwrap_or(i64::MAX),
            kind,
            RecipeStepState::Pending.as_str()
        ])?;
    }
    get_run(conn, &id)?.ok_or_else(|| DbError::TaskNotFound(id.clone()))
}

pub fn get_run(conn: &Connection, id: &str) -> Result<Option<RecipeRun>, DbError> {
    Ok(conn.prepare_cached(&format!("SELECT {RUN_COLUMNS} FROM recipe_runs WHERE id = ?1"))?.query_row([id], run_row).optional()?)
}

/// The newest runs first.
pub fn list_runs(conn: &Connection, max: Option<u32>) -> Result<Vec<RecipeRun>, DbError> {
    let mut stmt = conn.prepare_cached(&format!("SELECT {RUN_COLUMNS} FROM recipe_runs ORDER BY created_at DESC, rowid DESC LIMIT ?1"))?;
    Ok(stmt.query_map([limit(max)], run_row)?.collect::<Result<_, _>>()?)
}

/// The runs in `state`.
pub fn runs_in(conn: &Connection, state: TaskState) -> Result<Vec<RecipeRun>, DbError> {
    let mut stmt = conn.prepare_cached(&format!("SELECT {RUN_COLUMNS} FROM recipe_runs WHERE state = ?1 ORDER BY created_at"))?;
    Ok(stmt.query_map([state.as_str()], run_row)?.collect::<Result<_, _>>()?)
}

/// The steps of a run, in their order.
pub fn list_steps(conn: &Connection, run_id: &str) -> Result<Vec<RecipeStepInfo>, DbError> {
    let mut stmt = conn.prepare_cached(&format!("SELECT {STEP_COLUMNS} FROM recipe_steps WHERE run_id = ?1 ORDER BY position"))?;
    Ok(stmt.query_map([run_id], step_row)?.collect::<Result<_, _>>()?)
}

/// A run with its steps.
pub fn run_info(conn: &Connection, id: &str) -> Result<Option<RecipeRunInfo>, DbError> {
    let Some(run) = get_run(conn, id)? else { return Ok(None) };
    let steps = list_steps(conn, id)?;
    Ok(Some(RecipeRunInfo { summary: run.summary, path: run.path, vars: run.vars, steps, warnings: Vec::new(), plan: Vec::new() }))
}

/// A run's state: starting sets `started_at` (once), an end `finished_at`; `error` replaces the
/// last one.
pub fn set_run_state(conn: &Connection, id: &str, state: TaskState, error: Option<&str>) -> Result<(), DbError> {
    let now = now_ms();
    let ended = state.is_terminal().then_some(now);
    conn.prepare_cached(
        "UPDATE recipe_runs SET state = ?2, error = ?3,
             started_at = CASE WHEN ?2 IN ('running', 'waiting_approval') THEN COALESCE(started_at, ?4) ELSE started_at END,
             finished_at = ?5
         WHERE id = ?1",
    )?
    .execute(params![id, state.as_str(), error, now, ended])?;
    Ok(())
}

/// Write a step as it is now.
pub fn put_step(conn: &Connection, run_id: &str, step: &RecipeStepInfo) -> Result<(), DbError> {
    conn.prepare_cached(
        "UPDATE recipe_steps SET state = ?3, apps_json = ?4, tasks_json = ?5, output = ?6, files_json = ?7, error = ?8,
             started_at = ?9, finished_at = ?10
         WHERE run_id = ?1 AND step_id = ?2",
    )?
    .execute(params![
        run_id,
        step.id,
        step.state.as_str(),
        to_json(&step.apps)?,
        to_json(&step.tasks)?,
        step.output,
        to_json(&step.files)?,
        step.error,
        step.started_at,
        step.finished_at
    ])?;
    Ok(())
}

/// Only a step's state (the run loop, while the step's thread writes its tasks).
pub fn set_step_state(conn: &Connection, run_id: &str, step_id: &str, state: RecipeStepState) -> Result<(), DbError> {
    conn.prepare_cached("UPDATE recipe_steps SET state = ?3 WHERE run_id = ?1 AND step_id = ?2")?.execute(params![
        run_id,
        step_id,
        state.as_str()
    ])?;
    Ok(())
}

/// One more task of a step, as soon as it exists.
pub fn add_step_task(conn: &Connection, run_id: &str, step_id: &str, task_id: &str) -> Result<(), DbError> {
    let tasks: Option<String> = conn
        .prepare_cached("SELECT tasks_json FROM recipe_steps WHERE run_id = ?1 AND step_id = ?2")?
        .query_row(params![run_id, step_id], |r| r.get(0))
        .optional()?;
    let mut list: Vec<String> = tasks.map(|t| serde_json::from_str(&t)).transpose()?.unwrap_or_default();
    list.push(task_id.to_owned());
    conn.prepare_cached("UPDATE recipe_steps SET tasks_json = ?3 WHERE run_id = ?1 AND step_id = ?2")?.execute(params![
        run_id,
        step_id,
        to_json(&list)?
    ])?;
    Ok(())
}

/// Before `recipes.resume`: every step that did not end `Done` goes back to `Pending`, without
/// its tasks, output and error; the done ones keep theirs (later steps read them).
pub fn reset_unfinished(conn: &Connection, run_id: &str) -> Result<usize, DbError> {
    Ok(conn
        .prepare_cached(
            "UPDATE recipe_steps SET state = 'pending', apps_json = '[]', tasks_json = '[]', output = NULL, files_json = '[]', error = NULL,
             started_at = NULL, finished_at = NULL
         WHERE run_id = ?1 AND state <> 'done'",
        )?
        .execute([run_id])?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo::testing::temp_db;

    #[test]
    fn runs_and_steps() {
        let (_tmp, db) = temp_db();
        db.with(|c| {
            let new = NewRun {
                name: "Dijamant".into(),
                source: "name = \"Dijamant\"".into(),
                path: Some("/r/dijamant.toml".into()),
                vars: [("x".to_owned(), "1".to_owned())].into(),
                permission: Some(PermissionMode::Dangerous),
                steps: vec![("a".into(), "agent".into()), ("b".into(), "app".into())],
            };
            let run = insert_run(c, &new)?;
            let id = run.summary.id.clone();
            assert_eq!(
                (run.summary.state, run.summary.permission, run.vars["x"].as_str()),
                (TaskState::Queued, Some(PermissionMode::Dangerous), "1")
            );
            let mut steps = list_steps(c, &id)?;
            assert_eq!(
                steps.iter().map(|s| (s.id.as_str(), s.state)).collect::<Vec<_>>(),
                [("a", RecipeStepState::Pending), ("b", RecipeStepState::Pending)]
            );
            set_run_state(c, &id, TaskState::Running, None)?;
            let started = get_run(c, &id)?.unwrap().summary.started_at;
            assert!(started.is_some());
            steps[0].state = RecipeStepState::Done;
            steps[0].output = Some("OK".into());
            steps[0].tasks = vec!["t1".into()];
            steps[1].state = RecipeStepState::Failed;
            steps[1].error = Some("ne".into());
            put_step(c, &id, &steps[0])?;
            put_step(c, &id, &steps[1])?;
            add_step_task(c, &id, "a", "t2")?;
            set_step_state(c, &id, "b", RecipeStepState::Failed)?;
            assert_eq!(list_steps(c, &id)?[0].tasks, ["t1", "t2"]);
            set_run_state(c, &id, TaskState::Failed, Some("korak b"))?;
            let info = run_info(c, &id)?.unwrap();
            assert_eq!((info.summary.state, info.summary.error.as_deref(), info.summary.started_at), (TaskState::Failed, Some("korak b"), started));
            assert!(info.summary.finished_at.is_some());
            // Resume: only the unfinished one goes back.
            assert_eq!(reset_unfinished(c, &id)?, 1);
            let steps = list_steps(c, &id)?;
            assert_eq!((steps[0].state, steps[0].output.as_deref(), steps[0].tasks.len()), (RecipeStepState::Done, Some("OK"), 2));
            assert_eq!((steps[1].state, steps[1].error.clone()), (RecipeStepState::Pending, None));
            assert_eq!(list_runs(c, Some(10))?.len(), 1);
            assert_eq!(runs_in(c, TaskState::Failed)?.len(), 1);
            Ok(())
        })
        .unwrap();
    }
}

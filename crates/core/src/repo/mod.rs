//! Typed queries, one module per table. Every function takes a `&Connection`, so it works on
//! its own (`db.with(|c| repo::get_task(c, id))`) and inside a transaction
//! (`db.transaction(|tx| { repo::insert_event(tx, …)?; … })`).

mod approvals;
mod apps;
mod audit;
mod capabilities;
mod events;
mod history;
mod projects;
mod recipes;
mod releases;
mod reviews;
mod sessions;
mod started_apps;
mod tasks;
mod updates;

pub use approvals::{
    Approval, NewApproval, all_approvals, decide_approval, delete_approval, get_approval, insert_approval, list_approvals, pending_approvals,
};
pub use apps::{AppRecord, delete_app, get_app, list_apps, upsert_app};
pub use audit::{AuditEntry, count_message_audit, insert_audit, list_audit, verify_audit};
pub use capabilities::{
    Capabilities, CommandsSource, count_old_capabilities, delete_capabilities, delete_old_capabilities, get_capabilities, list_capabilities,
    list_summaries, put_capabilities, put_summary, put_tools,
};
pub use events::{Event, count_events, count_old_events, delete_events, delete_old_events, insert_event, list_events};
pub use history::{MAX_PAGE, TaskQuery, search_tasks, task_stats};
pub use projects::{
    PhaseRow, Project, get_project, insert_project, latest_project, list_phases, phase_of_task, project_of_plan_task, set_phases, update_phase,
    update_project,
};
pub use recipes::{
    NewRun, RecipeRun, add_step_task, get_run, insert_run, list_runs, list_steps, put_step, reset_unfinished, run_info, runs_in, set_run_state,
    set_step_state,
};
pub use releases::{ReleaseCheck, get_release_check, put_release, put_release_error};
pub use reviews::{delete_review, list_reviews, put_review};
pub use sessions::{
    Session, delete_session, get_session, insert_session, list_sessions, rename_session, session_tasks, set_session_mode, set_session_narrator,
    set_session_settings, set_session_skills, set_task_crew_session, touch_session,
};
pub use started_apps::{StartedApp, delete_started_app, list_started_apps, put_started_app};
/// The columns of `tasks` a [`Task`] is read from.
pub use tasks::COLUMNS as TASK_COLUMNS;
pub use tasks::{
    ID_LEN, NewTask, OPEN_STATES, Task, TaskFilter, TaskOutcome, claim_task, continue_task_later, count_old_app_commands, delete_old_app_commands,
    delete_task, finish_task, finish_task_as, finish_task_from, get_task, insert_task, list_tasks, mark_cancelling, mark_kept_tasks, material_paths,
    move_task_state, requeue_interrupted, requeue_task, resolve_task_id, set_task_crew, set_task_folders, set_task_fresh_reason, set_task_headless,
    set_task_lane, set_task_options, set_task_phase, set_task_session, set_task_state, set_task_template, set_task_usage, tasks_in_use,
};
pub use updates::{NewUpdate, UpdateRecord, get_update, insert_update, list_updates, set_update_result};

use std::path::PathBuf;
use std::str::FromStr;

use rusqlite::Row;
use rusqlite::types::Type;
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::db::DbError;

/// `LIMIT` for an optional limit (`-1` is "no limit" in SQLite).
fn limit(limit: Option<u32>) -> i64 {
    limit.map_or(-1, i64::from)
}

fn to_json<T: Serialize + ?Sized>(value: &T) -> Result<String, DbError> {
    Ok(serde_json::to_string(value)?)
}

fn conversion_error(row: &Row<'_>, column: &str, ty: Type, e: impl std::error::Error + Send + Sync + 'static) -> rusqlite::Error {
    let index = row.as_ref().column_index(column).unwrap_or_default();
    rusqlite::Error::FromSqlConversionFailure(index, ty, Box::new(e))
}

/// A text column holding a name from craftcrew-proto (`vectorcraft`, `waiting_approval`, …).
fn parse<T>(row: &Row<'_>, column: &str) -> rusqlite::Result<T>
where
    T: FromStr,
    T::Err: std::error::Error + Send + Sync + 'static,
{
    let text: String = row.get(column)?;
    text.parse().map_err(|e| conversion_error(row, column, Type::Text, e))
}

fn parse_opt<T>(row: &Row<'_>, column: &str) -> rusqlite::Result<Option<T>>
where
    T: FromStr,
    T::Err: std::error::Error + Send + Sync + 'static,
{
    let text: Option<String> = row.get(column)?;
    text.map(|t| t.parse().map_err(|e| conversion_error(row, column, Type::Text, e))).transpose()
}

fn json<T: DeserializeOwned>(row: &Row<'_>, column: &str) -> rusqlite::Result<T> {
    let text: String = row.get(column)?;
    serde_json::from_str(&text).map_err(|e| conversion_error(row, column, Type::Text, e))
}

fn json_opt<T: DeserializeOwned>(row: &Row<'_>, column: &str) -> rusqlite::Result<Option<T>> {
    let text: Option<String> = row.get(column)?;
    text.map(|t| serde_json::from_str(&t).map_err(|e| conversion_error(row, column, Type::Text, e))).transpose()
}

fn path_opt(row: &Row<'_>, column: &str) -> rusqlite::Result<Option<PathBuf>> {
    Ok(row.get::<_, Option<String>>(column)?.map(PathBuf::from))
}

#[cfg(test)]
pub(crate) mod testing {
    use craftcrew_proto::{AgentKind, CraftApp, PermissionMode, RunMode, TaskKind};
    use rusqlite::Connection;

    use super::{NewTask, insert_task};
    use crate::db::{Db, DbError};

    pub fn temp_db() -> (tempfile::TempDir, Db) {
        let tmp = tempfile::tempdir().unwrap();
        let db = Db::open(tmp.path().join("craftcrew.db")).unwrap();
        (tmp, db)
    }

    /// Add a plain agent task; returns its ID.
    pub fn task(conn: &Connection) -> Result<String, DbError> {
        let new = NewTask {
            batch_id: None,
            kind: TaskKind::Agent,
            mode: Some(RunMode::Single),
            apps: vec![CraftApp::VectorCraft],
            agent: Some(AgentKind::Codex),
            permission: PermissionMode::Standard,
            permission_source: None,
            prompt: "test".into(),
            workdir: None,
            parent_task_id: None,
        };
        Ok(insert_task(conn, &new)?.id)
    }
}

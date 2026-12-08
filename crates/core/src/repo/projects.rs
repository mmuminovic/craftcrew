//! `projects` and `phases` (migration 17): a session's work in phases. A project holds the plan
//! of a big request and where it is; each of its phases is a row, run as a message of the session
//! (`task_id`: its latest run) and decided by the user.

use craftcrew_proto::{PhaseState, ProjectState};
use rusqlite::{Connection, OptionalExtension, Row, params};

use super::parse;
use super::tasks::new_task_id;
use crate::db::{DbError, now_ms};

/// Tries before giving up on finding an unused ID.
const ID_ATTEMPTS: usize = 16;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    pub id: String,
    pub session_id: String,
    /// The task of the plan's latest version (or its retry, or the answer to its questions).
    pub task_id: Option<String>,
    pub state: ProjectState,
    pub auto_accept: bool,
    pub auto_next: bool,
    /// The plan, once valid (`craftcrew_proto::phases::Plan` as JSON).
    pub plan_json: Option<String>,
    /// 1, then one more for every Improve of the plan.
    pub plan_version: u32,
    /// The current version's answers that were not a valid plan.
    pub plan_tries: u32,
    /// What the phases need of the message (JSON; `craftcrew_daemon::phases`).
    pub brief_json: Option<String>,
    /// Why it failed.
    pub error: Option<String>,
    /// Why an automatic run stopped and waits for the user (migration 18).
    pub stopped_reason: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhaseRow {
    pub project_id: String,
    /// Its number in the plan, from 1.
    pub n: u32,
    pub phase_id: String,
    pub state: PhaseState,
    /// How many times it ran (0: not yet).
    pub iteration: u32,
    /// The task of its latest run.
    pub task_id: Option<String>,
    /// That run's report (`craftcrew_proto::phases::PhaseReport` as JSON).
    pub report_json: Option<String>,
    /// Approved: path → SHA-256 of its files (JSON).
    pub locked_json: Option<String>,
    /// Approved by Auto-accept, not yet looked at by the user (migration 18).
    pub auto_approved: bool,
    pub updated_at: i64,
}

fn project_row(row: &Row<'_>) -> rusqlite::Result<Project> {
    Ok(Project {
        id: row.get("id")?,
        session_id: row.get("session_id")?,
        task_id: row.get("task_id")?,
        state: parse(row, "state")?,
        auto_accept: row.get::<_, i64>("auto_accept")? != 0,
        auto_next: row.get::<_, i64>("auto_next")? != 0,
        plan_json: row.get("plan_json")?,
        plan_version: row.get("plan_version")?,
        plan_tries: row.get("plan_tries")?,
        brief_json: row.get("brief_json")?,
        error: row.get("error")?,
        stopped_reason: row.get("stopped_reason")?,
        created_at: row.get("created_at")?,
        updated_at: row.get("updated_at")?,
    })
}

fn phase_row(row: &Row<'_>) -> rusqlite::Result<PhaseRow> {
    Ok(PhaseRow {
        project_id: row.get("project_id")?,
        n: row.get("n")?,
        phase_id: row.get("phase_id")?,
        state: parse(row, "state")?,
        iteration: row.get("iteration")?,
        task_id: row.get("task_id")?,
        report_json: row.get("report_json")?,
        locked_json: row.get("locked_json")?,
        auto_approved: row.get::<_, i64>("auto_approved")? != 0,
        updated_at: row.get("updated_at")?,
    })
}

/// A new project of session `session_id`, planning.
pub fn insert_project(conn: &Connection, session_id: &str, auto_accept: bool, auto_next: bool, brief_json: &str) -> Result<Project, DbError> {
    for _ in 0..ID_ATTEMPTS {
        let id = new_task_id();
        let inserted = conn
            .prepare_cached(
                "INSERT INTO projects (id, session_id, state, auto_accept, auto_next, brief_json, created_at, updated_at) \
                 VALUES (?1, ?2, 'planning', ?3, ?4, ?5, ?6, ?6)",
            )?
            .execute(params![id, session_id, i64::from(auto_accept), i64::from(auto_next), brief_json, now_ms()]);
        match inserted {
            Err(e) if e.sqlite_error().is_some_and(|e| e.extended_code == rusqlite::ffi::SQLITE_CONSTRAINT_PRIMARYKEY) => {}
            Err(e) => return Err(e.into()),
            Ok(_) => return get_project(conn, &id)?.ok_or(DbError::ProjectNotFound(id)),
        }
    }
    Err(DbError::NoFreeTaskId)
}

pub fn get_project(conn: &Connection, id: &str) -> Result<Option<Project>, DbError> {
    Ok(conn.prepare_cached("SELECT * FROM projects WHERE id = ?1")?.query_row([id], project_row).optional()?)
}

/// The session's newest project.
pub fn latest_project(conn: &Connection, session_id: &str) -> Result<Option<Project>, DbError> {
    Ok(conn
        .prepare_cached("SELECT * FROM projects WHERE session_id = ?1 ORDER BY created_at DESC, rowid DESC LIMIT 1")?
        .query_row([session_id], project_row)
        .optional()?)
}

/// The project whose plan `task_id` is (its latest version's task).
pub fn project_of_plan_task(conn: &Connection, task_id: &str) -> Result<Option<Project>, DbError> {
    Ok(conn.prepare_cached("SELECT * FROM projects WHERE task_id = ?1")?.query_row([task_id], project_row).optional()?)
}

/// Store the changeable fields of `p` (`updated_at` is now). Its brief is one of them: what the
/// user answers the planner, and attaches then, is the phases' request and material too.
pub fn update_project(conn: &Connection, p: &Project) -> Result<(), DbError> {
    let changed = conn
        .prepare_cached(
            "UPDATE projects SET task_id = ?2, state = ?3, auto_accept = ?4, auto_next = ?5, plan_json = ?6, plan_version = ?7, \
             plan_tries = ?8, error = ?9, stopped_reason = ?11, brief_json = ?12, updated_at = ?10 WHERE id = ?1",
        )?
        .execute(params![
            p.id,
            p.task_id,
            p.state.as_str(),
            i64::from(p.auto_accept),
            i64::from(p.auto_next),
            p.plan_json,
            p.plan_version,
            p.plan_tries,
            p.error,
            now_ms(),
            p.stopped_reason,
            p.brief_json
        ])?;
    if changed == 0 { Err(DbError::ProjectNotFound(p.id.clone())) } else { Ok(()) }
}

/// The phases of a project are `ids`, in order, all pending (those it had before go).
pub fn set_phases(conn: &Connection, project_id: &str, ids: &[String]) -> Result<(), DbError> {
    conn.prepare_cached("DELETE FROM phases WHERE project_id = ?1")?.execute([project_id])?;
    let now = now_ms();
    for (i, id) in ids.iter().enumerate() {
        let n = u32::try_from(i + 1).unwrap_or(u32::MAX);
        conn.prepare_cached("INSERT INTO phases (project_id, n, phase_id, state, updated_at) VALUES (?1, ?2, ?3, 'pending', ?4)")?
            .execute(params![project_id, n, id, now])?;
    }
    Ok(())
}

/// The phases of a project, in the plan's order.
pub fn list_phases(conn: &Connection, project_id: &str) -> Result<Vec<PhaseRow>, DbError> {
    let mut stmt = conn.prepare_cached("SELECT * FROM phases WHERE project_id = ?1 ORDER BY n")?;
    Ok(stmt.query_map([project_id], phase_row)?.collect::<Result<_, _>>()?)
}

/// The phase whose latest run is `task_id`.
pub fn phase_of_task(conn: &Connection, task_id: &str) -> Result<Option<PhaseRow>, DbError> {
    Ok(conn.prepare_cached("SELECT * FROM phases WHERE task_id = ?1")?.query_row([task_id], phase_row).optional()?)
}

/// Store the changeable fields of `p` (`updated_at` is now).
pub fn update_phase(conn: &Connection, p: &PhaseRow) -> Result<(), DbError> {
    let changed = conn
        .prepare_cached(
            "UPDATE phases SET state = ?3, iteration = ?4, task_id = ?5, report_json = ?6, locked_json = ?7, updated_at = ?8, \
             auto_approved = ?9 WHERE project_id = ?1 AND n = ?2",
        )?
        .execute(params![
            p.project_id,
            p.n,
            p.state.as_str(),
            p.iteration,
            p.task_id,
            p.report_json,
            p.locked_json,
            now_ms(),
            i64::from(p.auto_approved)
        ])?;
    if changed == 0 { Err(DbError::ProjectNotFound(p.project_id.clone())) } else { Ok(()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo::insert_session;
    use crate::repo::testing::temp_db;

    #[test]
    fn a_project_and_its_phases() {
        let (_tmp, db) = temp_db();
        db.with(|c| {
            let s = insert_session(c, "Promo", std::path::Path::new("/w/sessions"))?;
            assert_eq!(latest_project(c, &s.id)?, None);
            let mut p = insert_project(c, &s.id, false, true, "{}")?;
            assert_eq!((p.state, p.auto_accept, p.auto_next, p.plan_version, p.plan_tries), (ProjectState::Planning, false, true, 1, 0));
            assert_eq!(latest_project(c, &s.id)?.map(|x| x.id), Some(p.id.clone()));
            p.task_id = Some("plan1".into());
            p.state = ProjectState::PlanReview;
            p.plan_json = Some("{\"phases\": []}".into());
            update_project(c, &p)?;
            assert_eq!(project_of_plan_task(c, "plan1")?.map(|x| x.state), Some(ProjectState::PlanReview));
            assert_eq!(project_of_plan_task(c, "nope")?, None);

            set_phases(c, &p.id, &["brief".into(), "voice".into()])?;
            let phases = list_phases(c, &p.id)?;
            assert_eq!(
                phases.iter().map(|x| (x.n, x.phase_id.as_str(), x.state)).collect::<Vec<_>>(),
                [(1, "brief", PhaseState::Pending), (2, "voice", PhaseState::Pending)]
            );
            let mut first = phases.first().cloned().unwrap();
            first.state = PhaseState::Review;
            first.iteration = 1;
            first.task_id = Some("t1".into());
            first.report_json = Some("{}".into());
            first.auto_approved = true;
            update_phase(c, &first)?;
            assert!(list_phases(c, &p.id)?.first().is_some_and(|x| x.auto_approved));
            p.stopped_reason = Some("phase 1 failed".into());
            update_project(c, &p)?;
            assert_eq!(get_project(c, &p.id)?.and_then(|x| x.stopped_reason).as_deref(), Some("phase 1 failed"));
            // The brief changes when the user answers the planner; everything else stays.
            p.brief_json = Some("{\"request\": \"A poster\\n\\nThe user then said: Bold\"}".into());
            update_project(c, &p)?;
            let read = get_project(c, &p.id)?.unwrap();
            assert_eq!(read.brief_json, p.brief_json);
            assert_eq!(
                (read.state, read.task_id.as_deref(), read.plan_json.as_deref()),
                (ProjectState::PlanReview, Some("plan1"), Some("{\"phases\": []}"))
            );
            assert_eq!(phase_of_task(c, "t1")?.map(|x| (x.n, x.state, x.iteration)), Some((1, PhaseState::Review, 1)));
            // A new plan replaces the phases.
            set_phases(c, &p.id, &["only".into()])?;
            assert_eq!(list_phases(c, &p.id)?.len(), 1);
            assert!(matches!(update_project(c, &Project { id: "nope".into(), ..p.clone() }), Err(DbError::ProjectNotFound(_))));
            Ok(())
        })
        .unwrap();
    }
}

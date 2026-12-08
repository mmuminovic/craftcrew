//! `approvals`: risky actions waiting for (or given) the user's decision.

use craftcrew_proto::subject::Subject;
use craftcrew_proto::{ApprovalDecision, CraftApp};
use rusqlite::{Connection, OptionalExtension, Row, params};
use serde_json::Value;

use super::{json, parse_opt, to_json};
use crate::db::{DbError, now_ms};

/// A risky action to ask about.
#[derive(Debug, Clone, PartialEq)]
pub struct NewApproval {
    pub task_id: String,
    /// The app, or the hub tool that works without one.
    pub subject: Subject,
    /// The command or tool, e.g. `app.quit`; for a hub tool what it would do (`cut.overwrite`).
    pub action: String,
    pub params: Value,
    /// Why it is risky, shown to the user.
    pub reason: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Approval {
    /// The number the user types (`craftcrew approve <id>`).
    pub id: i64,
    pub task_id: String,
    pub subject: Subject,
    pub action: String,
    pub params: Value,
    pub reason: Option<String>,
    /// `None` while waiting.
    pub decision: Option<ApprovalDecision>,
    pub created_at: i64,
    pub decided_at: Option<i64>,
}

const COLUMNS: &str = "id, task_id, app, tool, action, params_json, reason, decision, created_at, decided_at";

/// The row's subject: its app (every row from before the tool subject has one), else its tool.
fn subject(row: &Row<'_>) -> rusqlite::Result<Subject> {
    if let Some(app) = parse_opt::<CraftApp>(row, "app")? {
        return Ok(Subject::App(app));
    }
    let tool: Option<String> = row.get("tool")?;
    tool.map(Subject::Tool).ok_or_else(|| rusqlite::Error::InvalidColumnType(0, "app or tool".into(), rusqlite::types::Type::Null))
}

fn from_row(row: &Row<'_>) -> rusqlite::Result<Approval> {
    Ok(Approval {
        id: row.get("id")?,
        task_id: row.get("task_id")?,
        subject: subject(row)?,
        action: row.get("action")?,
        params: json(row, "params_json")?,
        reason: row.get("reason")?,
        decision: parse_opt(row, "decision")?,
        created_at: row.get("created_at")?,
        decided_at: row.get("decided_at")?,
    })
}

pub fn insert_approval(conn: &Connection, new: &NewApproval) -> Result<Approval, DbError> {
    conn.prepare_cached("INSERT INTO approvals (task_id, app, tool, action, params_json, reason, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)")?
        .execute(params![
        new.task_id,
        new.subject.app().map(CraftApp::as_str),
        new.subject.tool_name(),
        new.action,
        to_json(&new.params)?,
        new.reason,
        now_ms()
    ])?;
    let id = conn.last_insert_rowid();
    get_approval(conn, id)?.ok_or(DbError::Sqlite(rusqlite::Error::QueryReturnedNoRows))
}

pub fn get_approval(conn: &Connection, id: i64) -> Result<Option<Approval>, DbError> {
    Ok(conn.prepare_cached(&format!("SELECT {COLUMNS} FROM approvals WHERE id = ?1"))?.query_row([id], from_row).optional()?)
}

/// Approvals still waiting for a decision, oldest first.
pub fn pending_approvals(conn: &Connection) -> Result<Vec<Approval>, DbError> {
    let mut stmt = conn.prepare_cached(&format!("SELECT {COLUMNS} FROM approvals WHERE decision IS NULL ORDER BY id"))?;
    Ok(stmt.query_map([], from_row)?.collect::<Result<_, _>>()?)
}

/// Every approval of the task, oldest first.
pub fn list_approvals(conn: &Connection, task_id: &str) -> Result<Vec<Approval>, DbError> {
    let mut stmt = conn.prepare_cached(&format!("SELECT {COLUMNS} FROM approvals WHERE task_id = ?1 ORDER BY id"))?;
    Ok(stmt.query_map([task_id], from_row)?.collect::<Result<_, _>>()?)
}

/// Every approval of every task, oldest first: one query, however many tasks there are.
pub fn all_approvals(conn: &Connection) -> Result<Vec<Approval>, DbError> {
    let columns: Vec<String> = COLUMNS.split(", ").map(|c| format!("a.{c} AS {c}", c = c.trim())).collect();
    let mut stmt = conn.prepare_cached(&format!("SELECT {} FROM approvals a JOIN tasks t ON t.id = a.task_id ORDER BY a.id", columns.join(", ")))?;
    Ok(stmt.query_map([], from_row)?.collect::<Result<_, _>>()?)
}

/// Record the decision. Only the first one counts: `false` if the approval was already decided
/// (or does not exist).
pub fn decide_approval(conn: &Connection, id: i64, decision: ApprovalDecision) -> Result<bool, DbError> {
    let changed = conn.prepare_cached("UPDATE approvals SET decision = ?2, decided_at = ?3 WHERE id = ?1 AND decision IS NULL")?.execute(params![
        id,
        decision.as_str(),
        now_ms()
    ])?;
    Ok(changed > 0)
}

pub fn delete_approval(conn: &Connection, id: i64) -> Result<bool, DbError> {
    Ok(conn.prepare_cached("DELETE FROM approvals WHERE id = ?1")?.execute([id])? > 0)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::repo::delete_task;
    use crate::repo::testing::{task, temp_db};

    fn quit_again(task: &str) -> NewApproval {
        NewApproval { task_id: task.to_owned(), subject: CraftApp::PhotoCraft.into(), action: "app.quit".into(), params: json!({}), reason: None }
    }

    #[test]
    fn crud() {
        let (_tmp, db) = temp_db();
        db.with(|c| {
            let t = task(c)?;
            let quit = NewApproval {
                task_id: t.clone(),
                subject: CraftApp::PhotoCraft.into(),
                action: "app.quit".into(),
                params: json!({}),
                reason: Some("quitting the app".into()),
            };
            let a = insert_approval(c, &quit)?;
            assert_eq!((a.decision, a.decided_at), (None, None));
            assert_eq!((a.subject.app(), a.action.as_str(), a.reason.as_deref()), (Some(CraftApp::PhotoCraft), "app.quit", Some("quitting the app")));
            // A hub tool that works without an app.
            let cut = NewApproval { subject: Subject::tool("media_run"), action: "cut.overwrite".into(), ..quit.clone() };
            let m = insert_approval(c, &cut)?;
            assert_eq!((m.subject.clone(), m.subject.app()), (Subject::tool("media_run"), None));
            assert!(delete_approval(c, m.id)?);
            let b = insert_approval(c, &NewApproval { action: "file.close".into(), params: json!({"save": false}), reason: None, ..quit })?;
            assert_eq!(get_approval(c, a.id)?, Some(a.clone()));
            assert_eq!(pending_approvals(c)?.iter().map(|x| x.id).collect::<Vec<_>>(), [a.id, b.id]);

            assert!(decide_approval(c, a.id, ApprovalDecision::Denied)?);
            assert!(!decide_approval(c, a.id, ApprovalDecision::Approved)?, "the first decision stands");
            let decided = get_approval(c, a.id)?.unwrap();
            assert_eq!(decided.decision, Some(ApprovalDecision::Denied));
            assert!(decided.decided_at.unwrap() >= decided.created_at);
            assert_eq!(pending_approvals(c)?.iter().map(|x| x.id).collect::<Vec<_>>(), [b.id]);
            assert_eq!(list_approvals(c, &t)?.len(), 2);
            assert!(!decide_approval(c, 999, ApprovalDecision::Always)?);
            // Every task's approvals at once, oldest first, as each task's own list has them.
            let other = task(c)?;
            let third = insert_approval(c, &NewApproval { task_id: other.clone(), action: "file.export".into(), ..quit_again(&t) })?;
            let all = all_approvals(c)?;
            assert_eq!(all.iter().map(|x| x.id).collect::<Vec<_>>(), [a.id, b.id, third.id]);
            assert_eq!(all, [list_approvals(c, &t)?, list_approvals(c, &other)?].concat());
            assert!(delete_approval(c, third.id)?);

            assert!(delete_approval(c, b.id)?);
            assert!(!delete_approval(c, b.id)?);
            delete_task(c, &t)?;
            assert_eq!(get_approval(c, a.id)?, None, "approvals go with their task");
            Ok(())
        })
        .unwrap();
    }
}

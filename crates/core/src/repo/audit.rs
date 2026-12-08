//! `audit`: append-only record of what matters (dangerous runs, installs, approvals). The
//! schema refuses updates and deletes.

use rusqlite::{Connection, Row, params};
use serde::Serialize;
use serde_json::Value;

use super::{json, limit, to_json};
use crate::db::{DbError, now_ms};

#[derive(Debug, Clone, PartialEq)]
pub struct AuditEntry {
    pub id: i64,
    pub ts: i64,
    /// What happened: `dangerous_run`, `install`, `update`, `rollback`, `approval`, …
    pub action: String,
    /// Kept even after the task is deleted.
    pub task_id: Option<String>,
    pub details: Value,
}

fn from_row(row: &Row<'_>) -> rusqlite::Result<AuditEntry> {
    Ok(AuditEntry {
        id: row.get("id")?,
        ts: row.get("ts")?,
        action: row.get("action")?,
        task_id: row.get("task_id")?,
        details: json(row, "details_json")?,
    })
}

/// How many records of `action` the task `task_id` and the tasks of its message (those that share
/// `batch_id`: a crew's steps, a run's lanes) have.
pub fn count_message_audit(conn: &Connection, action: &str, task_id: &str, batch_id: Option<&str>) -> Result<u32, DbError> {
    let n: i64 = conn
        .prepare_cached(
            "SELECT COUNT(*) FROM audit WHERE action = ?1 AND task_id IN \
             (SELECT id FROM tasks WHERE id = ?2 OR (?3 IS NOT NULL AND (batch_id = ?3 OR id = ?3)))",
        )?
        .query_row(params![action, task_id, batch_id], |row| row.get(0))?;
    Ok(u32::try_from(n).unwrap_or(u32::MAX))
}

/// Append a record; returns its ID.
pub fn insert_audit<T: Serialize + ?Sized>(conn: &Connection, action: &str, task_id: Option<&str>, details: &T) -> Result<i64, DbError> {
    conn.prepare_cached("INSERT INTO audit (ts, action, task_id, details_json) VALUES (?1, ?2, ?3, ?4)")?.execute(params![
        now_ms(),
        action,
        task_id,
        to_json(details)?
    ])?;
    Ok(conn.last_insert_rowid())
}

/// Records, newest first; only `action` ones if given.
pub fn list_audit(conn: &Connection, action: Option<&str>, max: Option<u32>) -> Result<Vec<AuditEntry>, DbError> {
    let mut stmt =
        conn.prepare_cached("SELECT id, ts, action, task_id, details_json FROM audit WHERE ?1 IS NULL OR action = ?1 ORDER BY id DESC LIMIT ?2")?;
    Ok(stmt.query_map(params![action, limit(max)], from_row)?.collect::<Result<_, _>>()?)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::repo::delete_task;
    use crate::repo::testing::{task, temp_db};

    #[test]
    fn append_and_read() {
        let (_tmp, db) = temp_db();
        db.with(|c| {
            let t = task(c)?;
            let run = insert_audit(c, "dangerous_run", Some(&t), &json!({"agent": "codex", "apps": ["vectorcraft"], "source": "global"}))?;
            let install = insert_audit(c, "install", None, &json!({"app": "photocraft", "version": "0.7.0"}))?;

            let all = list_audit(c, None, None)?;
            assert_eq!(all.iter().map(|e| e.id).collect::<Vec<_>>(), [install, run], "newest first");
            assert_eq!(all[1].task_id.as_deref(), Some(t.as_str()));
            assert_eq!(all[1].details["source"], "global");
            assert!(all[1].ts > 0);
            let dangerous = list_audit(c, Some("dangerous_run"), None)?;
            assert_eq!(dangerous.iter().map(|e| e.id).collect::<Vec<_>>(), [run]);
            assert_eq!(list_audit(c, None, Some(1))?.len(), 1);

            // The record outlives its task.
            delete_task(c, &t)?;
            assert_eq!(list_audit(c, Some("dangerous_run"), None)?[0].task_id.as_deref(), Some(t.as_str()));
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn records_cannot_be_changed_or_deleted() {
        let (_tmp, db) = temp_db();
        db.with(|c| {
            let id = insert_audit(c, "update", None, &json!({}))?;
            let e = c.execute("UPDATE audit SET action = 'nista' WHERE id = ?1", [id]).unwrap_err();
            assert!(e.to_string().contains("audit se ne menja"), "{e}");
            let e = c.execute("DELETE FROM audit", []).unwrap_err();
            assert!(e.to_string().contains("audit se ne briše"), "{e}");
            assert_eq!(list_audit(c, None, None)?.len(), 1);
            Ok(())
        })
        .unwrap();
    }
}

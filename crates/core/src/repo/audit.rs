//! `audit`: append-only record of what matters (dangerous runs, installs, approvals, changes of
//! the permission settings). The schema refuses updates and deletes, and each row carries the
//! hash of the row before it, so a change made around the schema shows ([`verify_audit`]).

use craftcrew_proto::audit::{AuditBreak, AuditVerify};
use rusqlite::{Connection, OptionalExtension, Row, params};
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

/// The hash of a row: of the hash before it and its content. Each part goes in with its length,
/// so no two rows read the same.
fn row_hash(prev: &str, ts: i64, action: &str, task_id: Option<&str>, details: &str) -> String {
    use sha2::Digest as _;
    let ts = ts.to_string();
    let mut hasher = sha2::Sha256::new();
    for part in [prev, ts.as_str(), action, task_id.unwrap_or(""), details] {
        hasher.update(format!("{}:", part.len()).as_bytes());
        hasher.update(part.as_bytes());
    }
    // `task_id` empty and absent are told apart.
    hasher.update(if task_id.is_some() { b"1" } else { b"0" });
    hasher.finalize().iter().map(|byte| format!("{byte:02x}")).collect()
}

/// A row as the chain reads it: the stored text of the details, not a value parsed from it.
struct Link {
    id: i64,
    ts: i64,
    action: String,
    task_id: Option<String>,
    details: String,
    prev_hash: Option<String>,
    hash: Option<String>,
}

fn links(conn: &Connection) -> Result<Vec<Link>, DbError> {
    let mut stmt = conn.prepare("SELECT id, ts, action, task_id, details_json, prev_hash, hash FROM audit ORDER BY id")?;
    let rows = stmt.query_map([], |row| {
        Ok(Link {
            id: row.get(0)?,
            ts: row.get(1)?,
            action: row.get(2)?,
            task_id: row.get(3)?,
            details: row.get(4)?,
            prev_hash: row.get(5)?,
            hash: row.get(6)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// What the next row's `prev_hash` is: the newest row's hash. Rows from before the audit was
/// chained have none, so the first row after them is given the hash of all of them, one after
/// the other (read once: from then on the newest row has its own).
fn last_hash(conn: &Connection) -> Result<String, DbError> {
    let newest: Option<Option<String>> =
        conn.prepare_cached("SELECT hash FROM audit ORDER BY id DESC LIMIT 1")?.query_row([], |row| row.get(0)).optional()?;
    match newest {
        None => Ok(String::new()),
        Some(Some(hash)) => Ok(hash),
        Some(None) => Ok(links(conn)?.iter().fold(String::new(), |chain, l| match &l.hash {
            Some(hash) => hash.clone(),
            None => row_hash(&chain, l.ts, &l.action, l.task_id.as_deref(), &l.details),
        })),
    }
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

/// Append a record; returns its ID. The row carries the hash of the row before it and its own,
/// and `audit_head` is moved to it, all in one transaction (the caller's, or one of its own).
pub fn insert_audit<T: Serialize + ?Sized>(conn: &Connection, action: &str, task_id: Option<&str>, details: &T) -> Result<i64, DbError> {
    let details = to_json(details)?;
    // Reading the row before and writing this one must not be parted by another writer.
    let own = conn.is_autocommit();
    if own {
        conn.execute_batch("BEGIN IMMEDIATE")?;
    }
    let appended = append(conn, now_ms(), action, task_id, &details);
    if own {
        match &appended {
            Ok(_) => conn.execute_batch("COMMIT")?,
            Err(_) => {
                let _ = conn.execute_batch("ROLLBACK");
            }
        }
    }
    appended
}

fn append(conn: &Connection, ts: i64, action: &str, task_id: Option<&str>, details: &str) -> Result<i64, DbError> {
    let prev = last_hash(conn)?;
    let hash = row_hash(&prev, ts, action, task_id, details);
    conn.prepare_cached("INSERT INTO audit (ts, action, task_id, details_json, prev_hash, hash) VALUES (?1, ?2, ?3, ?4, ?5, ?6)")?
        .execute(params![ts, action, task_id, details, prev, hash])?;
    let id = conn.last_insert_rowid();
    conn.prepare_cached("INSERT OR REPLACE INTO audit_head (one, last_id, hash) VALUES (1, ?1, ?2)")?.execute(params![id, hash])?;
    Ok(id)
}

/// Follow the audit from its first row to its last: every chained row must carry the hash of
/// the row before it and a hash that matches its own content, and the last row must be the one
/// `audit_head` names. The first place where that does not hold is named. Rows from before the
/// chain have no hash of their own; the first chained row holds the hash of all of them, so one
/// of them removed or changed shows there.
///
/// It shows a change made around CraftCrew (the triggers dropped, rows edited or removed). It
/// does not stop someone who rewrites every hash after the change: there is no secret in it.
pub fn verify_audit(conn: &Connection) -> Result<AuditVerify, DbError> {
    let rows = links(conn)?;
    let mut check = AuditVerify { rows: rows.len() as u64, ..AuditVerify::default() };
    let mut chain = String::new();
    let mut before: Option<i64> = None;
    let broken = |row: i64, what: String| Some(AuditBreak { row, what });
    for l in &rows {
        match (&l.hash, &l.prev_hash) {
            (Some(hash), Some(prev)) => {
                if *prev != chain && check.broken.is_none() {
                    check.broken = broken(
                        l.id,
                        match (before, check.chained) {
                            (None, _) => {
                                format!("row #{} is the first there is, but it was written after others: the rows before it were removed", l.id)
                            }
                            (Some(b), 0) => format!(
                                "the rows up to #{b} (from before the audit was chained) are not the ones row #{} was written after: one of them was removed or changed",
                                l.id
                            ),
                            (Some(b), _) => {
                                format!("row #{} does not follow row #{b}: a row between them was removed, or row #{b} was replaced", l.id)
                            }
                        },
                    );
                }
                if row_hash(prev, l.ts, &l.action, l.task_id.as_deref(), &l.details) != *hash && check.broken.is_none() {
                    check.broken = broken(l.id, format!("row #{} was changed: its content does not match its hash", l.id));
                }
                chain.clone_from(hash);
                check.chained += 1;
            }
            _ => {
                if check.chained > 0 && check.broken.is_none() {
                    check.broken = broken(l.id, format!("row #{} has no hash though rows before it have: it was not written by CraftCrew", l.id));
                }
                chain = row_hash(&chain, l.ts, &l.action, l.task_id.as_deref(), &l.details);
            }
        }
        before = Some(l.id);
    }
    if check.broken.is_none() {
        let head: Option<(i64, String)> =
            conn.query_row("SELECT last_id, hash FROM audit_head WHERE one = 1", [], |row| Ok((row.get(0)?, row.get(1)?))).optional()?;
        check.broken = match (head, before) {
            (Some((last, hash)), Some(newest)) if last == newest && hash == chain => None,
            (Some((last, _)), Some(newest)) if newest < last => {
                broken(newest, format!("the audit ended with row #{last} and now ends with row #{newest}: its newest rows were removed"))
            }
            (Some((last, _)), Some(newest)) => broken(
                newest,
                format!("the audit's last row is #{newest}, not the row #{last} CraftCrew wrote last: rows were added or replaced at its end"),
            ),
            (Some((last, _)), None) => broken(last, format!("the audit is empty, and it ended with row #{last}: every row was removed")),
            (None, _) if check.chained > 0 => broken(before.unwrap_or(0), "the record of where the audit ends is missing".to_owned()),
            (None, _) => None,
        };
    }
    Ok(check)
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
            let e = c.execute("UPDATE audit SET action = 'nothing' WHERE id = ?1", [id]).unwrap_err();
            assert!(e.to_string().contains("the audit is append-only: a row cannot be changed"), "{e}");
            let e = c.execute("DELETE FROM audit", []).unwrap_err();
            assert!(e.to_string().contains("the audit is append-only: a row cannot be deleted"), "{e}");
            assert_eq!(list_audit(c, None, None)?.len(), 1);
            Ok(())
        })
        .unwrap();
    }

    /// The triggers gone, as someone who wants to change the audit would first do.
    fn unguard(c: &Connection) {
        c.execute_batch("DROP TRIGGER audit_no_update; DROP TRIGGER audit_no_delete;").unwrap();
    }

    fn filled(n: i64) -> (tempfile::TempDir, crate::db::Db, Vec<i64>) {
        let (tmp, db) = temp_db();
        let ids = db.with(|c| (0..n).map(|i| insert_audit(c, "approval", Some("ab12cd"), &json!({"n": i, "by": "craftcrew"}))).collect()).unwrap();
        (tmp, db, ids)
    }

    #[test]
    fn every_row_follows_the_one_before_it() {
        let (_tmp, db, ids) = filled(5);
        db.with(|c| {
            let check = verify_audit(c)?;
            assert_eq!((check.rows, check.chained, check.is_whole()), (5, 5, true), "{check:?}");
            let hashes: Vec<(Option<String>, Option<String>)> = c
                .prepare("SELECT prev_hash, hash FROM audit ORDER BY id")?
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
                .collect::<Result<_, _>>()?;
            assert_eq!(hashes[0].0.as_deref(), Some(""), "the first row follows nothing");
            for pair in hashes.windows(2) {
                assert_eq!(pair[1].0, pair[0].1, "each row carries the hash of the row before it");
                assert_eq!(pair[0].1.as_ref().map(String::len), Some(64));
            }
            // Written inside a transaction or outside one: the same chain.
            Ok(())
        })
        .unwrap();
        db.transaction(|tx| {
            insert_audit(tx, "install", None, &json!({"app": "photocraft"}))?;
            insert_audit(tx, "update", None, &json!({"app": "photocraft"}))?;
            Ok(())
        })
        .unwrap();
        // A transaction that fails leaves no row and the end where it was.
        let failed: Result<(), DbError> = db.transaction(|tx| {
            insert_audit(tx, "rollback", None, &json!({}))?;
            Err(DbError::TaskNotFound("x".into()))
        });
        assert!(failed.is_err());
        let check = db.with(verify_audit).unwrap();
        assert_eq!((check.rows, check.chained, check.broken), (7, 7, None));
        assert_eq!(ids.len(), 5);
    }

    #[test]
    fn a_removed_row_shows_and_the_place_is_named() {
        // In the middle: the row after it does not follow the row before it.
        let (_tmp, db, ids) = filled(6);
        db.with(|c| {
            unguard(c);
            c.execute("DELETE FROM audit WHERE id = ?1", [ids[2]])?;
            let broken = verify_audit(c)?.broken.unwrap();
            assert_eq!(broken.row, ids[3]);
            assert_eq!(
                broken.what,
                format!("row #{} does not follow row #{}: a row between them was removed, or row #{} was replaced", ids[3], ids[1], ids[1])
            );
            // The rows that are left are read as before.
            assert_eq!(list_audit(c, None, None)?.len(), 5);
            Ok(())
        })
        .unwrap();

        // The newest rows: the chain of what is left holds, the recorded end does not.
        let (_tmp, db, ids) = filled(4);
        db.with(|c| {
            unguard(c);
            c.execute("DELETE FROM audit WHERE id >= ?1", [ids[2]])?;
            let broken = verify_audit(c)?.broken.unwrap();
            assert_eq!(
                (broken.row, broken.what.as_str()),
                (ids[1], "the audit ended with row #4 and now ends with row #2: its newest rows were removed")
            );
            c.execute("DELETE FROM audit", [])?;
            assert_eq!(verify_audit(c)?.broken.unwrap().what, "the audit is empty, and it ended with row #4: every row was removed");
            Ok(())
        })
        .unwrap();

        // The first row.
        let (_tmp, db, ids) = filled(3);
        db.with(|c| {
            unguard(c);
            c.execute("DELETE FROM audit WHERE id = ?1", [ids[0]])?;
            let broken = verify_audit(c)?.broken.unwrap();
            assert_eq!(broken.row, ids[1]);
            assert!(broken.what.contains("the rows before it were removed"), "{}", broken.what);
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn a_changed_or_added_row_shows() {
        let (_tmp, db, ids) = filled(4);
        db.with(|c| {
            unguard(c);
            c.execute("UPDATE audit SET details_json = '{\"n\":1,\"by\":\"nobody\"}' WHERE id = ?1", [ids[1]])?;
            let broken = verify_audit(c)?.broken.unwrap();
            assert_eq!((broken.row, broken.what), (ids[1], format!("row #{} was changed: its content does not match its hash", ids[1])));
            Ok(())
        })
        .unwrap();
        // The time, the action and the task are part of it too.
        for change in ["ts = ts + 1", "action = 'install'", "task_id = NULL", "task_id = ''"] {
            let (_tmp, db, ids) = filled(3);
            db.with(|c| {
                unguard(c);
                c.execute(&format!("UPDATE audit SET {change} WHERE id = ?1"), [ids[2]])?;
                assert_eq!(verify_audit(c)?.broken.map(|b| b.row), Some(ids[2]), "{change}");
                Ok(())
            })
            .unwrap();
        }
        // A row written by hand, without a hash or with one copied.
        let (_tmp, db, ids) = filled(2);
        db.with(|c| {
            c.execute("INSERT INTO audit (ts, action, details_json) VALUES (1, 'approval', '{}')", [])?;
            let broken = verify_audit(c)?.broken.unwrap();
            assert_eq!(broken.row, ids[1] + 1);
            assert!(broken.what.contains("has no hash though rows before it have"), "{}", broken.what);
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn rows_from_before_the_chain_are_read_and_covered() {
        let (_tmp, db) = temp_db();
        db.with(|c| {
            // As migration 24 finds them: no hashes.
            for n in 0..3 {
                c.execute(
                    "INSERT INTO audit (ts, action, task_id, details_json) VALUES (?1, 'dangerous_run', 'old001', '{\"agent\":\"claude\"}')",
                    [n],
                )?;
            }
            let old = verify_audit(c)?;
            assert_eq!((old.rows, old.chained, old.broken), (3, 0, None), "nothing to check yet, and nothing wrong");
            assert_eq!(list_audit(c, Some("dangerous_run"), None)?.len(), 3);
            let first_new = insert_audit(c, "approval", None, &json!({"by": "craftcrew-app"}))?;
            insert_audit(c, "approval", None, &json!({"by": "craftcrew-mcp"}))?;
            let check = verify_audit(c)?;
            assert_eq!((check.rows, check.chained, check.broken), (5, 2, None));
            // An old row removed afterwards shows at the first new one.
            unguard(c);
            c.execute("DELETE FROM audit WHERE id = 2", [])?;
            let broken = verify_audit(c)?.broken.unwrap();
            assert_eq!(broken.row, first_new);
            assert!(
                broken.what.starts_with("the rows up to #3 (from before the audit was chained) are not the ones row #4 was written after"),
                "{}",
                broken.what
            );
            assert_eq!(list_audit(c, None, None)?.len(), 4, "what is left is still read");
            Ok(())
        })
        .unwrap();
    }
}

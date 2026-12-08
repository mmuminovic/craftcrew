//! `events`: everything an agent reported for a task, in order.

use rusqlite::{Connection, Row, params};
use serde::Serialize;
use serde_json::Value;

use super::{json, limit, to_json};
use crate::db::{DbError, now_ms};

#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    /// Grows with every event (never reused), so readers can continue after the last one seen.
    pub id: i64,
    pub task_id: String,
    pub ts: i64,
    /// The `type` column: what happened (`text`, `tool_call`, `screenshot`, …).
    pub kind: String,
    pub payload: Value,
}

fn from_row(row: &Row<'_>) -> rusqlite::Result<Event> {
    Ok(Event { id: row.get("id")?, task_id: row.get("task_id")?, ts: row.get("ts")?, kind: row.get("type")?, payload: json(row, "payload_json")? })
}

/// Append an event to the task; returns its ID. Many events are fastest in one
/// `Db::transaction`.
pub fn insert_event<T: Serialize + ?Sized>(conn: &Connection, task_id: &str, kind: &str, payload: &T) -> Result<i64, DbError> {
    conn.prepare_cached("INSERT INTO events (task_id, ts, type, payload_json) VALUES (?1, ?2, ?3, ?4)")?.execute(params![
        task_id,
        now_ms(),
        kind,
        to_json(payload)?
    ])?;
    Ok(conn.last_insert_rowid())
}

/// The task's events after `after_id` (0 for all), oldest first.
pub fn list_events(conn: &Connection, task_id: &str, after_id: i64, max: Option<u32>) -> Result<Vec<Event>, DbError> {
    let mut stmt =
        conn.prepare_cached("SELECT id, task_id, ts, type, payload_json FROM events WHERE task_id = ?1 AND id > ?2 ORDER BY id LIMIT ?3")?;
    Ok(stmt.query_map(params![task_id, after_id, limit(max)], from_row)?.collect::<Result<_, _>>()?)
}

pub fn count_events(conn: &Connection, task_id: &str) -> Result<u64, DbError> {
    let count: i64 = conn.prepare_cached("SELECT COUNT(*) FROM events WHERE task_id = ?1")?.query_row([task_id], |row| row.get(0))?;
    Ok(u64::try_from(count).unwrap_or_default())
}

/// Delete the task's events; returns how many. (Deleting the task deletes them too.)
pub fn delete_events(conn: &Connection, task_id: &str) -> Result<usize, DbError> {
    Ok(conn.prepare_cached("DELETE FROM events WHERE task_id = ?1")?.execute([task_id])?)
}

/// The condition of an event a cleanup removes: older than `?1` and not of a kept task
/// (`mark_kept_tasks`), or of an app command that goes itself (made before `?2`).
const OLD: &str = "(ts < ?1 AND task_id NOT IN (SELECT id FROM temp.prune_keep)) \
                   OR task_id IN (SELECT id FROM tasks WHERE kind = 'app_command' AND created_at < ?2 AND state IN ('done', 'failed', 'cancelled') \
                                  AND id NOT IN (SELECT id FROM temp.prune_keep))";

/// How many events a cleanup removes and the size of their content: the ones from before
/// `before`, and every event of the app commands made before `commands_before`. `None`: none on
/// that account. Call `mark_kept_tasks` first.
pub fn count_old_events(conn: &Connection, before: Option<i64>, commands_before: Option<i64>) -> Result<(u64, u64), DbError> {
    let (count, bytes): (i64, i64) = conn.query_row(
        &format!("SELECT COUNT(*), COALESCE(SUM(LENGTH(payload_json)), 0) FROM events WHERE {OLD}"),
        params![before.unwrap_or(i64::MIN), commands_before.unwrap_or(i64::MIN)],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    Ok((u64::try_from(count).unwrap_or_default(), u64::try_from(bytes).unwrap_or_default()))
}

/// Remove at most `max` events from before `before` that are not of a kept task; returns how
/// many went. In pieces, so the database is not held for the whole of a long history.
pub fn delete_old_events(conn: &Connection, before: i64, max: u32) -> Result<usize, DbError> {
    Ok(conn.execute(
        "DELETE FROM events WHERE id IN (SELECT id FROM events WHERE ts < ?1 AND task_id NOT IN (SELECT id FROM temp.prune_keep) LIMIT ?2)",
        params![before, max],
    )?)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use serde_json::json;

    use super::*;
    use crate::db::Db;
    use crate::repo::delete_task;
    use crate::repo::testing::{task, temp_db};

    #[test]
    fn crud() {
        let (_tmp, db) = temp_db();
        db.with(|c| {
            let t = task(c)?;
            let other = task(c)?;
            let first = insert_event(c, &t, "text", &json!({"text": "Hello"}))?;
            let second = insert_event(c, &t, "tool_call", &json!({"name": "app_screenshot", "input": {}}))?;
            insert_event(c, &other, "text", &json!({"text": "other"}))?;
            assert!(second > first);

            let events = list_events(c, &t, 0, None)?;
            assert_eq!(events.len(), 2);
            assert_eq!((events[0].id, events[0].kind.as_str(), &events[0].payload), (first, "text", &json!({"text": "Hello"})));
            assert_eq!(events[1].task_id, t);
            assert!(events[0].ts > 0 && events[1].ts >= events[0].ts);
            assert_eq!(list_events(c, &t, first, None)?.iter().map(|e| e.id).collect::<Vec<_>>(), [second]);
            assert_eq!(list_events(c, &t, 0, Some(1))?.len(), 1);
            assert_eq!(count_events(c, &t)?, 2);

            assert_eq!(delete_events(c, &t)?, 2);
            assert_eq!(count_events(c, &t)?, 0);
            assert_eq!(count_events(c, &other)?, 1);

            // Events go with their task, and need one.
            delete_task(c, &other)?;
            assert_eq!(count_events(c, &other)?, 0);
            assert!(insert_event(c, "nema00", "text", &json!({})).is_err());
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn ten_thousand_events_in_one_transaction_under_a_second() {
        let (_tmp, db) = temp_db();
        let t = db.with(task).unwrap();
        let start = Instant::now();
        db.transaction(|tx| {
            for i in 0..10_000 {
                insert_event(tx, &t, "text", &json!({"text": "Step", "i": i}))?;
            }
            Ok(())
        })
        .unwrap();
        let took = start.elapsed();
        assert!(took < Duration::from_secs(1), "10 000 events: {took:?}");
        assert_eq!(db.with(|c| count_events(c, &t)).unwrap(), 10_000);
    }

    /// Writer threads share one `Db`; others open their own connection to the same file, as
    /// the daemon and the CLI do.
    #[test]
    fn four_threads_write_events_at_once() {
        const PER_THREAD: i64 = 500;
        let (tmp, db) = temp_db();
        let db = Arc::new(db);
        let tasks: Vec<String> = (0..4).map(|_| db.with(task).unwrap()).collect();

        let shared: Vec<_> = tasks
            .iter()
            .cloned()
            .map(|t| {
                let db = Arc::clone(&db);
                std::thread::spawn(move || {
                    for i in 0..PER_THREAD {
                        db.with(|c| insert_event(c, &t, "text", &json!({"i": i}))).unwrap();
                    }
                })
            })
            .collect();
        let path = tmp.path().join("craftcrew.db");
        let own: Vec<_> = tasks
            .iter()
            .cloned()
            .map(|t| {
                let path = path.clone();
                std::thread::spawn(move || {
                    let db = Db::open(&path).unwrap();
                    for chunk in 0..PER_THREAD / 50 {
                        db.transaction(|tx| {
                            for i in 0..50 {
                                insert_event(tx, &t, "own", &json!({"i": chunk * 50 + i}))?;
                            }
                            Ok(())
                        })
                        .unwrap();
                    }
                })
            })
            .collect();
        for h in shared.into_iter().chain(own) {
            h.join().unwrap();
        }

        db.with(|c| {
            for t in &tasks {
                let events = list_events(c, t, 0, None)?;
                assert_eq!(events.len() as i64, PER_THREAD * 2);
                // Each writer's events keep their order.
                for kind in ["text", "own"] {
                    let order: Vec<i64> = events.iter().filter(|e| e.kind == kind).map(|e| e.payload["i"].as_i64().unwrap()).collect();
                    assert_eq!(order, (0..PER_THREAD).collect::<Vec<_>>(), "{kind}");
                }
            }
            let distinct: i64 = c.query_row("SELECT COUNT(DISTINCT id) FROM events", [], |r| r.get(0))?;
            assert_eq!(distinct, PER_THREAD * 2 * 4);
            Ok(())
        })
        .unwrap();
    }
}

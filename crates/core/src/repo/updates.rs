//! `updates`: installs, updates and rollbacks of official app releases.

use craftcrew_proto::CraftApp;
use rusqlite::{Connection, OptionalExtension, Row, params};
use serde_json::Value;

use super::{json, limit, parse, to_json};
use crate::db::{DbError, now_ms};

#[derive(Debug, Clone, PartialEq)]
pub struct NewUpdate {
    pub app: CraftApp,
    /// `None` for a first install.
    pub from_version: Option<String>,
    pub to_version: String,
    /// How it went: `started`, `ok`, `failed`, `rolled_back`, …
    pub result: String,
    pub details: Value,
}

#[derive(Debug, Clone, PartialEq)]
pub struct UpdateRecord {
    pub id: i64,
    pub app: CraftApp,
    pub from_version: Option<String>,
    pub to_version: String,
    pub ts: i64,
    pub result: String,
    pub details: Value,
}

const COLUMNS: &str = "id, app, from_version, to_version, ts, result, details_json";

fn from_row(row: &Row<'_>) -> rusqlite::Result<UpdateRecord> {
    Ok(UpdateRecord {
        id: row.get("id")?,
        app: parse(row, "app")?,
        from_version: row.get("from_version")?,
        to_version: row.get("to_version")?,
        ts: row.get("ts")?,
        result: row.get("result")?,
        details: json(row, "details_json")?,
    })
}

pub fn insert_update(conn: &Connection, new: &NewUpdate) -> Result<UpdateRecord, DbError> {
    conn.prepare_cached("INSERT INTO updates (app, from_version, to_version, ts, result, details_json) VALUES (?1, ?2, ?3, ?4, ?5, ?6)")?
        .execute(params![new.app.as_str(), new.from_version, new.to_version, now_ms(), new.result, to_json(&new.details)?])?;
    let id = conn.last_insert_rowid();
    get_update(conn, id)?.ok_or(DbError::Sqlite(rusqlite::Error::QueryReturnedNoRows))
}

pub fn get_update(conn: &Connection, id: i64) -> Result<Option<UpdateRecord>, DbError> {
    Ok(conn.prepare_cached(&format!("SELECT {COLUMNS} FROM updates WHERE id = ?1"))?.query_row([id], from_row).optional()?)
}

/// Records, newest first; only `app`'s if given.
pub fn list_updates(conn: &Connection, app: Option<CraftApp>, max: Option<u32>) -> Result<Vec<UpdateRecord>, DbError> {
    let mut stmt = conn.prepare_cached(&format!("SELECT {COLUMNS} FROM updates WHERE ?1 IS NULL OR app = ?1 ORDER BY id DESC LIMIT ?2"))?;
    Ok(stmt.query_map(params![app.map(CraftApp::as_str), limit(max)], from_row)?.collect::<Result<_, _>>()?)
}

/// Record how a started update ended; `false` if there is no such record.
pub fn set_update_result(conn: &Connection, id: i64, result: &str, details: &Value) -> Result<bool, DbError> {
    let changed =
        conn.prepare_cached("UPDATE updates SET result = ?2, details_json = ?3 WHERE id = ?1")?.execute(params![id, result, to_json(details)?])?;
    Ok(changed > 0)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::repo::testing::temp_db;

    #[test]
    fn crud() {
        let (_tmp, db) = temp_db();
        db.with(|c| {
            let install = insert_update(
                c,
                &NewUpdate { app: CraftApp::PhotoCraft, from_version: None, to_version: "0.7.0".into(), result: "ok".into(), details: json!({}) },
            )?;
            assert_eq!(install.from_version, None);
            assert!(install.ts > 0);
            let update = insert_update(
                c,
                &NewUpdate {
                    app: CraftApp::VectorCraft,
                    from_version: Some("0.9.0".into()),
                    to_version: "0.9.1".into(),
                    result: "started".into(),
                    details: json!({"dmg": "VectorCraft-0.9.1.dmg"}),
                },
            )?;
            assert_eq!(get_update(c, update.id)?, Some(update.clone()));
            assert_eq!(get_update(c, 999)?, None);

            assert!(set_update_result(c, update.id, "failed", &json!({"error": "SHA256 does not match"}))?);
            assert!(!set_update_result(c, 999, "ok", &json!({}))?);
            let failed = get_update(c, update.id)?.unwrap();
            assert_eq!((failed.result.as_str(), &failed.details["error"]), ("failed", &json!("SHA256 does not match")));

            assert_eq!(list_updates(c, None, None)?.iter().map(|u| u.id).collect::<Vec<_>>(), [update.id, install.id]);
            assert_eq!(list_updates(c, Some(CraftApp::PhotoCraft), None)?, [install]);
            assert_eq!(list_updates(c, None, Some(1))?.len(), 1);
            Ok(())
        })
        .unwrap();
    }
}

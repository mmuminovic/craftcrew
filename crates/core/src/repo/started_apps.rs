//! `started_apps`: the app processes CraftCrew started itself, so it can quit just those.

use craftcrew_proto::CraftApp;
use rusqlite::{Connection, Row, params};

use super::parse;
use crate::db::DbError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartedApp {
    pub app: CraftApp,
    pub pid: u32,
    pub port: Option<u16>,
    pub started_at: i64,
}

fn from_row(row: &Row<'_>) -> rusqlite::Result<StartedApp> {
    Ok(StartedApp { app: parse(row, "app")?, pid: row.get("pid")?, port: row.get("port")?, started_at: row.get("started_at")? })
}

/// Remember that CraftCrew started `app` as `pid` (one process per app: a new one replaces it).
pub fn put_started_app(conn: &Connection, started: &StartedApp) -> Result<(), DbError> {
    conn.prepare_cached(
        "INSERT INTO started_apps (app, pid, port, started_at) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT (app) DO UPDATE SET pid = excluded.pid, port = excluded.port, started_at = excluded.started_at",
    )?
    .execute(params![started.app.as_str(), started.pid, started.port, started.started_at])?;
    Ok(())
}

/// Every app CraftCrew started, by app; whether each still runs is for the caller to check.
pub fn list_started_apps(conn: &Connection) -> Result<Vec<StartedApp>, DbError> {
    let mut stmt = conn.prepare_cached("SELECT app, pid, port, started_at FROM started_apps ORDER BY app")?;
    Ok(stmt.query_map([], from_row)?.collect::<Result<_, _>>()?)
}

/// Forget `app`; `false` if it was not there.
pub fn delete_started_app(conn: &Connection, app: CraftApp) -> Result<bool, DbError> {
    Ok(conn.prepare_cached("DELETE FROM started_apps WHERE app = ?1")?.execute([app.as_str()])? > 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo::testing::temp_db;

    #[test]
    fn started_apps_are_kept_one_per_app() {
        let (_tmp, db) = temp_db();
        db.with(|c| {
            assert!(list_started_apps(c)?.is_empty());
            put_started_app(c, &StartedApp { app: CraftApp::VectorCraft, pid: 10, port: Some(7979), started_at: 1 })?;
            put_started_app(c, &StartedApp { app: CraftApp::PhotoCraft, pid: 11, port: None, started_at: 2 })?;
            put_started_app(c, &StartedApp { app: CraftApp::VectorCraft, pid: 12, port: Some(7980), started_at: 3 })?;
            let all = list_started_apps(c)?;
            assert_eq!(all.len(), 2);
            assert_eq!(all.iter().find(|s| s.app == CraftApp::VectorCraft).map(|s| (s.pid, s.port)), Some((12, Some(7980))));
            assert!(delete_started_app(c, CraftApp::VectorCraft)?);
            assert!(!delete_started_app(c, CraftApp::VectorCraft)?);
            assert_eq!(list_started_apps(c)?.len(), 1);
            Ok(())
        })
        .unwrap();
    }
}

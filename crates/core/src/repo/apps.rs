//! `apps`: the official ArtCraft apps found on this Mac.

use std::path::PathBuf;

use craftcrew_proto::CraftApp;
use rusqlite::{Connection, OptionalExtension, Row, params};

use super::parse;
use crate::db::DbError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppRecord {
    pub name: CraftApp,
    /// The `.app` bundle.
    pub path: PathBuf,
    pub version: Option<String>,
    /// The official `<app>-cli` CraftCrew installed, if any.
    pub cli_version: Option<String>,
    pub control_port: Option<u16>,
    pub last_seen: i64,
}

const COLUMNS: &str = "name, path, version, cli_version, control_port, last_seen";

fn from_row(row: &Row<'_>) -> rusqlite::Result<AppRecord> {
    Ok(AppRecord {
        name: parse(row, "name")?,
        path: PathBuf::from(row.get::<_, String>("path")?),
        version: row.get("version")?,
        cli_version: row.get("cli_version")?,
        control_port: row.get("control_port")?,
        last_seen: row.get("last_seen")?,
    })
}

/// Add the app, or replace what is known about it.
pub fn upsert_app(conn: &Connection, app: &AppRecord) -> Result<(), DbError> {
    conn.prepare_cached(
        "INSERT INTO apps (name, path, version, cli_version, control_port, last_seen) VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT (name) DO UPDATE SET path = excluded.path, version = excluded.version, cli_version = excluded.cli_version,
             control_port = excluded.control_port, last_seen = excluded.last_seen",
    )?
    .execute(params![app.name.as_str(), app.path.to_string_lossy(), app.version, app.cli_version, app.control_port, app.last_seen])?;
    Ok(())
}

pub fn get_app(conn: &Connection, name: CraftApp) -> Result<Option<AppRecord>, DbError> {
    Ok(conn.prepare_cached(&format!("SELECT {COLUMNS} FROM apps WHERE name = ?1"))?.query_row([name.as_str()], from_row).optional()?)
}

/// All known apps, by name.
pub fn list_apps(conn: &Connection) -> Result<Vec<AppRecord>, DbError> {
    let mut stmt = conn.prepare_cached(&format!("SELECT {COLUMNS} FROM apps ORDER BY name"))?;
    Ok(stmt.query_map([], from_row)?.collect::<Result<_, _>>()?)
}

/// Forget the app; `false` if it was not known.
pub fn delete_app(conn: &Connection, name: CraftApp) -> Result<bool, DbError> {
    Ok(conn.prepare_cached("DELETE FROM apps WHERE name = ?1")?.execute([name.as_str()])? > 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo::testing::temp_db;

    fn vectorcraft() -> AppRecord {
        AppRecord {
            name: CraftApp::VectorCraft,
            path: "/Applications/VectorCraft.app".into(),
            version: Some("0.9.0".into()),
            cli_version: None,
            control_port: Some(7979),
            last_seen: 1_000,
        }
    }

    #[test]
    fn crud() {
        let (_tmp, db) = temp_db();
        db.with(|c| {
            assert_eq!(get_app(c, CraftApp::VectorCraft)?, None);
            upsert_app(c, &vectorcraft())?;
            assert_eq!(get_app(c, CraftApp::VectorCraft)?, Some(vectorcraft()));

            let updated = AppRecord { version: Some("0.9.1".into()), cli_version: Some("0.9.1".into()), last_seen: 2_000, ..vectorcraft() };
            upsert_app(c, &updated)?;
            assert_eq!(get_app(c, CraftApp::VectorCraft)?, Some(updated.clone()));

            let photocraft = AppRecord {
                name: CraftApp::PhotoCraft,
                path: "/Users/x/Applications/PhotoCraft.app".into(),
                version: None,
                cli_version: None,
                control_port: None,
                last_seen: 3_000,
            };
            upsert_app(c, &photocraft)?;
            assert_eq!(list_apps(c)?, [photocraft, updated]);

            assert!(delete_app(c, CraftApp::PhotoCraft)?);
            assert!(!delete_app(c, CraftApp::PhotoCraft)?);
            assert_eq!(list_apps(c)?.len(), 1);
            Ok(())
        })
        .unwrap();
    }
}

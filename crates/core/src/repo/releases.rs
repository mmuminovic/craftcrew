//! `releases`: the latest official release of each app as last checked (a cache in front of
//! GitHub), and how the last check went.

use craftcrew_proto::CraftApp;
use craftcrew_proto::ipc::Release;
use rusqlite::{Connection, OptionalExtension, Row, params};

use super::{json_opt, parse, to_json};
use crate::db::DbError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseCheck {
    pub app: CraftApp,
    /// Where `release` was read from.
    pub source: String,
    /// `None` until a check succeeds.
    pub release: Option<Release>,
    /// The last successful check.
    pub checked_at: Option<i64>,
    /// The last check, successful or not.
    pub attempted_at: i64,
    /// Why the last check failed.
    pub error: Option<String>,
}

const COLUMNS: &str = "app, source, release_json, checked_at, attempted_at, error";

fn from_row(row: &Row<'_>) -> rusqlite::Result<ReleaseCheck> {
    Ok(ReleaseCheck {
        app: parse(row, "app")?,
        source: row.get("source")?,
        release: json_opt(row, "release_json")?,
        checked_at: row.get("checked_at")?,
        attempted_at: row.get("attempted_at")?,
        error: row.get("error")?,
    })
}

pub fn get_release_check(conn: &Connection, app: CraftApp) -> Result<Option<ReleaseCheck>, DbError> {
    Ok(conn.prepare_cached(&format!("SELECT {COLUMNS} FROM releases WHERE app = ?1"))?.query_row([app.as_str()], from_row).optional()?)
}

/// A successful check of `app` at `at`: `release` read from `source`.
pub fn put_release(conn: &Connection, app: CraftApp, source: &str, release: &Release, at: i64) -> Result<(), DbError> {
    conn.prepare_cached(
        "INSERT INTO releases (app, source, release_json, checked_at, attempted_at, error) VALUES (?1, ?2, ?3, ?4, ?4, NULL)
         ON CONFLICT (app) DO UPDATE SET source = excluded.source, release_json = excluded.release_json,
             checked_at = excluded.checked_at, attempted_at = excluded.attempted_at, error = NULL",
    )?
    .execute(params![app.as_str(), source, to_json(release)?, at])?;
    Ok(())
}

/// A failed check of `app` at `at`. The release known before (and where it came from) stays.
pub fn put_release_error(conn: &Connection, app: CraftApp, source: &str, error: &str, at: i64) -> Result<(), DbError> {
    conn.prepare_cached(
        "INSERT INTO releases (app, source, release_json, checked_at, attempted_at, error) VALUES (?1, ?2, NULL, NULL, ?3, ?4)
         ON CONFLICT (app) DO UPDATE SET attempted_at = excluded.attempted_at, error = excluded.error",
    )?
    .execute(params![app.as_str(), source, at, error])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo::testing::temp_db;

    fn release(version: &str) -> Release {
        Release {
            tag: format!("v{version}"),
            version: version.into(),
            name: Some(format!("VectorCraft v{version}")),
            published_at: Some("2026-10-11T00:56:53Z".into()),
            url: None,
            dmg: None,
            cli_zip: None,
            sums: None,
            portable: None,
            platform: None,
            msi: None,
        }
    }

    #[test]
    fn checks_and_failures() {
        let (_tmp, db) = temp_db();
        db.with(|c| {
            let app = CraftApp::VectorCraft;
            assert_eq!(get_release_check(c, app)?, None);
            // The first check fails: nothing known yet.
            put_release_error(c, app, "https://a", "no network", 10)?;
            let check = get_release_check(c, app)?.unwrap();
            assert_eq!((check.release.clone(), check.checked_at, check.attempted_at, check.error.as_deref()), (None, None, 10, Some("no network")));

            put_release(c, app, "https://a", &release("0.9.0"), 20)?;
            let check = get_release_check(c, app)?.unwrap();
            assert_eq!((check.checked_at, check.attempted_at, check.error), (Some(20), 20, None));
            assert_eq!(check.release, Some(release("0.9.0")));

            // A later failure keeps the release and when it was read.
            put_release_error(c, app, "https://b", "403", 30)?;
            let check = get_release_check(c, app)?.unwrap();
            assert_eq!(check.release, Some(release("0.9.0")));
            assert_eq!(
                (check.source.as_str(), check.checked_at, check.attempted_at, check.error.as_deref()),
                ("https://a", Some(20), 30, Some("403"))
            );
            assert_eq!(get_release_check(c, CraftApp::FilmCraft)?, None);
            Ok(())
        })
        .unwrap();
    }
}

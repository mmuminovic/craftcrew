//! `command_reviews`: the user's verdict on a command of an app (an edit, or risky), for every
//! version of the app from then on (`docs/APPS.md` › How CraftCrew knows what each version can do).

use std::collections::BTreeMap;

use craftcrew_proto::{CraftApp, ReviewVerdict};
use rusqlite::{Connection, params};

use crate::db::DbError;

/// Record the user's verdict on `command` of `app`, replacing an earlier one.
pub fn put_review(conn: &Connection, app: CraftApp, command: &str, verdict: ReviewVerdict, at: i64) -> Result<(), DbError> {
    conn.prepare_cached("INSERT OR REPLACE INTO command_reviews (app, command, verdict, reviewed_at) VALUES (?1, ?2, ?3, ?4)")?.execute(params![
        app.as_str(),
        command,
        verdict.as_str(),
        at
    ])?;
    Ok(())
}

/// Forget the verdict on `command`; `false` when there was none.
pub fn delete_review(conn: &Connection, app: CraftApp, command: &str) -> Result<bool, DbError> {
    Ok(conn.prepare_cached("DELETE FROM command_reviews WHERE app = ?1 AND command = ?2")?.execute(params![app.as_str(), command])? > 0)
}

/// Every verdict on `app`'s commands, by command id.
pub fn list_reviews(conn: &Connection, app: CraftApp) -> Result<BTreeMap<String, ReviewVerdict>, DbError> {
    let mut stmt = conn.prepare_cached("SELECT command, verdict FROM command_reviews WHERE app = ?1")?;
    let rows = stmt.query_map([app.as_str()], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)))?;
    let mut out = BTreeMap::new();
    for row in rows {
        let (command, verdict) = row?;
        // The table allows only `edit` and `risky`.
        if let Ok(verdict) = verdict.parse() {
            out.insert(command, verdict);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo::testing::temp_db;

    #[test]
    fn crud() {
        let (_tmp, db) = temp_db();
        db.with(|c| {
            put_review(c, CraftApp::PhotoCraft, "layer.purgeAll", ReviewVerdict::Risky, 1)?;
            put_review(c, CraftApp::PhotoCraft, "tools.load", ReviewVerdict::Edit, 2)?;
            put_review(c, CraftApp::VectorCraft, "tools.load", ReviewVerdict::Risky, 3)?;
            put_review(c, CraftApp::PhotoCraft, "layer.purgeAll", ReviewVerdict::Edit, 4)?;
            let photo = list_reviews(c, CraftApp::PhotoCraft)?;
            assert_eq!(photo.get("layer.purgeAll"), Some(&ReviewVerdict::Edit), "the later verdict");
            assert_eq!(photo.len(), 2);
            assert!(delete_review(c, CraftApp::PhotoCraft, "tools.load")?);
            assert!(!delete_review(c, CraftApp::PhotoCraft, "tools.load")?);
            assert_eq!(list_reviews(c, CraftApp::PhotoCraft)?.len(), 1);
            assert_eq!(list_reviews(c, CraftApp::VectorCraft)?.get("tools.load"), Some(&ReviewVerdict::Risky));
            Ok(())
        })
        .unwrap();
    }
}

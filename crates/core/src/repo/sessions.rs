//! `sessions`: conversations, each in one folder. A message is an agent task with
//! `crew_session_id` set; the tasks of a session, oldest first, are its transcript.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use craftcrew_proto::ipc::SessionSettings;
use craftcrew_proto::{Narrator, SessionMode};
use rusqlite::{Connection, OptionalExtension, Row, params};

use super::tasks::{COLUMNS, Task, from_row, new_task_id};
use crate::db::{DbError, now_ms};

/// Tries before giving up on finding an unused ID.
const ID_ATTEMPTS: usize = 16;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    pub id: String,
    pub title: String,
    /// `~/CraftCrew/sessions/<id>/`: every message works and saves here.
    pub workdir: PathBuf,
    pub created_at: i64,
    /// The last message (or rename).
    pub updated_at: i64,
    /// The skills its agent gets, by name; `None`: the default ones.
    pub skills: Option<Vec<String>>,
    /// One agent for every app, or an agent per app.
    pub mode: SessionMode,
    /// The narrator its messages speak with; `None`: the settings' (migration 12).
    pub narrator: Option<Narrator>,
    /// What its messages are sent with until a message changes it (migration 20).
    pub settings: SessionSettings,
}

fn session_row(row: &Row<'_>) -> rusqlite::Result<Session> {
    let id: String = row.get("id")?;
    Ok(Session {
        title: row.get("title")?,
        workdir: PathBuf::from(row.get::<_, String>("workdir")?),
        created_at: row.get("created_at")?,
        updated_at: row.get("updated_at")?,
        skills: saved(&id, "skills", row.get("skills_json")?),
        // A mode a newer version wrote is read as the one every version knows.
        mode: {
            let mode: String = row.get("mode")?;
            mode.parse().unwrap_or_else(|_| {
                unreadable(&id, "mode", &format!("\"{mode}\" is not a mode this version knows"));
                SessionMode::default()
            })
        },
        // One a newer version wrote in a form this one cannot read: the settings' narrator.
        narrator: saved(&id, "narrator", row.get("narrator_json")?),
        // Settings a newer version wrote in a form this one cannot read: none chosen.
        settings: saved(&id, "settings", row.get("settings_json")?).unwrap_or_default(),
        id,
    })
}

/// A value saved with the session, or `None` when this version cannot read it (a newer version
/// wrote it, or the row is damaged): the session then works with the default, and the log says so.
fn saved<T: serde::de::DeserializeOwned>(session: &str, what: &str, json: Option<String>) -> Option<T> {
    let json = json?;
    match serde_json::from_str(&json) {
        Ok(value) => Some(value),
        Err(e) => {
            unreadable(session, what, &e.to_string());
            None
        }
    }
}

/// Said once per session and value: the row is read every time the sessions are listed.
fn unreadable(session: &str, what: &str, why: &str) {
    static SAID: Mutex<BTreeSet<(String, String)>> = Mutex::new(BTreeSet::new());
    if SAID.lock().unwrap_or_else(PoisonError::into_inner).insert((session.to_owned(), what.to_owned())) {
        log::warn!("session {session}: its saved {what} cannot be read ({why}); the default is used until it is set again");
    }
}

/// A new session; its folder is `<sessions>/<id>` (made by the caller).
pub fn insert_session(conn: &Connection, title: &str, sessions_dir: &Path) -> Result<Session, DbError> {
    for _ in 0..ID_ATTEMPTS {
        let id = new_task_id();
        let now = now_ms();
        let inserted = conn
            .prepare_cached("INSERT INTO sessions (id, title, workdir, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?4)")?
            .execute(params![id, title, sessions_dir.join(&id).to_string_lossy(), now]);
        match inserted {
            Err(e) if e.sqlite_error().is_some_and(|e| e.extended_code == rusqlite::ffi::SQLITE_CONSTRAINT_PRIMARYKEY) => {}
            Err(e) => return Err(e.into()),
            Ok(_) => return get_session(conn, &id)?.ok_or(DbError::SessionNotFound(id)),
        }
    }
    Err(DbError::NoFreeTaskId)
}

pub fn get_session(conn: &Connection, id: &str) -> Result<Option<Session>, DbError> {
    Ok(conn.prepare_cached("SELECT * FROM sessions WHERE id = ?1")?.query_row([id], session_row).optional()?)
}

/// Every session, the one used last first.
pub fn list_sessions(conn: &Connection) -> Result<Vec<Session>, DbError> {
    let mut stmt = conn.prepare_cached("SELECT * FROM sessions ORDER BY updated_at DESC, rowid DESC")?;
    Ok(stmt.query_map([], session_row)?.collect::<Result<_, _>>()?)
}

pub fn rename_session(conn: &Connection, id: &str, title: &str) -> Result<(), DbError> {
    let changed = conn.prepare_cached("UPDATE sessions SET title = ?2, updated_at = ?3 WHERE id = ?1")?.execute(params![id, title, now_ms()])?;
    if changed == 0 { Err(DbError::SessionNotFound(id.to_owned())) } else { Ok(()) }
}

/// The skills the session's agent gets from its next message on; `None`: the default ones.
pub fn set_session_skills(conn: &Connection, id: &str, skills: Option<&[String]>) -> Result<(), DbError> {
    let json = skills.map(serde_json::to_string).transpose()?;
    let changed = conn.prepare_cached("UPDATE sessions SET skills_json = ?2 WHERE id = ?1")?.execute(params![id, json])?;
    if changed == 0 { Err(DbError::SessionNotFound(id.to_owned())) } else { Ok(()) }
}

/// The narrator of the session's messages from now on; `None`: the settings'.
pub fn set_session_narrator(conn: &Connection, id: &str, narrator: Option<&Narrator>) -> Result<(), DbError> {
    let json = narrator.map(serde_json::to_string).transpose()?;
    let changed = conn.prepare_cached("UPDATE sessions SET narrator_json = ?2 WHERE id = ?1")?.execute(params![id, json])?;
    if changed == 0 { Err(DbError::SessionNotFound(id.to_owned())) } else { Ok(()) }
}

/// What the session's messages are sent with from its next message on.
pub fn set_session_settings(conn: &Connection, id: &str, settings: &SessionSettings) -> Result<(), DbError> {
    let json = serde_json::to_string(settings)?;
    let changed = conn.prepare_cached("UPDATE sessions SET settings_json = ?2 WHERE id = ?1")?.execute(params![id, json])?;
    if changed == 0 { Err(DbError::SessionNotFound(id.to_owned())) } else { Ok(()) }
}

/// How the session's messages are given to agents from its next message on.
pub fn set_session_mode(conn: &Connection, id: &str, mode: SessionMode) -> Result<(), DbError> {
    let changed = conn.prepare_cached("UPDATE sessions SET mode = ?2 WHERE id = ?1")?.execute(params![id, mode.as_str()])?;
    if changed == 0 { Err(DbError::SessionNotFound(id.to_owned())) } else { Ok(()) }
}

/// The session was used now (a message was sent).
pub fn touch_session(conn: &Connection, id: &str) -> Result<(), DbError> {
    let changed = conn.prepare_cached("UPDATE sessions SET updated_at = ?2 WHERE id = ?1")?.execute(params![id, now_ms()])?;
    if changed == 0 { Err(DbError::SessionNotFound(id.to_owned())) } else { Ok(()) }
}

/// Remove the session from the list; its tasks stay (without a session) and so do its files.
/// `false` if there was no such session.
pub fn delete_session(conn: &Connection, id: &str) -> Result<bool, DbError> {
    Ok(conn.prepare_cached("DELETE FROM sessions WHERE id = ?1")?.execute([id])? > 0)
}

/// Make task `task_id` a message of session `session_id`.
pub fn set_task_crew_session(conn: &Connection, task_id: &str, session_id: &str) -> Result<(), DbError> {
    let changed = conn.prepare_cached("UPDATE tasks SET crew_session_id = ?2 WHERE id = ?1")?.execute(params![task_id, session_id])?;
    if changed == 0 { Err(DbError::TaskNotFound(task_id.to_owned())) } else { Ok(()) }
}

/// The messages of a session, oldest first.
pub fn session_tasks(conn: &Connection, session_id: &str) -> Result<Vec<Task>, DbError> {
    let mut stmt = conn.prepare_cached(&format!("SELECT {COLUMNS} FROM tasks WHERE crew_session_id = ?1 ORDER BY created_at, rowid"))?;
    Ok(stmt.query_map([session_id], from_row)?.collect::<Result<_, _>>()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo::testing::{task, temp_db};
    use crate::repo::{delete_task, get_task};

    #[test]
    fn saved_values_this_version_cannot_read_fall_back_to_the_default() {
        let (_tmp, db) = temp_db();
        db.with(|c| {
            let s = insert_session(c, "Poster", Path::new("/w/sessions"))?;
            c.execute(
                "UPDATE sessions SET settings_json = '{\"apps\": 7}', narrator_json = 'not json', skills_json = '{}', mode = 'swarm' WHERE id = ?1",
                params![s.id],
            )?;
            // The session is still listed and usable, with nothing chosen.
            let read = get_session(c, &s.id)?.unwrap();
            assert_eq!((read.settings, read.narrator, read.skills, read.mode), (SessionSettings::default(), None, None, SessionMode::default()));
            assert_eq!(read.title, "Poster");
            Ok(())
        })
        .unwrap();
        assert_eq!(saved::<Vec<String>>("s1", "skills", Some("[\"a\"]".into())), Some(vec!["a".to_owned()]));
        assert_eq!(saved::<Vec<String>>("s1", "skills", None), None);
    }

    #[test]
    fn a_session_holds_its_messages_in_order() {
        let (_tmp, db) = temp_db();
        db.with(|c| {
            let s = insert_session(c, "Poster", Path::new("/w/sessions"))?;
            assert_eq!(s.workdir, Path::new("/w/sessions").join(&s.id));
            let other = insert_session(c, "Other", Path::new("/w/sessions"))?;
            let (a, b, c2) = (task(c)?, task(c)?, task(c)?);
            set_task_crew_session(c, &a, &s.id)?;
            set_task_crew_session(c, &b, &s.id)?;
            set_task_crew_session(c, &c2, &other.id)?;
            let ids: Vec<String> = session_tasks(c, &s.id)?.into_iter().map(|t| t.id).collect();
            assert_eq!(ids, [a.clone(), b.clone()]);
            assert_eq!(get_task(c, &a)?.and_then(|t| t.crew_session), Some(s.id.clone()));
            // The one used last comes first.
            std::thread::sleep(std::time::Duration::from_millis(3));
            touch_session(c, &s.id)?;
            assert_eq!(list_sessions(c)?.first().map(|x| x.id.clone()), Some(s.id.clone()));
            rename_session(c, &s.id, "Poster v2")?;
            assert_eq!(get_session(c, &s.id)?.map(|x| x.title), Some("Poster v2".into()));
            assert!(matches!(rename_session(c, "nope", "x"), Err(DbError::SessionNotFound(_))));
            // Its skills: the default ones until chosen.
            assert_eq!(get_session(c, &s.id)?.and_then(|x| x.skills), None);
            set_session_skills(c, &s.id, Some(&["brand-kit".to_owned()]))?;
            assert_eq!(get_session(c, &s.id)?.and_then(|x| x.skills), Some(vec!["brand-kit".to_owned()]));
            set_session_skills(c, &s.id, Some(&[]))?;
            assert_eq!(get_session(c, &s.id)?.and_then(|x| x.skills), Some(vec![]));
            set_session_skills(c, &s.id, None)?;
            assert_eq!(get_session(c, &s.id)?.and_then(|x| x.skills), None);
            assert!(matches!(set_session_skills(c, "nope", None), Err(DbError::SessionNotFound(_))));
            // Its mode: one agent for every app until changed (migration 10).
            assert_eq!(get_session(c, &s.id)?.map(|x| x.mode), Some(SessionMode::Single));
            set_session_mode(c, &s.id, SessionMode::PerApp)?;
            assert_eq!(get_session(c, &s.id)?.map(|x| x.mode), Some(SessionMode::PerApp));
            assert_eq!(get_session(c, &other.id)?.map(|x| x.mode), Some(SessionMode::Single));
            assert!(matches!(set_session_mode(c, "nope", SessionMode::Single), Err(DbError::SessionNotFound(_))));
            // Its narrator: the settings' until chosen (migration 12).
            assert_eq!(get_session(c, &s.id)?.and_then(|x| x.narrator), None);
            let vesna =
                Narrator { provider: craftcrew_proto::TtsProvider::Edge, voice: Some("bs-BA-VesnaNeural".into()), language: Some("bs-BA".into()) };
            set_session_narrator(c, &s.id, Some(&vesna))?;
            assert_eq!(get_session(c, &s.id)?.and_then(|x| x.narrator), Some(vesna));
            set_session_narrator(c, &s.id, None)?;
            assert_eq!(get_session(c, &s.id)?.and_then(|x| x.narrator), None);
            assert!(matches!(set_session_narrator(c, "nope", None), Err(DbError::SessionNotFound(_))));
            // What its messages are sent with: nothing chosen until a message is sent (migration 20).
            assert!(get_session(c, &s.id)?.is_some_and(|x| x.settings.is_empty()));
            let settings = SessionSettings { template: Some("spec-hero-reveal".into()), talk: false, ..SessionSettings::default() };
            set_session_settings(c, &s.id, &settings)?;
            assert_eq!(get_session(c, &s.id)?.map(|x| x.settings), Some(settings));
            assert!(matches!(set_session_settings(c, "nope", &SessionSettings::default()), Err(DbError::SessionNotFound(_))));
            // Deleting a session keeps its tasks, without a session.
            assert!(delete_session(c, &s.id)?);
            assert!(!delete_session(c, &s.id)?);
            assert_eq!(get_task(c, &a)?.map(|t| t.crew_session), Some(None));
            assert!(session_tasks(c, &s.id)?.is_empty());
            assert!(delete_task(c, &c2)?);
            assert_eq!(list_sessions(c)?.len(), 1);
            Ok(())
        })
        .unwrap();
    }
}

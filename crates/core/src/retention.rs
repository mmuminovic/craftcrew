//! What goes when the user says how long CraftCrew keeps its own past (`[history]`,
//! `craftcrew history prune`): old events, old app-command tasks, the files in `prompts/` of
//! tasks that ended and the command lists of app versions long gone. What never goes: the
//! audit, a task's own row (its prompt, answer, error and numbers), and the events of each
//! session's last message and of every task that has not ended.
//!
//! Space freed in the database goes back to the disk: a database made by this version gives
//! pages back as it goes (`auto_vacuum = INCREMENTAL`, [`crate::db::Db::open`]); an older one is
//! rebuilt once, the first time a cleanup removes something.

use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use craftcrew_proto::history::PruneReport;

use crate::config::History;
use crate::db::{Db, DbError};
use crate::repo;

/// The stored command lists kept per app, whatever their age (and the installed version's).
pub const KEEP_CAPABILITY_VERSIONS: u32 = 5;
/// Rows removed in one step: the database is free for the rest of the daemon between steps.
const EVENTS_STEP: u32 = 20_000;
const TASKS_STEP: u32 = 500;
const DAY_MS: i64 = 86_400_000;

/// What is old: events from before one moment, the rest from before another (unix ms).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cut {
    pub events_before: Option<i64>,
    pub tasks_before: Option<i64>,
}

impl Cut {
    /// Everything older than `days` days at `now`.
    pub fn days(days: u32, now: i64) -> Self {
        let before = now.saturating_sub(i64::from(days).saturating_mul(DAY_MS));
        Self { events_before: Some(before), tasks_before: Some(before) }
    }

    /// As the settings say; `None` when they keep everything (both 0, the default).
    pub fn of(history: &History, now: i64) -> Option<Self> {
        let before = |days: u32| (days > 0).then(|| now.saturating_sub(i64::from(days).saturating_mul(DAY_MS)));
        let cut = Self { events_before: before(history.keep_events_days), tasks_before: before(history.keep_days) };
        (cut.events_before.is_some() || cut.tasks_before.is_some()).then_some(cut)
    }
}

/// Remove what `cut` calls old, or with `dry_run` only count it. `prompts` is
/// `~/.craftcrew/prompts`.
pub fn prune(db: &Db, prompts: &Path, cut: Cut, dry_run: bool) -> Result<PruneReport, DbError> {
    let mut report = PruneReport {
        dry_run,
        events_before: cut.events_before,
        tasks_before: cut.tasks_before,
        db_bytes_before: db_bytes(db.path()),
        ..PruneReport::default()
    };
    let old_prompts = db.with(|c| {
        report.kept_tasks = repo::mark_kept_tasks(c)?;
        (report.events, report.event_bytes) = repo::count_old_events(c, cut.events_before, cut.tasks_before)?;
        let Some(before) = cut.tasks_before else { return Ok(Vec::new()) };
        report.app_commands = repo::count_old_app_commands(c, before)?;
        report.capabilities = repo::count_old_capabilities(c, before, KEEP_CAPABILITY_VERSIONS)?;
        Ok(old_prompt_files(prompts, before, &repo::tasks_in_use(c, before)?))
    })?;
    report.prompt_files = old_prompts.len() as u64;
    report.prompt_bytes = old_prompts.iter().map(|(_, bytes)| bytes).sum();
    if dry_run {
        return Ok(report);
    }

    // Counted again as they go: a task may have ended or started since.
    report.events = 0;
    let mut removed_rows = 0_u64;
    if let Some(before) = cut.tasks_before {
        // First, so the events that go with a command are counted once.
        report.app_commands = 0;
        loop {
            let (tasks, events) = db.transaction(|tx| repo::delete_old_app_commands(tx, before, TASKS_STEP))?;
            report.app_commands += tasks as u64;
            report.events += events;
            if tasks == 0 {
                break;
            }
        }
        report.capabilities = db.with(|c| repo::delete_old_capabilities(c, before, KEEP_CAPABILITY_VERSIONS))? as u64;
        removed_rows += report.app_commands + report.capabilities;
        (report.prompt_files, report.prompt_bytes) = (0, 0);
        for (path, size) in &old_prompts {
            if std::fs::remove_file(path).is_ok() {
                report.prompt_files += 1;
                report.prompt_bytes += size;
            }
        }
    }
    if let Some(before) = cut.events_before {
        loop {
            let step = db.with(|c| repo::delete_old_events(c, before, EVENTS_STEP))? as u64;
            report.events += step;
            if step == 0 {
                break;
            }
        }
    }
    removed_rows += report.events;
    let _ = db.with(|c| Ok(c.execute_batch("DROP TABLE IF EXISTS temp.prune_keep")?));
    if removed_rows > 0 {
        give_back(db)?;
    }
    report.db_bytes_after = Some(db_bytes(db.path()));
    Ok(report)
}

/// Give the freed pages back to the disk. A database that does it by itself only needs the
/// order; one made before that is rebuilt once (`VACUUM`), which also turns it on.
fn give_back(db: &Db) -> Result<(), DbError> {
    db.with(|c| {
        let mode: i64 = c.query_row("PRAGMA auto_vacuum", [], |r| r.get(0))?;
        if mode == 2 {
            c.execute_batch("PRAGMA incremental_vacuum")?;
        } else {
            c.execute_batch("PRAGMA auto_vacuum = INCREMENTAL; VACUUM")?;
        }
        // The write-ahead log holds what was removed until it is folded in.
        let _ = c.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()));
        Ok(())
    })
}

/// The database file with its write-ahead log.
pub fn db_bytes(path: &Path) -> u64 {
    let size = |p: &Path| std::fs::metadata(p).map_or(0, |m| m.len());
    let mut wal = path.as_os_str().to_owned();
    wal.push("-wal");
    size(path) + size(Path::new(&wal))
}

/// The files in `prompts` (`<task id>.<what>`) last written before `before` whose task is not in
/// `in_use`: it ended before then, or is not in the database any more.
fn old_prompt_files(prompts: &Path, before: i64, in_use: &std::collections::HashSet<String>) -> Vec<(PathBuf, u64)> {
    let Ok(read) = std::fs::read_dir(prompts) else { return Vec::new() };
    let mut old = Vec::new();
    for entry in read.filter_map(Result::ok) {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some((id, _)) = name.split_once('.') else { continue };
        let Ok(meta) = entry.metadata() else { continue };
        if !meta.is_file() || id.is_empty() || in_use.contains(id) {
            continue;
        }
        let written = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map_or(i64::MAX, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX));
        if written < before {
            old.push((entry.path(), meta.len()));
        }
    }
    old.sort();
    old
}

#[cfg(test)]
mod tests {
    use craftcrew_proto::{CraftApp, TaskKind, TaskState};
    use rusqlite::params;
    use serde_json::json;

    use super::*;
    use crate::db::now_ms;
    use crate::repo::testing::temp_db;
    use crate::repo::{Capabilities, CommandsSource, NewTask};

    const DAYS_40: i64 = 40 * DAY_MS;

    fn task() -> NewTask {
        NewTask {
            batch_id: None,
            kind: TaskKind::Agent,
            mode: None,
            apps: vec![CraftApp::VectorCraft],
            agent: Some(craftcrew_proto::AgentKind::Claude),
            permission: craftcrew_proto::PermissionMode::Standard,
            permission_source: None,
            prompt: "Draw a poster".into(),
            workdir: None,
            parent_task_id: None,
        }
    }

    /// A task made `age` ms ago in `state`, with `events` events of that age.
    fn old_task(db: &Db, new: &NewTask, state: TaskState, age: i64, events: usize) -> String {
        let at = now_ms() - age;
        db.transaction(|tx| {
            let t = repo::insert_task(tx, new)?;
            repo::set_task_state(tx, &t.id, state)?;
            tx.execute(
                "UPDATE tasks SET created_at = ?2, finished_at = CASE WHEN finished_at IS NULL THEN NULL ELSE ?2 END WHERE id = ?1",
                params![t.id, at],
            )?;
            for n in 0..events {
                let id = repo::insert_event(tx, &t.id, "text", &json!({"n": n, "text": "x".repeat(600)}))?;
                tx.execute("UPDATE events SET ts = ?2 WHERE id = ?1", params![id, at])?;
            }
            Ok(t.id)
        })
        .unwrap()
    }

    fn events(db: &Db, task: &str) -> u64 {
        db.with(|c| repo::count_events(c, task)).unwrap()
    }

    #[test]
    fn old_rows_go_and_the_last_messages_and_the_audit_stay() {
        let (tmp, db) = temp_db();
        let prompts = tmp.path().join("prompts");
        std::fs::create_dir_all(&prompts).unwrap();
        let agent = task();
        let command = NewTask { kind: TaskKind::AppCommand, agent: None, ..task() };

        // Old work outside sessions: its events go, its row stays.
        let old = old_task(&db, &agent, TaskState::Done, DAYS_40, 400);
        // A new one stays whole.
        let fresh = old_task(&db, &agent, TaskState::Done, DAY_MS, 30);
        // One that has not ended keeps its events, however old.
        let running = old_task(&db, &agent, TaskState::Running, DAYS_40, 20);
        let limited = old_task(&db, &agent, TaskState::Limited, DAYS_40, 5);
        // App commands: the old ones go with their events, a new one stays.
        let old_commands: Vec<String> = (0..30).map(|_| old_task(&db, &command, TaskState::Done, DAYS_40, 3)).collect();
        let new_command = old_task(&db, &command, TaskState::Done, DAY_MS, 3);

        // A session with two old messages: the last one keeps its events.
        let sessions = tmp.path().join("sessions");
        let session = db.with(|c| repo::insert_session(c, "Poster", &sessions)).unwrap();
        let first = old_task(&db, &agent, TaskState::Done, DAYS_40 + 5000, 50);
        let last = old_task(&db, &agent, TaskState::Done, DAYS_40, 40);
        // Another one whose last message a crew did: coordinator, a step and the answer share a batch.
        let crewed = db.with(|c| repo::insert_session(c, "Launch", &sessions)).unwrap();
        let before_crew = old_task(&db, &agent, TaskState::Done, DAYS_40 + 9000, 10);
        let coordinator = old_task(&db, &agent, TaskState::Done, DAYS_40 + 3000, 7);
        let step = old_task(&db, &agent, TaskState::Done, DAYS_40 + 2000, 8);
        let answer = old_task(&db, &agent, TaskState::Done, DAYS_40 + 1000, 9);
        db.transaction(|tx| {
            for id in [&first, &last] {
                repo::set_task_crew_session(tx, id, &session.id)?;
            }
            for id in [&before_crew, &coordinator, &step, &answer] {
                repo::set_task_crew_session(tx, id, &crewed.id)?;
            }
            for (id, role) in [(&coordinator, "coordinator"), (&step, "step"), (&answer, "merge")] {
                tx.execute("UPDATE tasks SET batch_id = ?2, crew_role = ?3 WHERE id = ?1", params![id, coordinator, role])?;
            }
            // The audit: old rows that must stay.
            for n in 0..20 {
                repo::insert_audit(tx, "dangerous_run", Some(&old), &json!({"n": n}))?;
            }
            tx.execute("UPDATE tasks SET final_text = 'The poster is done.' WHERE id = ?1", [&old])?;
            // Command lists: seven old versions of one app (the oldest is the installed one), one of another.
            let at = now_ms() - DAYS_40;
            for n in 0..7_i64 {
                repo::put_capabilities(
                    tx,
                    &Capabilities {
                        app: CraftApp::VectorCraft,
                        version: format!("0.{n}.0"),
                        commands: json!([]),
                        tools: None,
                        fetched_at: at + n,
                        source: CommandsSource::App,
                    },
                )?;
            }
            repo::put_capabilities(
                tx,
                &Capabilities {
                    app: CraftApp::PhotoCraft,
                    version: "0.7.0".into(),
                    commands: json!([]),
                    tools: None,
                    fetched_at: at,
                    source: CommandsSource::App,
                },
            )?;
            tx.execute(
                "INSERT INTO apps (name, path, version, last_seen) VALUES ('vectorcraft', '/Applications/VectorCraft.app', '0.0.0', ?1)",
                [at],
            )?;
            Ok(())
        })
        .unwrap();

        // Prompt files: of the old task, of a task that is gone, of the fresh and the running one.
        let stale = now_ms() - DAYS_40;
        for (id, old_file) in [(old.as_str(), true), ("gone42", true), (fresh.as_str(), false), (running.as_str(), true)] {
            for ext in ["system.md", "mcp.json"] {
                let path = prompts.join(format!("{id}.{ext}"));
                std::fs::write(&path, "x".repeat(1000)).unwrap();
                if old_file {
                    let when = UNIX_EPOCH + std::time::Duration::from_millis(u64::try_from(stale).unwrap());
                    std::fs::File::options().write(true).open(&path).unwrap().set_modified(when).unwrap();
                }
            }
        }
        std::fs::write(prompts.join("README"), "not a task's file").unwrap();

        let cut = Cut::days(30, now_ms());
        let audit_before = db.with(|c| repo::list_audit(c, None, None)).unwrap();
        let size_before = db_bytes(db.path());

        // The dry run says what would go and removes nothing.
        let dry = prune(&db, &prompts, cut, true).unwrap();
        assert!(dry.dry_run && dry.db_bytes_after.is_none());
        assert_eq!((dry.events, dry.app_commands, dry.prompt_files, dry.prompt_bytes, dry.capabilities), (400 + 50 + 10 + 30 * 3, 30, 4, 4000, 1));
        assert!(dry.event_bytes > 300_000, "{}", dry.event_bytes);
        // The two sessions' last messages (1 + 3 tasks) and the two tasks that have not ended.
        assert_eq!(dry.kept_tasks, 6);
        assert_eq!((events(&db, &old), events(&db, &old_commands[0])), (400, 3));
        assert!(prompts.join(format!("{old}.system.md")).is_file());

        let done = prune(&db, &prompts, cut, false).unwrap();
        assert_eq!((done.events, done.app_commands, done.prompt_files, done.capabilities), (dry.events, 30, 4, 1), "{done:?}");
        // Old events went; the rows and their answers stay.
        assert_eq!((events(&db, &old), events(&db, &first), events(&db, &before_crew)), (0, 0, 0));
        assert_eq!(db.with(|c| repo::get_task(c, &old)).unwrap().unwrap().final_text.as_deref(), Some("The poster is done."));
        // The sessions' last messages keep theirs, however old; so does what has not ended, and what is new.
        assert_eq!((events(&db, &last), events(&db, &coordinator), events(&db, &step), events(&db, &answer)), (40, 7, 8, 9));
        assert_eq!((events(&db, &running), events(&db, &limited), events(&db, &fresh), events(&db, &new_command)), (20, 5, 30, 3));
        // The old app commands are gone; the new one is there.
        for id in &old_commands {
            assert!(db.with(|c| repo::get_task(c, id)).unwrap().is_none());
        }
        assert!(db.with(|c| repo::get_task(c, &new_command)).unwrap().is_some());
        // The audit is as it was.
        assert_eq!(db.with(|c| repo::list_audit(c, None, None)).unwrap(), audit_before);
        assert_eq!(audit_before.len(), 20);
        // The newest five command lists stay, and the installed version though it is the oldest.
        let kept: Vec<String> = db.with(|c| repo::list_capabilities(c, CraftApp::VectorCraft)).unwrap().into_iter().map(|c| c.version).collect();
        assert_eq!(kept, ["0.6.0", "0.5.0", "0.4.0", "0.3.0", "0.2.0", "0.0.0"]);
        assert_eq!(db.with(|c| repo::list_capabilities(c, CraftApp::PhotoCraft)).unwrap().len(), 1);
        // Prompt files: only those of ended or lost tasks went.
        let mut left: Vec<String> = std::fs::read_dir(&prompts).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        left.sort();
        let mut expected = vec!["README".to_owned()];
        for id in [&fresh, &running] {
            expected.extend([format!("{id}.mcp.json"), format!("{id}.system.md")]);
        }
        expected.sort();
        assert_eq!(left, expected);

        // The file is smaller, and the report says by how much.
        let size_after = db_bytes(db.path());
        assert_eq!((done.db_bytes_before, done.db_bytes_after), (size_before, Some(size_after)));
        assert!(size_after + 200_000 < size_before, "{size_before} -> {size_after}");
        // Nothing is left to remove.
        let again = prune(&db, &prompts, cut, false).unwrap();
        assert!(again.is_empty(), "{again:?}");
    }

    #[test]
    fn the_settings_keep_everything_until_they_say_otherwise() {
        let now = 100 * DAY_MS;
        assert_eq!(Cut::of(&History::default(), now), None);
        assert_eq!(Cut::of(&History { keep_days: 0, keep_events_days: 30 }, now), Some(Cut { events_before: Some(70 * DAY_MS), tasks_before: None }));
        assert_eq!(Cut::of(&History { keep_days: 90, keep_events_days: 0 }, now), Some(Cut { events_before: None, tasks_before: Some(10 * DAY_MS) }));
        assert_eq!(Cut::days(7, now), Cut { events_before: Some(93 * DAY_MS), tasks_before: Some(93 * DAY_MS) });

        // Only events: app commands, prompt files and command lists are not looked at.
        let (tmp, db) = temp_db();
        let command = NewTask { kind: TaskKind::AppCommand, agent: None, ..task() };
        let id = db.with(|c| repo::insert_task(c, &command)).unwrap().id;
        db.transaction(|tx| {
            repo::set_task_state(tx, &id, TaskState::Done)?;
            repo::insert_event(tx, &id, "text", &json!({}))?;
            tx.execute("UPDATE tasks SET created_at = 0, finished_at = 0", [])?;
            tx.execute("UPDATE events SET ts = 0", [])?;
            Ok(())
        })
        .unwrap();
        let report = prune(&db, tmp.path(), Cut { events_before: Some(now_ms() - DAY_MS), tasks_before: None }, false).unwrap();
        assert_eq!((report.events, report.app_commands, report.prompt_files), (1, 0, 0));
        assert!(db.with(|c| repo::get_task(c, &id)).unwrap().is_some());
    }

    #[test]
    fn a_database_made_before_is_rebuilt_once() {
        // As a database of an earlier version: pages are not given back by themselves.
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("craftcrew.db");
        rusqlite::Connection::open(&path)
            .unwrap()
            .execute_batch("PRAGMA auto_vacuum = NONE; CREATE TABLE older (x); INSERT INTO older VALUES (1);")
            .unwrap();
        let db = Db::open(&path).unwrap();
        assert_eq!(db.with(|c| Ok(c.query_row("PRAGMA auto_vacuum", [], |r| r.get::<_, i64>(0))?)).unwrap(), 0);
        let old = old_task(&db, &task(), TaskState::Done, DAYS_40, 800);
        let before = db_bytes(db.path());
        let report = prune(&db, tmp.path(), Cut::days(30, now_ms()), false).unwrap();
        assert_eq!(report.events, 800);
        assert_eq!(events(&db, &old), 0);
        assert!(db_bytes(db.path()) + 300_000 < before, "{before} -> {}", db_bytes(db.path()));
        assert_eq!(db.with(|c| Ok(c.query_row("PRAGMA auto_vacuum", [], |r| r.get::<_, i64>(0))?)).unwrap(), 2);
        // The other table is untouched.
        assert_eq!(db.with(|c| Ok(c.query_row("SELECT COUNT(*) FROM older", [], |r| r.get::<_, i64>(0))?)).unwrap(), 1);
    }
}

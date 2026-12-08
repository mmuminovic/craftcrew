//! SQLite storage (`~/.craftcrew/craftcrew.db`): one history for the CLI, the daemon and the
//! desktop app.
//!
//! `Db` owns one connection behind a `Mutex`, so it can be shared between threads
//! (`Arc<Db>`). Several processes may open the same file: WAL lets readers and a writer work
//! side by side, `busy_timeout` makes a second writer wait instead of failing, and write
//! transactions start with `BEGIN IMMEDIATE` so they never fail half-way on a lock upgrade.
//! The typed queries are in [`crate::repo`].

use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use rusqlite::{Connection, ErrorCode, Transaction, TransactionBehavior, params};

/// How long a writer waits for another one before giving up.
const BUSY_TIMEOUT: Duration = Duration::from_secs(10);

/// Schema changes, numbered from 1 and applied in order. One that has shipped is never edited:
/// a change is a new migration.
const MIGRATIONS: &[(u32, &str)] = &[
    (1, include_str!("migrations/001_initial.sql")),
    (2, include_str!("migrations/002_releases.sql")),
    (3, include_str!("migrations/003_task_options.sql")),
    (4, include_str!("migrations/004_recipes.sql")),
    (5, include_str!("migrations/005_headless.sql")),
    (6, include_str!("migrations/006_folders.sql")),
    (7, include_str!("migrations/007_sessions.sql")),
    (8, include_str!("migrations/008_session_skills.sql")),
    (9, include_str!("migrations/009_fresh_start.sql")),
    (10, include_str!("migrations/010_session_mode.sql")),
    (11, include_str!("migrations/011_crew_roles.sql")),
    (12, include_str!("migrations/012_session_narrator.sql")),
    (13, include_str!("migrations/013_started_apps.sql")),
    (14, include_str!("migrations/014_task_effort.sql")),
    (15, include_str!("migrations/015_capabilities_source.sql")),
    (16, include_str!("migrations/016_command_reviews.sql")),
    (17, include_str!("migrations/017_phased_work.sql")),
    (18, include_str!("migrations/018_auto_phases.sql")),
    (19, include_str!("migrations/019_task_lane.sql")),
    (20, include_str!("migrations/020_session_settings.sql")),
    (21, include_str!("migrations/021_end_reason.sql")),
    (22, include_str!("migrations/022_approval_subject.sql")),
    (24, include_str!("migrations/024_audit_chain.sql")),
];

#[derive(Debug, thiserror::Error)]
pub enum DbError {
    #[error("cannot open the database {path}: {source}")]
    Open { path: PathBuf, source: rusqlite::Error },
    #[error("the database {path} cannot switch to WAL mode (got: {mode})")]
    Wal { path: PathBuf, mode: String },
    #[error("the database is version {found}, and this CraftCrew knows at most version {known}; update CraftCrew")]
    TooNew { found: u32, known: u32 },
    #[error("database error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("invalid JSON in the database: {0}")]
    Json(#[from] serde_json::Error),
    #[error("no task \"{0}\"")]
    TaskNotFound(String),
    #[error("\"{prefix}\" matches several tasks ({}); type more characters", .matches.join(", "))]
    AmbiguousTaskId { prefix: String, matches: Vec<String> },
    #[error("invalid task ID \"{0}\": only lowercase letters and digits are allowed")]
    InvalidTaskId(String),
    #[error("cannot find a free ID for the task")]
    NoFreeTaskId,
    #[error("no session \"{0}\"")]
    SessionNotFound(String),
    #[error("no project \"{0}\"")]
    ProjectNotFound(String),
}

/// Unix time in milliseconds, the way every table stores time.
pub fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

/// The CraftCrew database.
#[derive(Debug)]
pub struct Db {
    path: PathBuf,
    conn: Mutex<Connection>,
}

impl Db {
    /// Open (or create) the database at `path` and bring its schema up to date. The folder
    /// must exist (`Paths::ensure_home`).
    pub fn open(path: impl AsRef<Path>) -> Result<Self, DbError> {
        let path = path.as_ref().to_owned();
        let open_err = |source| DbError::Open { path: path.clone(), source };
        let conn = Connection::open(&path).map_err(open_err)?;
        conn.busy_timeout(BUSY_TIMEOUT).map_err(open_err)?;
        // A database made now gives freed pages back to the disk when asked
        // (`crate::retention`). It can only be chosen before the first table; one that exists
        // is left as it is.
        let empty: bool = conn.query_row("SELECT NOT EXISTS (SELECT 1 FROM sqlite_master)", [], |row| row.get(0)).map_err(open_err)?;
        if empty {
            conn.pragma_update(None, "auto_vacuum", "INCREMENTAL").map_err(open_err)?;
        }
        let mode = enable_wal(&conn).map_err(open_err)?;
        if !mode.eq_ignore_ascii_case("wal") {
            return Err(DbError::Wal { path, mode });
        }
        // Safe with WAL (a crash keeps the database consistent) and much faster than FULL.
        conn.pragma_update(None, "synchronous", "NORMAL").map_err(open_err)?;
        conn.pragma_update(None, "foreign_keys", "ON").map_err(open_err)?;
        let db = Self { path, conn: Mutex::new(conn) };
        db.migrate()?;
        Ok(db)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Run `f` with the connection, holding it for the duration. Repo functions take the
    /// connection, so `db.with(|c| repo::get_task(c, id))`.
    pub fn with<T>(&self, f: impl FnOnce(&Connection) -> Result<T, DbError>) -> Result<T, DbError> {
        // A panic on another thread cannot leave the connection half-way: SQLite rolls back
        // an unfinished transaction when it is dropped. So a poisoned lock is still usable.
        let conn = self.conn.lock().unwrap_or_else(PoisonError::into_inner);
        f(&conn)
    }

    /// Run `f` in one write transaction (`BEGIN IMMEDIATE`): committed if `f` succeeds,
    /// rolled back if it fails.
    pub fn transaction<T>(&self, f: impl FnOnce(&Transaction<'_>) -> Result<T, DbError>) -> Result<T, DbError> {
        let mut conn = self.conn.lock().unwrap_or_else(PoisonError::into_inner);
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let value = f(&tx)?;
        tx.commit()?;
        Ok(value)
    }

    /// Apply the migrations this database does not have yet; running it again does nothing.
    /// Safe when two processes open a new database at once: the check and the changes are
    /// one write transaction.
    pub fn migrate(&self) -> Result<(), DbError> {
        self.transaction(|tx| {
            tx.execute_batch("CREATE TABLE IF NOT EXISTS schema_migrations (version INTEGER PRIMARY KEY, applied_at INTEGER NOT NULL)")?;
            let current = schema_version(tx)?;
            let known = latest_version();
            if current > known {
                return Err(DbError::TooNew { found: current, known });
            }
            // Every migration this database has not run, in order: not only the ones past its
            // newest. Numbers are given out to work that is merged one branch at a time, so a
            // database that ran 24 can meet 21 afterwards.
            let applied: Vec<u32> =
                tx.prepare("SELECT version FROM schema_migrations")?.query_map([], |row| row.get(0))?.collect::<Result<_, _>>()?;
            for (version, sql) in not_applied(MIGRATIONS, &applied) {
                tx.execute_batch(sql)?;
                tx.execute("INSERT INTO schema_migrations (version, applied_at) VALUES (?1, ?2)", params![version, now_ms()])?;
            }
            Ok(())
        })
    }

    /// The newest migration applied.
    pub fn schema_version(&self) -> Result<u32, DbError> {
        self.with(schema_version)
    }
}

/// Switch to WAL; returns the journal mode SQLite reports. Switching a new file needs an
/// exclusive lock, and SQLite answers "busy" right away (without the busy handler) when
/// another connection is switching it at the same moment, so this waits and retries itself.
fn enable_wal(conn: &Connection) -> rusqlite::Result<String> {
    let start = Instant::now();
    loop {
        match conn.pragma_update_and_check(None, "journal_mode", "WAL", |row| row.get(0)) {
            Err(e) if e.sqlite_error_code() == Some(ErrorCode::DatabaseBusy) && start.elapsed() < BUSY_TIMEOUT => {
                std::thread::sleep(Duration::from_millis(5));
            }
            result => return result,
        }
    }
}

/// The migrations of `all` whose number is not in `applied`, in the order of `all`.
fn not_applied<'a>(all: &'a [(u32, &'a str)], applied: &[u32]) -> impl Iterator<Item = &'a (u32, &'a str)> {
    let applied = applied.to_vec();
    all.iter().filter(move |(version, _)| !applied.contains(version))
}

fn schema_version(conn: &Connection) -> Result<u32, DbError> {
    Ok(conn.query_row("SELECT COALESCE(MAX(version), 0) FROM schema_migrations", [], |row| row.get(0))?)
}

/// The newest migration this build knows.
pub fn latest_version() -> u32 {
    MIGRATIONS.iter().map(|(v, _)| *v).max().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_db() -> (tempfile::TempDir, Db) {
        let tmp = tempfile::tempdir().unwrap();
        let db = Db::open(tmp.path().join("craftcrew.db")).unwrap();
        (tmp, db)
    }

    #[test]
    fn migrations_are_numbered_from_one_without_gaps() {
        // Numbers given out to work that is merged one branch at a time: one of them may be
        // missing until its branch is in. Every other number is there, in order.
        const RESERVED: std::ops::RangeInclusive<u32> = 21..=25;
        let versions: Vec<u32> = MIGRATIONS.iter().map(|(v, _)| *v).collect();
        assert!(versions.windows(2).all(|w| w[0] < w[1]), "in order, none twice: {versions:?}");
        let last = versions.last().copied().unwrap_or(0);
        let missing: Vec<u32> = (1..=last).filter(|v| !versions.contains(v)).collect();
        assert!(missing.iter().all(|v| RESERVED.contains(v)), "missing: {missing:?}");
    }

    #[test]
    fn open_sets_pragmas_and_schema() {
        let (_tmp, db) = temp_db();
        assert_eq!(db.schema_version().unwrap(), latest_version());
        db.with(|c| {
            let mode: String = c.query_row("PRAGMA journal_mode", [], |r| r.get(0))?;
            assert_eq!(mode, "wal");
            let fk: i64 = c.query_row("PRAGMA foreign_keys", [], |r| r.get(0))?;
            assert_eq!(fk, 1);
            let timeout: i64 = c.query_row("PRAGMA busy_timeout", [], |r| r.get(0))?;
            assert_eq!(timeout, 10_000);
            // A new database gives freed pages back when asked (2: incremental).
            let auto_vacuum: i64 = c.query_row("PRAGMA auto_vacuum", [], |r| r.get(0))?;
            assert_eq!(auto_vacuum, 2);
            let mut tables: Vec<String> = c
                .prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name")?
                .query_map([], |r| r.get(0))?
                .collect::<Result<_, _>>()?;
            tables.sort();
            assert_eq!(
                tables,
                [
                    "approvals",
                    "apps",
                    "audit",
                    "audit_head",
                    "capabilities",
                    "command_reviews",
                    "events",
                    "phases",
                    "projects",
                    "recipe_runs",
                    "recipe_steps",
                    "releases",
                    "schema_migrations",
                    "sessions",
                    "started_apps",
                    "tasks",
                    "updates"
                ]
            );
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn the_columns_of_tasks() {
        let (_tmp, db) = temp_db();
        let columns: Vec<String> = db
            .with(|c| Ok(c.prepare("SELECT name FROM pragma_table_info('tasks')")?.query_map([], |r| r.get(0))?.collect::<Result<_, _>>()?))
            .unwrap();
        // Every column the repository reads, the newest last.
        let expected = crate::repo::TASK_COLUMNS.split(',').map(str::trim).collect::<Vec<_>>();
        for column in &expected {
            assert!(columns.iter().any(|c| c == column), "{column} missing: {columns:?}");
        }
        assert_eq!(
            columns.get(columns.len().saturating_sub(6)..),
            Some(&["lane", "intent", "phase", "template", "end_reason", "auto_continued"].map(String::from)[..]),
            "{columns:?}"
        );
    }

    #[test]
    fn sessions_from_before_the_narrator_read_without_one() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("craftcrew.db");
        {
            // A database as version 11 left it, with a session.
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch("CREATE TABLE schema_migrations (version INTEGER PRIMARY KEY, applied_at INTEGER NOT NULL)").unwrap();
            for (version, sql) in MIGRATIONS.iter().filter(|(v, _)| *v <= 11) {
                conn.execute_batch(sql).unwrap();
                conn.execute("INSERT INTO schema_migrations (version, applied_at) VALUES (?1, 0)", params![version]).unwrap();
            }
            conn.execute("INSERT INTO sessions (id, title, workdir, created_at, updated_at) VALUES ('old1', 'Old', '/w/sessions/old1', 1, 1)", [])
                .unwrap();
        }
        let db = Db::open(&path).unwrap();
        assert_eq!(db.schema_version().unwrap(), latest_version(), "every migration since 11 applied");
        let old = db.with(|c| crate::repo::get_session(c, "old1")).unwrap().unwrap();
        assert_eq!((old.title.as_str(), old.narrator), ("Old", None));
    }

    #[test]
    fn a_migration_merged_after_a_later_one_still_runs() {
        let all = [(1, "a"), (2, "b"), (4, "d"), (5, "e")];
        let left = |applied: &[u32]| not_applied(&all, applied).map(|(v, _)| *v).collect::<Vec<_>>();
        assert_eq!(left(&[]), [1, 2, 4, 5]);
        assert_eq!(left(&[1, 2]), [4, 5]);
        // The database ran 5 before 4 existed in its build.
        assert_eq!(left(&[1, 2, 5]), [4]);
        assert_eq!(left(&[1, 2, 4, 5]), [0u32; 0]);
    }

    #[test]
    fn approvals_from_before_the_tool_subject_keep_their_app_and_number() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("craftcrew.db");
        {
            // A database as version 20 left it: two requests, the newer one deleted since.
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch("CREATE TABLE schema_migrations (version INTEGER PRIMARY KEY, applied_at INTEGER NOT NULL)").unwrap();
            for (version, sql) in MIGRATIONS.iter().filter(|(v, _)| *v <= 20) {
                conn.execute_batch(sql).unwrap();
                conn.execute("INSERT INTO schema_migrations (version, applied_at) VALUES (?1, 0)", params![version]).unwrap();
            }
            conn.execute("INSERT INTO tasks (id, kind, apps_json, permission, prompt, state, created_at) VALUES ('t1', 'agent', '[]', 'standard', 'p', 'done', 1)", [])
                .unwrap();
            for action in ["app.quit", "file.close"] {
                conn.execute(
                    "INSERT INTO approvals (task_id, app, action, params_json, reason, decision, created_at, decided_at) VALUES ('t1', 'photocraft', ?1, '{\"save\":false}', 'why', 'approved', 5, 6)",
                    params![action],
                )
                .unwrap();
            }
            conn.execute("DELETE FROM approvals WHERE id = 2", []).unwrap();
        }
        let db = Db::open(&path).unwrap();
        assert_eq!(db.schema_version().unwrap(), latest_version());
        db.with(|c| {
            let old = crate::repo::get_approval(c, 1)?.unwrap();
            assert_eq!(old.subject, craftcrew_proto::subject::Subject::App(craftcrew_proto::CraftApp::PhotoCraft));
            assert_eq!(
                (old.action.as_str(), old.params.clone(), old.reason.as_deref()),
                ("app.quit", serde_json::json!({"save": false}), Some("why"))
            );
            assert_eq!((old.decision, old.created_at, old.decided_at), (Some(craftcrew_proto::ApprovalDecision::Approved), 5, Some(6)));
            // A hub tool's request: no app, and a number never given before.
            let new = crate::repo::insert_approval(
                c,
                &crate::repo::NewApproval {
                    task_id: "t1".into(),
                    subject: craftcrew_proto::subject::Subject::tool("media_run"),
                    action: "cut.overwrite".into(),
                    params: serde_json::json!({}),
                    reason: None,
                },
            )?;
            assert_eq!((new.id, new.subject.tool_name()), (3, Some("media_run")));
            // Exactly one of the two is stored.
            for (app, tool) in [("NULL", "NULL"), ("'photocraft'", "'media_run'")] {
                let both = c.execute(
                    &format!(
                        "INSERT INTO approvals (task_id, app, tool, action, params_json, created_at) VALUES ('t1', {app}, {tool}, 'a', '{{}}', 1)"
                    ),
                    [],
                );
                assert!(both.is_err(), "{app} {tool}");
            }
            let indexes: Vec<String> = c
                .prepare("SELECT name FROM sqlite_master WHERE type = 'index' AND tbl_name = 'approvals' AND name LIKE 'approvals_%' ORDER BY name")?
                .query_map([], |r| r.get(0))?
                .collect::<Result<_, _>>()?;
            assert_eq!(indexes, ["approvals_by_task", "approvals_pending"]);
            // Approvals still go with their task.
            c.execute("DELETE FROM tasks WHERE id = 't1'", [])?;
            assert_eq!(crate::repo::get_approval(c, 1)?, None);
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn migrations_are_idempotent() {
        let (tmp, db) = temp_db();
        db.migrate().unwrap();
        db.migrate().unwrap();
        drop(db);
        let db = Db::open(tmp.path().join("craftcrew.db")).unwrap();
        db.migrate().unwrap();
        assert_eq!(db.schema_version().unwrap(), latest_version());
        let rows: i64 = db.with(|c| Ok(c.query_row("SELECT COUNT(*) FROM schema_migrations", [], |r| r.get(0))?)).unwrap();
        assert_eq!(rows, MIGRATIONS.len() as i64);
    }

    #[test]
    fn many_connections_open_a_new_database_at_once() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("craftcrew.db");
        let handles: Vec<_> = (0..8)
            .map(|_| {
                let path = path.clone();
                std::thread::spawn(move || Db::open(&path).map(|db| db.schema_version().unwrap()))
            })
            .collect();
        for h in handles {
            assert_eq!(h.join().unwrap().unwrap(), latest_version());
        }
    }

    #[test]
    fn newer_database_is_refused() {
        let (tmp, db) = temp_db();
        db.with(|c| Ok(c.execute("INSERT INTO schema_migrations (version, applied_at) VALUES (999, 0)", [])?)).unwrap();
        drop(db);
        let e = Db::open(tmp.path().join("craftcrew.db")).unwrap_err();
        assert!(matches!(e, DbError::TooNew { found: 999, .. }), "{e:?}");
        assert!(e.to_string().contains("update CraftCrew"));
    }

    #[test]
    fn failed_transaction_rolls_back() {
        let (_tmp, db) = temp_db();
        let r: Result<(), DbError> = db.transaction(|tx| {
            tx.execute("INSERT INTO audit (ts, action, details_json) VALUES (1, 'x', '{}')", [])?;
            Err(DbError::TaskNotFound("missing".into()))
        });
        assert!(r.is_err());
        let n: i64 = db.with(|c| Ok(c.query_row("SELECT COUNT(*) FROM audit", [], |r| r.get(0))?)).unwrap();
        assert_eq!(n, 0);
    }

    #[test]
    fn now_is_unix_milliseconds() {
        let now = now_ms();
        assert!(now > 1_700_000_000_000 && now < 10_000_000_000_000, "{now}");
    }
}

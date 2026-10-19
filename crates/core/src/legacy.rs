//! Moving data from before CraftCrew was renamed (it was called Orkestar, in Serbian): once, the
//! first time CraftCrew finds its folders missing and the old ones there.
//!
//! - `~/.orkestar` → `~/.craftcrew`; inside it `stare-verzije/` → `old-versions/` and
//!   `orkestar.db` → `craftcrew.db`; the old daemon's socket and lock go.
//! - `~/Orkestar` → `~/CraftCrew`; inside it `zadaci/` → `tasks/`, `razmena/` → `exchange/`,
//!   `snimci/` → `screenshots/` (also in every task folder).
//! - In the database every path is rewritten to the new places (the audit log is append-only and
//!   keeps the old ones).
//!
//! Nothing is moved while an old daemon still answers on its socket: it has the database open.

use std::path::{Path, PathBuf};

use rusqlite::Connection;

/// The old and new places of one migration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Legacy {
    pub old_home: PathBuf,
    pub new_home: PathBuf,
    pub old_workspace: PathBuf,
    pub new_workspace: PathBuf,
}

impl Legacy {
    /// The default places under `user_home`.
    pub fn under(user_home: &Path) -> Self {
        Self {
            old_home: user_home.join(".orkestar"),
            new_home: user_home.join(".craftcrew"),
            old_workspace: user_home.join("Orkestar"),
            new_workspace: user_home.join("CraftCrew"),
        }
    }

    /// Something to move: an old folder whose new one does not exist yet.
    pub fn pending(&self) -> bool {
        (self.old_home.is_dir() && !self.new_home.exists()) || (self.old_workspace.is_dir() && !self.new_workspace.exists())
    }

    /// Move what is pending; returns what was done, for the log.
    pub fn migrate(&self) -> Result<Vec<String>, String> {
        if !self.pending() {
            return Ok(Vec::new());
        }
        // Orkestar ran on macOS only, so only a Unix socket can say it still runs.
        #[cfg(unix)]
        if std::os::unix::net::UnixStream::connect(self.old_home.join("ork.sock")).is_ok() {
            return Err(format!(
                "the old Orkestar daemon is still running ({}); stop it with `ork daemon --stop`, then start CraftCrew again so it can move your data",
                self.old_home.join("ork.sock").display()
            ));
        }
        let mut done = Vec::new();
        let home_moved = self.old_home.is_dir() && !self.new_home.exists();
        if home_moved {
            rename(&self.old_home, &self.new_home)?;
            for stale in ["ork.sock", "ork.lock"] {
                let _ = std::fs::remove_file(self.new_home.join(stale));
            }
            rename_if(&self.new_home.join("stare-verzije"), &self.new_home.join("old-versions"))?;
            for suffix in ["", "-wal", "-shm"] {
                rename_if(&self.new_home.join(format!("orkestar.db{suffix}")), &self.new_home.join(format!("craftcrew.db{suffix}")))?;
            }
            done.push(format!("{} → {}", self.old_home.display(), self.new_home.display()));
        }
        if self.old_workspace.is_dir() && !self.new_workspace.exists() {
            rename(&self.old_workspace, &self.new_workspace)?;
            for (old, new) in [("zadaci", "tasks"), ("razmena", "exchange"), ("snimci", "screenshots")] {
                rename_if(&self.new_workspace.join(old), &self.new_workspace.join(new))?;
            }
            if let Ok(tasks) = std::fs::read_dir(self.new_workspace.join("tasks")) {
                for task in tasks.filter_map(Result::ok) {
                    rename_if(&task.path().join("snimci"), &task.path().join("screenshots"))?;
                }
            }
            done.push(format!("{} → {}", self.old_workspace.display(), self.new_workspace.display()));
        }
        let db = self.new_home.join("craftcrew.db");
        if db.is_file() {
            let changed = self.rewrite_paths(&db)?;
            done.push(format!("{changed} paths rewritten in {}", db.display()));
        }
        Ok(done)
    }

    /// Old path prefixes → new ones, the longest first.
    fn replacements(&self) -> Vec<(String, String)> {
        let (ow, nw) = (self.old_workspace.display().to_string(), self.new_workspace.display().to_string());
        let (oh, nh) = (self.old_home.display().to_string(), self.new_home.display().to_string());
        vec![
            (format!("{ow}/zadaci"), format!("{nw}/tasks")),
            (format!("{ow}/razmena"), format!("{nw}/exchange")),
            (format!("{ow}/snimci"), format!("{nw}/screenshots")),
            (ow, nw.clone()),
            (format!("%{nw}/tasks/%/snimci/%"), String::new()),
            (format!("{oh}/stare-verzije"), format!("{nh}/old-versions")),
            (format!("{oh}/orkestar.db"), format!("{nh}/craftcrew.db")),
            (oh, nh),
        ]
    }

    /// Every text column of every table but the audit log: old paths → new.
    fn rewrite_paths(&self, db: &Path) -> Result<usize, String> {
        let err = |e: rusqlite::Error| format!("{}: {e}", db.display());
        let conn = Connection::open(db).map_err(err)?;
        let tables: Vec<String> = conn
            .prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' AND name != 'audit'")
            .map_err(err)?
            .query_map([], |r| r.get(0))
            .map_err(err)?
            .collect::<Result<_, _>>()
            .map_err(err)?;
        let mut changed = 0;
        for table in tables {
            let columns: Vec<(String, String)> = conn
                .prepare(&format!("SELECT name, type FROM pragma_table_info('{table}')"))
                .map_err(err)?
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
                .map_err(err)?
                .collect::<Result<_, _>>()
                .map_err(err)?;
            for (column, _) in columns.iter().filter(|(_, kind)| kind.eq_ignore_ascii_case("TEXT")) {
                for (old, new) in self.replacements() {
                    // The screenshots folder inside a task folder, already moved to `tasks/`.
                    if new.is_empty() {
                        let sql = format!(
                            "UPDATE \"{table}\" SET \"{column}\" = REPLACE(\"{column}\", '/snimci/', '/screenshots/') WHERE \"{column}\" LIKE ?1"
                        );
                        changed += conn.execute(&sql, [&old]).map_err(err)?;
                        continue;
                    }
                    let sql = format!("UPDATE \"{table}\" SET \"{column}\" = REPLACE(\"{column}\", ?1, ?2) WHERE instr(\"{column}\", ?1) > 0");
                    changed += conn.execute(&sql, [&old, &new]).map_err(err)?;
                }
            }
        }
        Ok(changed)
    }
}

fn rename(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::rename(from, to).map_err(|e| format!("{} → {}: {e}", from.display(), to.display()))
}

fn rename_if(from: &Path, to: &Path) -> Result<(), String> {
    if from.exists() && !to.exists() { rename(from, to) } else { Ok(()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_folders_and_paths_move() {
        let dir = tempfile::tempdir().unwrap();
        let user = dir.path();
        let l = Legacy::under(user);
        let task = user.join("Orkestar/zadaci/abc123");
        std::fs::create_dir_all(task.join("snimci")).unwrap();
        std::fs::write(task.join("snimci/01-vectorcraft.png"), "png").unwrap();
        std::fs::create_dir_all(user.join("Orkestar/razmena")).unwrap();
        std::fs::create_dir_all(user.join(".orkestar/stare-verzije")).unwrap();
        std::fs::write(user.join(".orkestar/config.toml"), "max_turns = 80\n").unwrap();
        {
            let db = crate::db::Db::open(user.join(".orkestar/orkestar.db")).unwrap();
            let ws = user.join("Orkestar").display().to_string();
            db.with(|c| {
                c.execute_batch(&format!(
                    "CREATE TABLE notes (id INTEGER PRIMARY KEY, path TEXT, n INTEGER);
                     INSERT INTO notes (path, n) VALUES ('{ws}/zadaci/abc123/snimci/01-vectorcraft.png', 1), ('{ws}/razmena/logo.svg', 2), ('nothing here', 3);"
                ))
                .map_err(crate::db::DbError::from)
            })
            .unwrap();
        }
        assert!(l.pending());
        let done = l.migrate().unwrap();
        assert_eq!(done.len(), 3, "{done:?}");
        assert!(!l.pending());
        assert!(user.join(".craftcrew/config.toml").is_file() && user.join(".craftcrew/old-versions").is_dir());
        assert!(user.join(".craftcrew/craftcrew.db").is_file() && !user.join(".orkestar").exists());
        assert!(user.join("CraftCrew/tasks/abc123/screenshots/01-vectorcraft.png").is_file());
        assert!(user.join("CraftCrew/exchange").is_dir() && !user.join("Orkestar").exists());
        let conn = Connection::open(user.join(".craftcrew/craftcrew.db")).unwrap();
        let paths: Vec<String> =
            conn.prepare("SELECT path FROM notes ORDER BY n").unwrap().query_map([], |r| r.get(0)).unwrap().collect::<Result<_, _>>().unwrap();
        let ws = user.join("CraftCrew").display().to_string();
        assert_eq!(paths, [format!("{ws}/tasks/abc123/screenshots/01-vectorcraft.png"), format!("{ws}/exchange/logo.svg"), "nothing here".into()]);
        // Once only: nothing more to do.
        assert_eq!(l.migrate().unwrap(), Vec::<String>::new());
    }

    #[test]
    fn nothing_to_move_and_new_folders_win() {
        let dir = tempfile::tempdir().unwrap();
        let l = Legacy::under(dir.path());
        assert!(!l.pending());
        std::fs::create_dir_all(dir.path().join(".orkestar")).unwrap();
        std::fs::create_dir_all(dir.path().join(".craftcrew")).unwrap();
        assert!(!l.pending(), "CraftCrew's own folder is never replaced");
        assert!(l.migrate().unwrap().is_empty());
        assert!(dir.path().join(".orkestar").is_dir());
    }

    #[test]
    fn not_while_the_old_daemon_runs() {
        let dir = tempfile::tempdir().unwrap();
        let l = Legacy::under(dir.path());
        std::fs::create_dir_all(&l.old_home).unwrap();
        let _listener = std::os::unix::net::UnixListener::bind(l.old_home.join("ork.sock")).unwrap();
        let e = l.migrate().unwrap_err();
        assert!(e.contains("ork daemon --stop"), "{e}");
        assert!(l.old_home.is_dir() && !l.new_home.exists());
    }
}

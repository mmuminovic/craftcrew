//! Where CraftCrew keeps things.
//!
//! - `~/.craftcrew/` (`CRAFTCREW_HOME`): internal data, private to the user (0700).
//! - `~/CraftCrew/` (`CRAFTCREW_WORKSPACE`): what the user is meant to see: task results,
//!   files moved between apps, screenshots.
//!
//! Folders are created when first needed, never up front.

use std::ffi::OsString;
use std::fs::DirBuilder;
use std::path::{Path, PathBuf};

/// Overrides `~/.craftcrew` (tests, a second profile).
pub const HOME_ENV: &str = "CRAFTCREW_HOME";
/// Overrides `~/CraftCrew`.
pub const WORKSPACE_ENV: &str = "CRAFTCREW_WORKSPACE";

#[derive(Debug, thiserror::Error)]
pub enum PathsError {
    #[error("cannot find the home folder: HOME is not set (set {HOME_ENV} and {WORKSPACE_ENV})")]
    NoHome,
    #[error("cannot find the current folder for the relative path {path}: {source}")]
    Relative { path: PathBuf, source: std::io::Error },
    #[error("cannot create the folder {path}: {source}")]
    CreateDir { path: PathBuf, source: std::io::Error },
    #[error("moving the data from Orkestar to CraftCrew: {0}")]
    Legacy(String),
}

/// Folders inside `~/.craftcrew` and `~/CraftCrew`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dir {
    /// `~/.craftcrew/bin/`: official `<app>-cli` binaries.
    Bin,
    /// `~/.craftcrew/apps/`: portable installs (Linux, Windows): `<app>/<version>/`, `<app>/current`.
    Apps,
    /// `~/.craftcrew/src/`: the clones apps are built from (`<app>/`, `apps.<app>.source = "git"`).
    Src,
    /// `~/.craftcrew/tokens/`: control channel tokens (0700).
    Tokens,
    /// `~/.craftcrew/old-versions/`: previous `.app` versions, for rolling back.
    OldVersions,
    /// `~/.craftcrew/cache/`: downloads and release metadata.
    Cache,
    /// `~/.craftcrew/logs/`.
    Logs,
    /// `~/.craftcrew/prompts/`.
    Prompts,
    /// `~/.craftcrew/recipes/`: the user's recipes (`*.toml`); one named like a built-in replaces it.
    Recipes,
    /// `~/.craftcrew/skills/`: the user's skills (`<name>/SKILL.md`); one named like a built-in replaces it.
    Skills,
    /// `~/.craftcrew/templates/`: the user's prompt templates (`*.md`); one with a built-in's id replaces it.
    Templates,
    /// `~/CraftCrew/tasks/`: one working folder per task.
    Tasks,
    /// `~/CraftCrew/exchange/`: files moved from one app to another.
    Exchange,
    /// `~/CraftCrew/sessions/`: one folder per session, shared by all of its messages.
    Sessions,
    /// `~/CraftCrew/screenshots/`: screenshots.
    Screenshots,
}

impl Dir {
    pub const HOME: &[Dir] = &[
        Dir::Bin,
        Dir::Apps,
        Dir::Src,
        Dir::Tokens,
        Dir::OldVersions,
        Dir::Cache,
        Dir::Logs,
        Dir::Prompts,
        Dir::Recipes,
        Dir::Skills,
        Dir::Templates,
    ];
    pub const WORKSPACE: &[Dir] = &[Dir::Tasks, Dir::Exchange, Dir::Sessions, Dir::Screenshots];

    /// Folder name on disk.
    pub const fn name(self) -> &'static str {
        match self {
            Dir::Bin => "bin",
            Dir::Apps => "apps",
            Dir::Src => "src",
            Dir::Tokens => "tokens",
            Dir::OldVersions => "old-versions",
            Dir::Cache => "cache",
            Dir::Logs => "logs",
            Dir::Prompts => "prompts",
            Dir::Recipes => "recipes",
            Dir::Skills => "skills",
            Dir::Templates => "templates",
            Dir::Tasks => "tasks",
            Dir::Exchange => "exchange",
            Dir::Sessions => "sessions",
            Dir::Screenshots => "screenshots",
        }
    }

    const fn in_workspace(self) -> bool {
        matches!(self, Dir::Tasks | Dir::Exchange | Dir::Sessions | Dir::Screenshots)
    }

    const fn private(self) -> bool {
        matches!(self, Dir::Tokens)
    }
}

/// `$CRAFTCREW_HOME`, or `~/.craftcrew`.
pub fn craftcrew_home() -> Result<PathBuf, PathsError> {
    resolve(std::env::var_os(HOME_ENV), home_var(), ".craftcrew")
}

/// `$CRAFTCREW_WORKSPACE`, or `~/CraftCrew`.
pub fn workspace_dir() -> Result<PathBuf, PathsError> {
    resolve(std::env::var_os(WORKSPACE_ENV), home_var(), "CraftCrew")
}

/// The override if it is set and not empty, else `<user home>/<default_name>`; always absolute.
fn resolve(overridden: Option<OsString>, user_home: Option<OsString>, default_name: &str) -> Result<PathBuf, PathsError> {
    let path = match overridden.filter(|v| !v.is_empty()) {
        Some(p) => PathBuf::from(p),
        None => PathBuf::from(user_home.filter(|v| !v.is_empty()).ok_or(PathsError::NoHome)?).join(default_name),
    };
    std::path::absolute(&path).map_err(|source| PathsError::Relative { path, source })
}

/// `~` and `~/…` in a configured path, relative to `user_home`; other paths unchanged.
pub fn expand_tilde(path: &Path, user_home: &Path) -> PathBuf {
    match path.strip_prefix("~") {
        Ok(rest) => user_home.join(rest),
        Err(_) => path.to_owned(),
    }
}

/// The user's home folder: `$HOME` on Unix, `%USERPROFILE%` on Windows (`std::env::home_dir`).
pub fn user_home() -> Result<PathBuf, PathsError> {
    home_var().filter(|v| !v.is_empty()).map(PathBuf::from).ok_or(PathsError::NoHome)
}

fn home_var() -> Option<OsString> {
    #[cfg(unix)]
    {
        std::env::var_os("HOME")
    }
    #[cfg(windows)]
    {
        std::env::home_dir().map(PathBuf::into_os_string)
    }
}

/// The two CraftCrew roots and everything inside them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paths {
    home: PathBuf,
    workspace: PathBuf,
}

impl Paths {
    /// From `CRAFTCREW_HOME` / `CRAFTCREW_WORKSPACE`, falling back to `~/.craftcrew` / `~/CraftCrew`.
    /// The first time, data from before the rename (`~/.orkestar`, `~/Orkestar`) is moved to the
    /// default places ([`crate::legacy`]); never with overrides.
    pub fn from_env() -> Result<Self, PathsError> {
        let overridden = |name: &str| std::env::var_os(name).is_some_and(|v| !v.is_empty());
        if !overridden(HOME_ENV) && !overridden(WORKSPACE_ENV) {
            let legacy = crate::legacy::Legacy::under(&user_home()?);
            for done in legacy.migrate().map_err(PathsError::Legacy)? {
                log::info!("moved from Orkestar: {done}");
            }
        }
        Ok(Self { home: craftcrew_home()?, workspace: workspace_dir()? })
    }

    pub fn new(home: impl Into<PathBuf>, workspace: impl Into<PathBuf>) -> Self {
        Self { home: home.into(), workspace: workspace.into() }
    }

    /// `~/.craftcrew`.
    pub fn home(&self) -> &Path {
        &self.home
    }

    /// `~/CraftCrew`.
    pub fn workspace(&self) -> &Path {
        &self.workspace
    }

    /// `~/.craftcrew/config.toml`.
    pub fn config_file(&self) -> PathBuf {
        self.home.join("config.toml")
    }

    /// `~/.craftcrew/craftcrew.db`.
    pub fn db_file(&self) -> PathBuf {
        self.home.join("craftcrew.db")
    }

    /// `~/.craftcrew/craftcrew.sock`.
    pub fn socket(&self) -> PathBuf {
        self.home.join("craftcrew.sock")
    }

    /// Path of `dir`, without creating it.
    pub fn dir(&self, dir: Dir) -> PathBuf {
        if dir.in_workspace() { self.workspace.join(dir.name()) } else { self.home.join(dir.name()) }
    }

    /// Create `~/.craftcrew` if needed and make it private (0700).
    pub fn ensure_home(&self) -> Result<&Path, PathsError> {
        create_dir(&self.home, true)?;
        Ok(&self.home)
    }

    /// Create `~/CraftCrew` with `tasks/`, `exchange/` and `screenshots/` if needed.
    pub fn ensure_workspace(&self) -> Result<&Path, PathsError> {
        create_dir(&self.workspace, false)?;
        for dir in Dir::WORKSPACE {
            create_dir(&self.dir(*dir), false)?;
        }
        Ok(&self.workspace)
    }

    /// Path of `dir`, created (with its root) if needed.
    pub fn ensure(&self, dir: Dir) -> Result<PathBuf, PathsError> {
        if dir.in_workspace() {
            self.ensure_workspace()?;
        } else {
            self.ensure_home()?;
        }
        let path = self.dir(dir);
        create_dir(&path, dir.private())?;
        Ok(path)
    }
}

/// `mkdir -p`; a private folder is (re)set to 0700 even if it already existed.
fn create_dir(path: &Path, private: bool) -> Result<(), PathsError> {
    let err = |source| PathsError::CreateDir { path: path.to_owned(), source };
    let mut builder = DirBuilder::new();
    builder.recursive(true);
    // On Windows the folders under %USERPROFILE% are the user's own already; no ACL is set.
    #[cfg(unix)]
    if private {
        use std::os::unix::fs::DirBuilderExt as _;
        builder.mode(0o700);
    }
    builder.create(path).map_err(err)?;
    #[cfg(unix)]
    if private {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700)).map_err(err)?;
    }
    #[cfg(windows)]
    let _ = private;
    Ok(())
}

// Folder modes are a Unix thing.
#[cfg(unix)]
#[cfg(test)]
mod tests {
    use std::fs::{self, Permissions};
    use std::os::unix::fs::PermissionsExt as _;

    use super::*;

    fn os(s: &str) -> Option<OsString> {
        Some(s.into())
    }

    #[test]
    fn env_override_wins_over_home() {
        assert_eq!(resolve(os("/tmp/craftcrew-home"), os("/Users/x"), ".craftcrew").unwrap(), Path::new("/tmp/craftcrew-home"));
        assert_eq!(resolve(None, os("/Users/x"), ".craftcrew").unwrap(), Path::new("/Users/x/.craftcrew"));
        assert_eq!(resolve(os(""), os("/Users/x"), "CraftCrew").unwrap(), Path::new("/Users/x/CraftCrew"));
    }

    #[test]
    fn relative_override_becomes_absolute() {
        let p = resolve(os("rel/home"), None, ".craftcrew").unwrap();
        assert!(p.is_absolute() && p.ends_with("rel/home"), "{p:?}");
    }

    #[test]
    fn missing_home_is_an_error() {
        let e = resolve(None, None, ".craftcrew").unwrap_err();
        assert!(matches!(e, PathsError::NoHome));
        assert!(e.to_string().contains("CRAFTCREW_HOME"));
        assert!(matches!(resolve(None, os(""), "CraftCrew"), Err(PathsError::NoHome)));
    }

    #[test]
    fn tilde_expansion() {
        let home = Path::new("/Users/x");
        assert_eq!(expand_tilde(Path::new("~"), home), Path::new("/Users/x"));
        assert_eq!(expand_tilde(Path::new("~/Applications"), home), Path::new("/Users/x/Applications"));
        assert_eq!(expand_tilde(Path::new("/Applications"), home), Path::new("/Applications"));
        assert_eq!(expand_tilde(Path::new("~other/x"), home), Path::new("~other/x"));
    }

    #[test]
    fn layout() {
        let p = Paths::new("/h", "/w");
        assert_eq!(p.config_file(), Path::new("/h/config.toml"));
        assert_eq!(p.db_file(), Path::new("/h/craftcrew.db"));
        assert_eq!(p.socket(), Path::new("/h/craftcrew.sock"));
        let home: Vec<PathBuf> = Dir::HOME.iter().map(|d| p.dir(*d)).collect();
        let expected = ["bin", "apps", "src", "tokens", "old-versions", "cache", "logs", "prompts", "recipes", "skills", "templates"]
            .map(|n| Path::new("/h").join(n));
        assert_eq!(home, expected);
        let ws: Vec<PathBuf> = Dir::WORKSPACE.iter().map(|d| p.dir(*d)).collect();
        assert_eq!(ws, ["tasks", "exchange", "sessions", "screenshots"].map(|n| Path::new("/w").join(n)));
    }

    #[test]
    fn folders_are_created_on_demand() {
        let tmp = tempfile::tempdir().unwrap();
        let p = Paths::new(tmp.path().join("home"), tmp.path().join("ws"));
        assert!(!p.home().exists() && !p.workspace().exists());

        let tokens = p.ensure(Dir::Tokens).unwrap();
        let mode = |path: &Path| fs::metadata(path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(p.home()), 0o700);
        assert_eq!(mode(&tokens), 0o700);
        assert!(!p.dir(Dir::Logs).exists(), "only the requested folder is made");
        assert!(!p.workspace().exists());

        p.ensure_workspace().unwrap();
        for d in Dir::WORKSPACE {
            assert!(p.dir(*d).is_dir(), "{d:?}");
        }
    }

    #[test]
    fn existing_home_is_made_private() {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path().join("home");
        fs::create_dir(&home).unwrap();
        fs::set_permissions(&home, Permissions::from_mode(0o755)).unwrap();
        Paths::new(&home, tmp.path().join("ws")).ensure_home().unwrap();
        assert_eq!(fs::metadata(&home).unwrap().permissions().mode() & 0o777, 0o700);
    }
}

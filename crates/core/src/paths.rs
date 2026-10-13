//! Where Orkestar keeps things.
//!
//! - `~/.orkestar/` (`ORKESTAR_HOME`): internal data, private to the user (0700).
//! - `~/Orkestar/` (`ORKESTAR_WORKSPACE`): what the user is meant to see: task results,
//!   files moved between apps, screenshots.
//!
//! Folders are created when first needed, never up front.

use std::ffi::OsString;
use std::fs::{self, DirBuilder, Permissions};
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::{Path, PathBuf};

/// Overrides `~/.orkestar` (tests, a second profile).
pub const HOME_ENV: &str = "ORKESTAR_HOME";
/// Overrides `~/Orkestar`.
pub const WORKSPACE_ENV: &str = "ORKESTAR_WORKSPACE";

#[derive(Debug, thiserror::Error)]
pub enum PathsError {
    #[error("ne znam gde je početni folder: HOME nije postavljen (postavi {HOME_ENV} i {WORKSPACE_ENV})")]
    NoHome,
    #[error("ne znam gde je trenutni folder za relativnu putanju {path}: {source}")]
    Relative { path: PathBuf, source: std::io::Error },
    #[error("ne mogu da napravim folder {path}: {source}")]
    CreateDir { path: PathBuf, source: std::io::Error },
}

/// Folders inside `~/.orkestar` and `~/Orkestar`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dir {
    /// `~/.orkestar/bin/`: official `<app>-cli` binaries.
    Bin,
    /// `~/.orkestar/tokens/`: control channel tokens (0700).
    Tokens,
    /// `~/.orkestar/stare-verzije/`: previous `.app` versions, for rolling back.
    OldVersions,
    /// `~/.orkestar/cache/`: downloads and release metadata.
    Cache,
    /// `~/.orkestar/logs/`.
    Logs,
    /// `~/.orkestar/prompts/`.
    Prompts,
    /// `~/.orkestar/recipes/`: the user's recipes (`*.toml`); one named like a built-in replaces it.
    Recipes,
    /// `~/Orkestar/zadaci/`: one working folder per task.
    Tasks,
    /// `~/Orkestar/razmena/`: files moved from one app to another.
    Exchange,
    /// `~/Orkestar/snimci/`: screenshots.
    Screenshots,
}

impl Dir {
    pub const HOME: &[Dir] = &[Dir::Bin, Dir::Tokens, Dir::OldVersions, Dir::Cache, Dir::Logs, Dir::Prompts, Dir::Recipes];
    pub const WORKSPACE: &[Dir] = &[Dir::Tasks, Dir::Exchange, Dir::Screenshots];

    /// Folder name on disk.
    pub const fn name(self) -> &'static str {
        match self {
            Dir::Bin => "bin",
            Dir::Tokens => "tokens",
            Dir::OldVersions => "stare-verzije",
            Dir::Cache => "cache",
            Dir::Logs => "logs",
            Dir::Prompts => "prompts",
            Dir::Recipes => "recipes",
            Dir::Tasks => "zadaci",
            Dir::Exchange => "razmena",
            Dir::Screenshots => "snimci",
        }
    }

    const fn in_workspace(self) -> bool {
        matches!(self, Dir::Tasks | Dir::Exchange | Dir::Screenshots)
    }

    const fn private(self) -> bool {
        matches!(self, Dir::Tokens)
    }
}

/// `$ORKESTAR_HOME`, or `~/.orkestar`.
pub fn orkestar_home() -> Result<PathBuf, PathsError> {
    resolve(std::env::var_os(HOME_ENV), std::env::var_os("HOME"), ".orkestar")
}

/// `$ORKESTAR_WORKSPACE`, or `~/Orkestar`.
pub fn workspace_dir() -> Result<PathBuf, PathsError> {
    resolve(std::env::var_os(WORKSPACE_ENV), std::env::var_os("HOME"), "Orkestar")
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

/// The user's home folder (`$HOME`).
pub fn user_home() -> Result<PathBuf, PathsError> {
    std::env::var_os("HOME").filter(|v| !v.is_empty()).map(PathBuf::from).ok_or(PathsError::NoHome)
}

/// The two Orkestar roots and everything inside them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paths {
    home: PathBuf,
    workspace: PathBuf,
}

impl Paths {
    /// From `ORKESTAR_HOME` / `ORKESTAR_WORKSPACE`, falling back to `~/.orkestar` / `~/Orkestar`.
    pub fn from_env() -> Result<Self, PathsError> {
        Ok(Self { home: orkestar_home()?, workspace: workspace_dir()? })
    }

    pub fn new(home: impl Into<PathBuf>, workspace: impl Into<PathBuf>) -> Self {
        Self { home: home.into(), workspace: workspace.into() }
    }

    /// `~/.orkestar`.
    pub fn home(&self) -> &Path {
        &self.home
    }

    /// `~/Orkestar`.
    pub fn workspace(&self) -> &Path {
        &self.workspace
    }

    /// `~/.orkestar/config.toml`.
    pub fn config_file(&self) -> PathBuf {
        self.home.join("config.toml")
    }

    /// `~/.orkestar/orkestar.db`.
    pub fn db_file(&self) -> PathBuf {
        self.home.join("orkestar.db")
    }

    /// `~/.orkestar/ork.sock`.
    pub fn socket(&self) -> PathBuf {
        self.home.join("ork.sock")
    }

    /// Path of `dir`, without creating it.
    pub fn dir(&self, dir: Dir) -> PathBuf {
        if dir.in_workspace() { self.workspace.join(dir.name()) } else { self.home.join(dir.name()) }
    }

    /// Create `~/.orkestar` if needed and make it private (0700).
    pub fn ensure_home(&self) -> Result<&Path, PathsError> {
        create_dir(&self.home, true)?;
        Ok(&self.home)
    }

    /// Create `~/Orkestar` with `zadaci/`, `razmena/` and `snimci/` if needed.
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
    if private {
        builder.mode(0o700);
    }
    builder.create(path).map_err(err)?;
    if private {
        fs::set_permissions(path, Permissions::from_mode(0o700)).map_err(err)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn os(s: &str) -> Option<OsString> {
        Some(s.into())
    }

    #[test]
    fn env_override_wins_over_home() {
        assert_eq!(resolve(os("/tmp/ork-home"), os("/Users/x"), ".orkestar").unwrap(), Path::new("/tmp/ork-home"));
        assert_eq!(resolve(None, os("/Users/x"), ".orkestar").unwrap(), Path::new("/Users/x/.orkestar"));
        assert_eq!(resolve(os(""), os("/Users/x"), "Orkestar").unwrap(), Path::new("/Users/x/Orkestar"));
    }

    #[test]
    fn relative_override_becomes_absolute() {
        let p = resolve(os("rel/home"), None, ".orkestar").unwrap();
        assert!(p.is_absolute() && p.ends_with("rel/home"), "{p:?}");
    }

    #[test]
    fn missing_home_is_an_error() {
        let e = resolve(None, None, ".orkestar").unwrap_err();
        assert!(matches!(e, PathsError::NoHome));
        assert!(e.to_string().contains("ORKESTAR_HOME"));
        assert!(matches!(resolve(None, os(""), "Orkestar"), Err(PathsError::NoHome)));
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
        assert_eq!(p.db_file(), Path::new("/h/orkestar.db"));
        assert_eq!(p.socket(), Path::new("/h/ork.sock"));
        let home: Vec<PathBuf> = Dir::HOME.iter().map(|d| p.dir(*d)).collect();
        let expected = ["bin", "tokens", "stare-verzije", "cache", "logs", "prompts", "recipes"].map(|n| Path::new("/h").join(n));
        assert_eq!(home, expected);
        let ws: Vec<PathBuf> = Dir::WORKSPACE.iter().map(|d| p.dir(*d)).collect();
        assert_eq!(ws, ["zadaci", "razmena", "snimci"].map(|n| Path::new("/w").join(n)));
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

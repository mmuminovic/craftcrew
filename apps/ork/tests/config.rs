// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Pravila).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Command, Output};

const BIN: &str = env!("CARGO_BIN_EXE_ork");

/// `ork` with `HOME`, `ORKESTAR_HOME` and `ORKESTAR_WORKSPACE` in a temporary folder: never
/// the user's real `~/.orkestar` or `~/Orkestar`.
struct Sandbox {
    tmp: tempfile::TempDir,
}

impl Sandbox {
    fn new() -> Self {
        Self { tmp: tempfile::tempdir().unwrap() }
    }

    fn home(&self) -> PathBuf {
        self.tmp.path().join("orkestar-home")
    }

    fn workspace(&self) -> PathBuf {
        self.tmp.path().join("radni-prostor")
    }

    fn config(&self) -> String {
        fs::read_to_string(self.home().join("config.toml")).unwrap()
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut cmd = Command::new(BIN);
        cmd.args(args).env("HOME", self.tmp.path()).env("ORKESTAR_HOME", self.home()).env("ORKESTAR_WORKSPACE", self.workspace());
        cmd
    }

    fn ork(&self, args: &[&str]) -> Output {
        self.command(args).output().unwrap()
    }

    /// Runs `ork`, which must succeed; returns stdout.
    fn ok(&self, args: &[&str]) -> String {
        let out = self.ork(args);
        assert!(out.status.success(), "ork {args:?}: {out:?}");
        String::from_utf8(out.stdout).unwrap()
    }
}

#[test]
fn first_call_creates_commented_config_and_workspace() {
    let s = Sandbox::new();
    assert!(!s.home().exists() && !s.workspace().exists());

    let path = s.ok(&["config", "path"]);
    assert_eq!(path.trim_end(), s.home().join("config.toml").to_str().unwrap());

    let text = s.config();
    assert!(text.starts_with("# Orkestar — podešavanja."), "{text}");
    assert!(text.contains("# Režim dozvola: read | standard | auto | dangerous"), "{text}");
    assert!(text.contains("default_permission = \"standard\""), "{text}");
    assert_eq!(fs::metadata(s.home()).unwrap().permissions().mode() & 0o777, 0o700);
    for dir in ["zadaci", "razmena"] {
        assert!(s.workspace().join(dir).is_dir(), "{dir}");
    }

    assert_eq!(s.ok(&["config", "get", "default_permission"]), "standard\n");
    assert_eq!(s.ok(&["config", "get", "concurrency.global"]), "3\n");
    assert_eq!(s.ok(&["config", "get", "updates.release_url"]), "https://api.github.com/repos/storytold/{app}/releases/latest\n");
    assert_eq!(s.ok(&["config", "get", "app_dirs"]), "[\"/Applications\", \"~/Applications\"]\n");
}

#[test]
fn without_overrides_home_folders_are_used() {
    let s = Sandbox::new();
    let out = s.command(&["config", "path"]).env_remove("ORKESTAR_HOME").env_remove("ORKESTAR_WORKSPACE").output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let config = s.tmp.path().join(".orkestar").join("config.toml");
    assert_eq!(String::from_utf8(out.stdout).unwrap().trim_end(), config.to_str().unwrap());
    assert!(config.is_file());
    assert!(s.tmp.path().join("Orkestar").join("zadaci").is_dir());
    assert!(s.tmp.path().join("Orkestar").join("razmena").is_dir());
}

#[test]
fn set_dangerous_then_get_keeps_comments() {
    let s = Sandbox::new();
    let before = {
        s.ok(&["config", "path"]);
        s.config()
    };
    assert_eq!(s.ok(&["config", "set", "default_permission", "dangerous"]), "default_permission = dangerous\n");
    assert_eq!(s.ok(&["config", "get", "default_permission"]), "dangerous\n");
    assert_eq!(s.config(), before.replace("default_permission = \"standard\"", "default_permission = \"dangerous\""));

    s.ok(&["config", "set", "apps.photocraft.default_permission", "dangerous"]);
    assert_eq!(s.ok(&["config", "get", "apps.photocraft.default_permission"]), "dangerous\n");
    assert!(s.config().contains("# Režim dozvola: read | standard | auto | dangerous"));
}

#[test]
fn invalid_value_is_refused_in_serbian() {
    let s = Sandbox::new();
    s.ok(&["config", "path"]);
    let before = s.config();

    let out = s.ork(&["config", "set", "default_permission", "ponekad"]);
    assert!(!out.status.success());
    let err = String::from_utf8(out.stderr).unwrap();
    assert_eq!(err, "greška: neispravna vrednost „ponekad“ za „default_permission“; dozvoljene vrednosti: read, standard, auto, dangerous\n");

    let out = s.ork(&["config", "set", "concurrency.per_app", "nula"]);
    assert!(!out.status.success());
    assert!(String::from_utf8(out.stderr).unwrap().contains("„concurrency.per_app“; očekuje se ceo broj od 1"));

    let out = s.ork(&["config", "set", "apps.gimp.control_port", "7000"]);
    assert!(!out.status.success());
    assert!(String::from_utf8(out.stderr).unwrap().contains("nepoznata aplikacija „gimp“"));

    let out = s.ork(&["config", "get", "dozvole"]);
    assert!(!out.status.success());
    assert!(String::from_utf8(out.stderr).unwrap().contains("nepoznato podešavanje „dozvole“"));

    assert_eq!(s.config(), before, "a refused value leaves the file as it was");
}

#[test]
fn unset_optional_setting() {
    let s = Sandbox::new();
    let out = s.ork(&["config", "get", "apps.vectorcraft.control_port"]);
    assert!(!out.status.success());
    assert_eq!(String::from_utf8(out.stderr).unwrap(), "greška: „apps.vectorcraft.control_port“ nije postavljeno\n");
}

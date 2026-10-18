// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::fs;
use std::os::unix::fs::PermissionsExt;

use common::Sandbox;

#[test]
fn first_call_creates_commented_config_and_workspace() {
    let s = Sandbox::new();
    assert!(!s.home().exists() && !s.workspace().exists());

    let path = s.ok(&["config", "path"]);
    assert_eq!(path.trim_end(), s.home().join("config.toml").to_str().unwrap());

    let text = s.config();
    assert!(text.starts_with("# CraftCrew — settings."), "{text}");
    assert!(text.contains("# Permission mode: read | standard | auto | dangerous"), "{text}");
    assert!(text.contains("default_permission = \"standard\""), "{text}");
    assert_eq!(fs::metadata(s.home()).unwrap().permissions().mode() & 0o777, 0o700);
    for dir in ["tasks", "exchange"] {
        assert!(s.workspace().join(dir).is_dir(), "{dir}");
    }

    assert_eq!(s.ok(&["config", "get", "default_permission"]), "standard\n");
    assert_eq!(s.ok(&["config", "get", "concurrency.global"]), "3\n");
    assert_eq!(s.ok(&["config", "get", "updates.release_url"]), "https://api.github.com/repos/storytold/{app}/releases/latest\n");
    let app_dirs = if cfg!(target_os = "macos") { "[\"/Applications\", \"~/Applications\"]\n" } else { "[]\n" };
    assert_eq!(s.ok(&["config", "get", "app_dirs"]), app_dirs);
}

#[test]
fn without_overrides_home_folders_are_used() {
    let s = Sandbox::new();
    let out = s.command(&["config", "path"]).env_remove("CRAFTCREW_HOME").env_remove("CRAFTCREW_WORKSPACE").output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let config = s.tmp.path().join(".craftcrew").join("config.toml");
    assert_eq!(String::from_utf8(out.stdout).unwrap().trim_end(), config.to_str().unwrap());
    assert!(config.is_file());
    assert!(s.tmp.path().join("CraftCrew").join("tasks").is_dir());
    assert!(s.tmp.path().join("CraftCrew").join("exchange").is_dir());
    // This daemon lives in `$HOME/.craftcrew`, not in the sandbox's CRAFTCREW_HOME.
    s.command(&["daemon", "--stop"]).env_remove("CRAFTCREW_HOME").env_remove("CRAFTCREW_WORKSPACE").output().unwrap();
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
    assert!(s.config().contains("# Permission mode: read | standard | auto | dangerous"));
}

#[test]
fn invalid_value_is_refused_with_what_is_allowed() {
    let s = Sandbox::new();
    s.ok(&["config", "path"]);
    let before = s.config();

    let out = s.craftcrew(&["config", "set", "default_permission", "sometimes"]);
    assert!(!out.status.success());
    let err = String::from_utf8(out.stderr).unwrap();
    assert_eq!(err, "error: invalid value \"sometimes\" for \"default_permission\"; allowed values: read, standard, auto, dangerous\n");

    let out = s.craftcrew(&["config", "set", "concurrency.per_app", "zero"]);
    assert!(!out.status.success());
    assert!(String::from_utf8(out.stderr).unwrap().contains("\"concurrency.per_app\"; a whole number from 1"));

    let out = s.craftcrew(&["config", "set", "apps.gimp.control_port", "7000"]);
    assert!(!out.status.success());
    assert!(
        String::from_utf8(out.stderr)
            .unwrap()
            .contains("unknown app \"gimp\" in \"apps.gimp.control_port\"; allowed values: vectorcraft, photocraft")
    );

    let out = s.craftcrew(&["config", "get", "permissions"]);
    assert!(!out.status.success());
    assert!(String::from_utf8(out.stderr).unwrap().contains("unknown setting \"permissions\"; there are: app_dirs,"));

    assert_eq!(s.config(), before, "a refused value leaves the file as it was");
}

#[test]
fn unset_optional_setting() {
    let s = Sandbox::new();
    let out = s.craftcrew(&["config", "get", "apps.vectorcraft.control_port"]);
    assert!(!out.status.success());
    assert_eq!(String::from_utf8(out.stderr).unwrap(), "error: \"apps.vectorcraft.control_port\" is not set\n");
}

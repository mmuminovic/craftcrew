// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_craftcrew");

#[test]
fn version_prints_package_version() {
    let out = Command::new(BIN).env("HOME", "/nonexistent-craftcrew-test").arg("--version").output().unwrap();
    assert!(out.status.success(), "{out:?}");
    assert_eq!(String::from_utf8(out.stdout).unwrap(), format!("craftcrew {}\n", env!("CARGO_PKG_VERSION")));
}

#[test]
fn help_is_in_english() {
    let out = Command::new(BIN).env("HOME", "/nonexistent-craftcrew-test").arg("--help").output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let help = String::from_utf8(out.stdout).unwrap();
    for text in ["drive the official ArtCraft apps", "Usage: craftcrew", "Commands:", "Options:", "Show help", "Show version"] {
        assert!(help.contains(text), "missing {text:?} in:\n{help}");
    }
}

#[test]
fn unknown_argument_fails() {
    let out = Command::new(BIN).env("HOME", "/nonexistent-craftcrew-test").arg("--does-not-exist").output().unwrap();
    assert!(!out.status.success());
}

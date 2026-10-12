// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Pravila).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_ork");

#[test]
fn version_prints_package_version() {
    let out = Command::new(BIN).arg("--version").output().unwrap();
    assert!(out.status.success(), "{out:?}");
    assert_eq!(String::from_utf8(out.stdout).unwrap(), format!("ork {}\n", env!("CARGO_PKG_VERSION")));
}

#[test]
fn help_is_in_serbian() {
    let out = Command::new(BIN).arg("--help").output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let help = String::from_utf8(out.stdout).unwrap();
    for text in ["upravljanje zvaničnim ArtCraft aplikacijama", "Upotreba: ork", "Opcije:", "Prikaži pomoć", "Prikaži verziju"] {
        assert!(help.contains(text), "missing {text:?} in:\n{help}");
    }
}

#[test]
fn unknown_argument_fails() {
    let out = Command::new(BIN).arg("--nepostojeci").output().unwrap();
    assert!(!out.status.success());
}

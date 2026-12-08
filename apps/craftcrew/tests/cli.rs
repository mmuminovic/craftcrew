// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_craftcrew");

/// `git <args>` in the repository this test was built from; `None` when that is no git checkout.
fn git(args: &[&str]) -> Option<String> {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let out = Command::new("git").arg("-C").arg(root).args(args).env("GIT_OPTIONAL_LOCKS", "0").output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

/// `craftcrew 0.9.0 (1a2b3c4)`: the version and the commit the program was built from, with
/// `, dirty` when its sources differed from that commit (`build.rs`). Every build of one version
/// used to print the same.
#[test]
fn version_prints_the_version_and_the_commit() {
    let out = Command::new(BIN).env("HOME", "/nonexistent-craftcrew-test").arg("--version").output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let said = String::from_utf8(out.stdout).unwrap();
    let version = env!("CARGO_PKG_VERSION");
    let Some(commit) = git(&["rev-parse", "--short", "HEAD"]) else {
        // Not a git checkout (a source archive): the version alone.
        assert_eq!(said, format!("craftcrew {version}\n"));
        return;
    };
    assert!(commit.len() >= 7 && commit.chars().all(|c| c.is_ascii_hexdigit()), "{commit}");
    assert!(
        said == format!("craftcrew {version} ({commit})\n") || said == format!("craftcrew {version} ({commit}, dirty)\n"),
        "{said:?} is not the version with the commit {commit}"
    );
    // The same text is the library's, which `craftcrew-app --version` prints too.
    assert_eq!(said, format!("craftcrew {}\n", craftcrew_cli::VERSION_LONG));
    // What reads a version out of it (CraftCrew's own update on Windows) takes the second word.
    assert_eq!(said.split_whitespace().nth(1), Some(version));
}

#[test]
fn help_is_in_english() {
    let out = Command::new(BIN).env("HOME", "/nonexistent-craftcrew-test").arg("--help").output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let help = String::from_utf8(out.stdout).unwrap();
    for text in ["drive the ArtCraft apps", "Usage: craftcrew", "Commands:", "Options:", "Show help", "Show version"] {
        assert!(help.contains(text), "missing {text:?} in:\n{help}");
    }
}

#[test]
fn unknown_argument_fails() {
    let out = Command::new(BIN).env("HOME", "/nonexistent-craftcrew-test").arg("--does-not-exist").output().unwrap();
    assert!(!out.status.success());
}

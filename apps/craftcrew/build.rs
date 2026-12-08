//! Gives `craftcrew --version` (and `craftcrew-app --version`, which carries this library) the
//! commit the program was built from: `CRAFTCREW_VERSION_LONG` is `0.9.0 (1a2b3c4)`, or
//! `0.9.0 (1a2b3c4, dirty)` when the program's sources differ from that commit, or plain `0.9.0`
//! when this is no git checkout (or `git` is not there). Every build of one version used to say
//! the same, so a build of one's own could not be told from the release.
//!
//! "The program's sources" are what is watched below: `src/`, `Cargo.toml` and `build.rs` of the
//! two programs and of every crate under `crates/` but the test kit, the built-in `skills/`,
//! `templates/` and `recipes/`, `assets/`, and the workspace's `Cargo.toml` and `Cargo.lock`. The
//! script runs again when one of them changes or when the checked-out commit does, so the text is
//! never older than the program. A change to the docs or to a test alone is not "dirty".

use std::path::{Path, PathBuf};
use std::process::Command;

/// Not part of the programs.
const NOT_SHIPPED: [&str; 1] = ["testkit"];

fn main() {
    let version = std::env::var("CARGO_PKG_VERSION").unwrap_or_default();
    let root = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default()).join("../..");
    let sources = sources(&root);
    for path in &sources {
        println!("cargo:rerun-if-changed={}", path.display());
    }
    let text = match commit(&root) {
        Some(commit) if dirty(&root, &sources) => format!("{version} ({commit}, dirty)"),
        Some(commit) => format!("{version} ({commit})"),
        None => version,
    };
    println!("cargo:rustc-env=CRAFTCREW_VERSION_LONG={text}");
}

/// The program's sources that exist (cargo takes a missing path for one that changed, and would
/// run this script again on every build).
fn sources(root: &Path) -> Vec<PathBuf> {
    let mut crates: Vec<PathBuf> = Vec::new();
    for (folder, skip) in [("apps", &[][..]), ("crates", &NOT_SHIPPED[..])] {
        let Ok(entries) = std::fs::read_dir(root.join(folder)) else { continue };
        crates.extend(entries.flatten().map(|e| e.path()).filter(|p| p.is_dir() && !p.file_name().is_some_and(|n| skip.iter().any(|s| n == *s))));
    }
    crates.sort();
    let mut out: Vec<PathBuf> = crates.iter().flat_map(|dir| ["src", "Cargo.toml", "build.rs"].map(|part| dir.join(part))).collect();
    out.extend(["skills", "templates", "recipes", "assets", "Cargo.toml", "Cargo.lock"].map(|part| root.join(part)));
    out.retain(|p| p.exists());
    out
}

/// What `git <args>` prints in `root`, trimmed; `None` when it fails or cannot be run.
fn git(root: &Path, args: &[&str]) -> Option<String> {
    // No lock is taken and the index is not rewritten: a build never changes the checkout.
    let out = Command::new("git").arg("-C").arg(root).args(args).env("GIT_OPTIONAL_LOCKS", "0").output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

/// The short hash of the checked-out commit. Its files are watched, so the next build after a
/// commit or a checkout says the new one.
fn commit(root: &Path) -> Option<String> {
    let commit = git(root, &["rev-parse", "--short", "HEAD"]).filter(|c| !c.is_empty())?;
    let mut watched = vec!["HEAD".to_owned(), "packed-refs".to_owned()];
    // `HEAD` names a branch: a commit moves the branch's file, not `HEAD`.
    watched.extend(git(root, &["symbolic-ref", "-q", "HEAD"]).filter(|r| !r.is_empty()));
    for name in watched {
        // In a worktree these are not under `<root>/.git`: git says where they are.
        if let Some(path) = git(root, &["rev-parse", "--git-path", &name]).map(PathBuf::from) {
            let path = if path.is_absolute() { path } else { root.join(path) };
            if path.exists() {
                println!("cargo:rerun-if-changed={}", path.display());
            }
        }
    }
    Some(commit)
}

/// One of `sources` differs from the commit (changed, added or removed).
fn dirty(root: &Path, sources: &[PathBuf]) -> bool {
    let mut args = vec!["status".to_owned(), "--porcelain".to_owned(), "--untracked-files=normal".to_owned(), "--".to_owned()];
    args.extend(sources.iter().map(|p| p.display().to_string()));
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    // When git cannot say, nothing is claimed.
    git(root, &args).is_some_and(|out| !out.is_empty())
}

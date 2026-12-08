//! Gives the daemon its build id (`CRAFTCREW_BUILD_ID`, `craftcrew_daemon::build_id`): the version
//! and a hash of the source the daemon is built from. Every program built from the same source
//! (`craftcrew`, `craftcrew-app`) carries the same id, and any change to that source gives another,
//! so a client can tell whether the daemon that runs is its own build (`hello`).
//!
//! Hashed: `src/`, `Cargo.toml` and `build.rs` of every crate under `crates/` but the window and
//! the test kit, the built-in `skills/`, `templates/` and `recipes/`, and `Cargo.lock`. A change
//! to the window alone leaves the id as it is: the daemon is the same.

use std::path::{Path, PathBuf};

/// Crates that are not part of the daemon.
const NOT_THE_DAEMON: [&str; 2] = ["ui-egui", "testkit"];

fn main() -> Result<(), String> {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").map_err(|e| e.to_string())?);
    let root = manifest.join("../..");
    let mut files = Vec::new();
    // Only what exists is watched: cargo takes a missing path for one that changed, and would run
    // this script (and build the daemon) again on every build.
    let watch = |path: PathBuf, files: &mut Vec<PathBuf>| -> Result<(), String> {
        if path.is_dir() {
            println!("cargo:rerun-if-changed={}", path.display());
            collect(&path, files)?;
        } else if path.is_file() {
            println!("cargo:rerun-if-changed={}", path.display());
            files.push(path);
        }
        Ok(())
    };
    // A crate added or removed changes `Cargo.lock`, which is watched: the list is then made anew.
    let crates = root.join("crates");
    let mut names: Vec<PathBuf> = std::fs::read_dir(&crates)
        .map_err(|e| format!("{}: {e}", crates.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_dir() && !p.file_name().is_some_and(|n| NOT_THE_DAEMON.iter().any(|x| n == *x)))
        .collect();
    names.sort();
    for dir in names {
        for part in ["src", "Cargo.toml", "build.rs"] {
            watch(dir.join(part), &mut files)?;
        }
    }
    for part in ["skills", "templates", "recipes", "Cargo.lock"] {
        watch(root.join(part), &mut files)?;
    }
    files.sort();
    // FNV-1a over each file's path (from the repo's root, `/` between parts) and bytes.
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut feed = |bytes: &[u8]| {
        for b in bytes {
            hash ^= u64::from(*b);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
    };
    for file in &files {
        let rel = file.strip_prefix(&root).unwrap_or(file).to_string_lossy().replace('\\', "/");
        feed(rel.as_bytes());
        feed(&[0]);
        feed(&std::fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?);
        feed(&[0]);
    }
    let version = std::env::var("CARGO_PKG_VERSION").map_err(|e| e.to_string())?;
    println!("cargo:rustc-env=CRAFTCREW_BUILD_ID={version}+{hash:016x}");
    Ok(())
}

/// Every file under `dir`.
fn collect(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    for entry in std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.is_dir() {
            collect(&path, out)?;
        } else {
            out.push(path);
        }
    }
    Ok(())
}

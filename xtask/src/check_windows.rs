//! `cargo xtask check-windows`: does the workspace build for Windows? `cargo clippy --target
//! x86_64-pc-windows-gnu -D warnings` from this Mac or Linux machine; running it needs a Windows
//! machine. Not part of `ci` until there is one.
//!
//! - `craftcrew-testkit` is left out: the fake apps and agents are made for the Unix tests.
//! - SQLite comes as C source (`rusqlite`'s `bundled`), and there is no Windows C compiler here.
//!   A check makes no machine code, so stand-ins for `cc` and `ar` are enough: they compile
//!   nothing and make the empty archive the build script asks for.

use std::path::Path;

use crate::{cargo, run};

const TARGET: &str = "x86_64-pc-windows-gnu";

pub fn cmd(root: &Path) -> Result<(), String> {
    let installed = std::process::Command::new("rustup").args(["target", "list", "--installed"]).output().map_err(|e| format!("rustup: {e}"))?;
    if !String::from_utf8_lossy(&installed.stdout).lines().any(|l| l.trim() == TARGET) {
        return Err(format!("the Rust target {TARGET} is missing: `rustup target add {TARGET}`"));
    }
    let mut cmd = cargo()?;
    cmd.args(["clippy", "--workspace", "--exclude", "craftcrew-testkit", "--target", TARGET, "--", "-D", "warnings"]);
    if !cfg!(windows) {
        let (cc, ar) = stand_ins(&root.join("target/check-windows"))?;
        let var = TARGET.replace('-', "_");
        cmd.env(format!("CC_{var}"), cc).env(format!("AR_{var}"), ar);
    }
    run(cmd, &format!("cargo clippy --workspace --exclude craftcrew-testkit --target {TARGET} -- -D warnings"))?;
    eprintln!("\ncheck-windows: the workspace builds for Windows (checked, not run)");
    Ok(())
}

/// `cc` and `ar` that make no code: a C file "compiles" to nothing, an archive is an empty file.
fn stand_ins(dir: &Path) -> Result<(String, String), String> {
    use std::os::unix::fs::PermissionsExt as _;
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let write = |name: &str, text: &str| -> Result<String, String> {
        let path = dir.join(name);
        std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(path.display().to_string())
    };
    let cc = write("cc", "#!/bin/sh\n# Stands in for a C compiler: `cargo check` makes no machine code.\nexit 0\n")?;
    let ar = write(
        "ar",
        "#!/bin/sh\n# Stands in for ar: the archive it is asked for, empty.\nfor a in \"$@\"; do case \"$a\" in *.a) : > \"$a\";; esac; done\nexit 0\n",
    )?;
    Ok((cc, ar))
}

//! Workspace tooling: `cargo xtask <command>`.
//!
//! Pure Rust (std + serde_json). External tools (`cargo`) are invoked through
//! `std::process::Command`.

mod bundle;
#[cfg(unix)]
mod check_windows;
mod layers;
mod no_api;
mod portable;
mod record;
mod smoke;

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const USAGE: &str = "\
usage: cargo xtask <command>

commands:
  ci       fmt --check, clippy -D warnings, tests, layers, no-api (stops at the first error)
  bundle [--universal] [--dist]
           CraftCrew.app (the desktop app with its icon and the craftcrew CLI) for this Mac, or for
           Apple silicon and Intel; --dist also makes dist/ (.zip, .dmg, SHA256SUMS.txt)
  bundle [--windows] [--linux] [--dist]
           target/windows/CraftCrew/ (craftcrew-app.exe, craftcrew.exe, README.txt) for 64-bit
           Windows, cross-built with MinGW-w64; target/linux/CraftCrew/ (both programs, a menu
           entry, install.sh) for 64-bit Linux, cross-built with zig (cargo-zigbuild); --dist also
           dist/CraftCrew-windows-x64.zip (and with makensis the installer
           dist/CraftCrew-windows-x64-setup.exe) and dist/CraftCrew-linux-x64.tar.gz
  check-windows
           cargo clippy -D warnings for x86_64-pc-windows-gnu (rustup target add …): the workspace
           builds for Windows; checked from macOS/Linux, not run (not part of ci)
  layers   check the layers: egui/eframe only in craftcrew-ui-egui and craftcrew-app, and
           craftcrew-ui-egui only with craftcrew-proto and craftcrew-ipc (docs/ARCHITECTURE.md)
  smoke    the whole chain with the real VectorCraft, PhotoCraft, Claude and Codex (spends a little
           of the subscription; by hand, not part of ci), plus the command lists of the newer
           apps read headless from their CLIs (no window) → result in docs/SMOKE.md
  record-fixtures
           record what the real claude and codex print for one read-only prompt (spends a little
           of the subscription; by hand, not part of ci) → crates/testkit/fixtures/real/
  recipe-schema
           write recipes/schema.json (JSON Schema of recipes, for completion in the editor)
  no-api   subscription only: no package with `anthropic`/`openai` in its name, no API host
           in the code, claude/codex start only through spawn_agent_process
";

/// `cargo xtask ci` steps run before `layers` and `no-api`.
const CI_STEPS: &[&[&str]] =
    &[&["fmt", "--all", "--check"], &["clippy", "--workspace", "--all-targets", "--", "-D", "warnings"], &["test", "--workspace"]];

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("ci") => cmd_ci(),
        Some("layers") => cmd_layers(),
        #[cfg(unix)]
        Some("check-windows") => root().and_then(|r| check_windows::cmd(&r)),
        Some("no-api") => cmd_no_api(),
        Some("smoke") => root().and_then(|r| smoke::cmd(&r)),
        Some("record-fixtures") => root().and_then(|r| record::cmd(&r)),
        Some("recipe-schema") => root().and_then(|r| cmd_recipe_schema(&r)),
        Some("bundle") => bundle::parse(args.get(1..).unwrap_or_default()).and_then(|o| root().and_then(|r| bundle::cmd(&r, &o))),
        Some("-h" | "--help" | "help") | None => {
            print!("{USAGE}");
            Ok(())
        }
        Some(other) => Err(format!("unknown command `{other}`\n\n{USAGE}")),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

/// `recipes/schema.json` from the recipe structures (a test of `craftcrew-recipes` fails while it
/// is out of date).
fn cmd_recipe_schema(root: &Path) -> Result<(), String> {
    let path = root.join("recipes/schema.json");
    std::fs::write(&path, craftcrew_recipes::schema_json()).map_err(|e| format!("{}: {e}", path.display()))?;
    println!("written: {}", path.display());
    Ok(())
}

/// Workspace root (parent of the xtask crate).
fn root() -> Result<PathBuf, String> {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().map(Path::to_path_buf).ok_or_else(|| "xtask has no parent folder".to_owned())
}

fn cargo() -> Result<Command, String> {
    let mut c = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    c.current_dir(root()?);
    Ok(c)
}

fn run(mut cmd: Command, what: &str) -> Result<(), String> {
    eprintln!("$ {what}");
    let status = cmd.status().map_err(|e| format!("{what}: cannot start: {e}"))?;
    if status.success() { Ok(()) } else { Err(format!("{what}: exited with {status}")) }
}

fn cmd_ci() -> Result<(), String> {
    for args in CI_STEPS {
        let mut cmd = cargo()?;
        cmd.args(*args);
        run(cmd, &format!("cargo {}", args.join(" ")))?;
    }
    eprintln!("$ cargo xtask layers");
    cmd_layers()?;
    eprintln!("$ cargo xtask no-api");
    cmd_no_api()?;
    eprintln!("\nci: all checks passed");
    Ok(())
}

/// `cargo metadata --format-version 1` with the resolved dependency graph.
fn metadata() -> Result<serde_json::Value, String> {
    let out = cargo()?.args(["metadata", "--format-version", "1"]).output().map_err(|e| format!("cargo metadata: {e}"))?;
    if !out.status.success() {
        return Err(format!("cargo metadata failed:\n{}", String::from_utf8_lossy(&out.stderr)));
    }
    serde_json::from_slice(&out.stdout).map_err(|e| format!("cargo metadata: invalid JSON: {e}"))
}

fn cmd_layers() -> Result<(), String> {
    let graph = layers::from_metadata(&metadata()?)?;
    println!("Layers (docs/ARCHITECTURE.md › Repo structure and layers)\n");
    println!("{:<20} workspace dependencies", "crate");
    let members = graph.member_names();
    for name in &members {
        let Some(id) = graph.member_id(name) else {
            continue;
        };
        let deps: Vec<String> = graph
            .workspace_deps(id)
            .into_iter()
            .map(|(dep, kinds)| {
                let marks: Vec<&str> = kinds
                    .iter()
                    .filter_map(|k| match k {
                        layers::DepKind::Normal => None,
                        layers::DepKind::Dev => Some("dev"),
                        layers::DepKind::Build => Some("build"),
                    })
                    .collect();
                if marks.is_empty() || marks.len() < kinds.len() { dep.to_owned() } else { format!("{dep} ({})", marks.join(", ")) }
            })
            .collect();
        println!("{name:<20} {}", if deps.is_empty() { "-".to_owned() } else { deps.join(", ") });
    }
    let violations = layers::check(&graph);
    println!();
    if violations.is_empty() {
        println!("OK: {} crates, no layer violations.", members.len());
        Ok(())
    } else {
        println!("Violations ({}):", violations.len());
        for v in &violations {
            println!("  - {v}");
        }
        Err(format!("{} layer violation(s)", violations.len()))
    }
}

fn cmd_no_api() -> Result<(), String> {
    let meta = metadata()?;
    let packages = no_api::packages_from_metadata(&meta)?;
    let mut violations = no_api::package_violations(packages.iter().copied());
    let root = root()?;
    let files = no_api::code_files(&root)?;
    for rel in &files {
        let text = std::fs::read(root.join(rel)).map_err(|e| format!("{rel}: {e}"))?;
        violations.extend(no_api::scan_source(rel, &String::from_utf8_lossy(&text)));
    }
    println!("Subscription only (docs/ARCHITECTURE.md › Hard rules, rule 2)\n");
    if violations.is_empty() {
        println!("OK: {} packages and {} code files, no API dependencies.", packages.len(), files.len());
        Ok(())
    } else {
        println!("Violations ({}):", violations.len());
        for v in &violations {
            println!("  - {v}");
        }
        Err(format!("{} violation(s) of the \"subscription only\" rule", violations.len()))
    }
}

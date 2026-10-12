//! Workspace tooling: `cargo xtask <command>`.
//!
//! Pure Rust (std + serde_json). External tools (`cargo`) are invoked through
//! `std::process::Command`.

mod layers;

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const USAGE: &str = "\
upotreba: cargo xtask <komanda>

komande:
  ci       fmt --check, clippy -D warnings, testovi, layers (staje na prvoj grešci)
  layers   proveri slojeve: egui/eframe samo u orkestar-ui-egui i orkestar, a
           orkestar-ui-egui bez orkestar-core (docs/ARHITEKTURA.md)
";

/// `cargo xtask ci` steps run before `layers`.
const CI_STEPS: &[&[&str]] =
    &[&["fmt", "--all", "--check"], &["clippy", "--workspace", "--all-targets", "--", "-D", "warnings"], &["test", "--workspace"]];

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("ci") => cmd_ci(),
        Some("layers") => cmd_layers(),
        Some("-h" | "--help" | "help") | None => {
            print!("{USAGE}");
            Ok(())
        }
        Some(other) => Err(format!("nepoznata komanda `{other}`\n\n{USAGE}")),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("greška: {e}");
            ExitCode::FAILURE
        }
    }
}

/// Workspace root (parent of the xtask crate).
fn root() -> Result<PathBuf, String> {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().map(Path::to_path_buf).ok_or_else(|| "xtask nema nadređeni folder".to_owned())
}

fn cargo() -> Result<Command, String> {
    let mut c = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    c.current_dir(root()?);
    Ok(c)
}

fn run(mut cmd: Command, what: &str) -> Result<(), String> {
    eprintln!("$ {what}");
    let status = cmd.status().map_err(|e| format!("{what}: ne mogu da pokrenem: {e}"))?;
    if status.success() { Ok(()) } else { Err(format!("{what}: završeno sa {status}")) }
}

fn cmd_ci() -> Result<(), String> {
    for args in CI_STEPS {
        let mut cmd = cargo()?;
        cmd.args(*args);
        run(cmd, &format!("cargo {}", args.join(" ")))?;
    }
    eprintln!("$ cargo xtask layers");
    cmd_layers()?;
    eprintln!("\nci: sve provere su prošle");
    Ok(())
}

/// `cargo metadata --format-version 1` with the resolved dependency graph.
fn metadata() -> Result<serde_json::Value, String> {
    let out = cargo()?.args(["metadata", "--format-version", "1"]).output().map_err(|e| format!("cargo metadata: {e}"))?;
    if !out.status.success() {
        return Err(format!("cargo metadata nije uspeo:\n{}", String::from_utf8_lossy(&out.stderr)));
    }
    serde_json::from_slice(&out.stdout).map_err(|e| format!("cargo metadata: neispravan JSON: {e}"))
}

fn cmd_layers() -> Result<(), String> {
    let graph = layers::from_metadata(&metadata()?)?;
    println!("Slojevi (docs/ARHITEKTURA.md › Struktura repoa i slojevi)\n");
    println!("{:<20} workspace zavisnosti", "crate");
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
        println!("OK: {} crate-ova, nema prekršaja slojeva.", members.len());
        Ok(())
    } else {
        println!("Prekršaji ({}):", violations.len());
        for v in &violations {
            println!("  - {v}");
        }
        Err(format!("{} prekršaj(a) slojeva", violations.len()))
    }
}

//! Workspace tooling: `cargo xtask <command>`.
//!
//! Pure Rust (std + serde_json). External tools (`cargo`) are invoked through
//! `std::process::Command`.

mod layers;
mod no_api;
mod record;
mod smoke;

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const USAGE: &str = "\
upotreba: cargo xtask <komanda>

komande:
  ci       fmt --check, clippy -D warnings, testovi, layers, no-api (staje na prvoj grešci)
  layers   proveri slojeve: egui/eframe samo u orkestar-ui-egui i orkestar, a
           orkestar-ui-egui samo uz orkestar-proto i orkestar-ipc (docs/ARHITEKTURA.md)
  smoke    ceo lanac sa pravim VectorCraft-om, PhotoCraft-om, Claude-om i Codex-om (troši malo
           pretplate; ručno, nije deo ci) → rezultat u docs/SMOKE.md
  record-fixtures
           snimi šta pravi claude i codex ispisuju na jedan read-only prompt (troši malo
           pretplate; ručno, nije deo ci) → crates/testkit/fixtures/real/
  recipe-schema
           napiši recipes/schema.json (JSON Schema recepata, za dopunjavanje u editoru)
  no-api   samo pretplata: nijedan paket sa `anthropic`/`openai` u imenu, nijedan API host
           u kodu, claude/codex se pokreću samo kroz spawn_agent_process
";

/// `cargo xtask ci` steps run before `layers` and `no-api`.
const CI_STEPS: &[&[&str]] =
    &[&["fmt", "--all", "--check"], &["clippy", "--workspace", "--all-targets", "--", "-D", "warnings"], &["test", "--workspace"]];

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("ci") => cmd_ci(),
        Some("layers") => cmd_layers(),
        Some("no-api") => cmd_no_api(),
        Some("smoke") => root().and_then(|r| smoke::cmd(&r)),
        Some("record-fixtures") => root().and_then(|r| record::cmd(&r)),
        Some("recipe-schema") => root().and_then(|r| cmd_recipe_schema(&r)),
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

/// `recipes/schema.json` from the recipe structures (a test of `orkestar-recipes` fails while it
/// is out of date).
fn cmd_recipe_schema(root: &Path) -> Result<(), String> {
    let path = root.join("recipes/schema.json");
    std::fs::write(&path, orkestar_recipes::schema_json()).map_err(|e| format!("{}: {e}", path.display()))?;
    println!("napisano: {}", path.display());
    Ok(())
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
    eprintln!("$ cargo xtask no-api");
    cmd_no_api()?;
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
    println!("Samo pretplata (docs/ARHITEKTURA.md › Tvrda pravila, pravilo 2)\n");
    if violations.is_empty() {
        println!("OK: {} paketa i {} fajlova koda, nema API zavisnosti.", packages.len(), files.len());
        Ok(())
    } else {
        println!("Prekršaji ({}):", violations.len());
        for v in &violations {
            println!("  - {v}");
        }
        Err(format!("{} prekršaj(a) pravila „samo pretplata“", violations.len()))
    }
}

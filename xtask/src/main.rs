//! Workspace tooling: `cargo xtask <command>`.
//!
//! Pure Rust (std + serde_json). External tools (`cargo`) are invoked through
//! `std::process::Command`.

mod bundle;
#[cfg(unix)]
mod check_windows;
mod ci;
mod cli_versions;
mod generate;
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
  ci [-p <crate>]… [--exclude <crate>]…
           fmt --check, layers, no-api, clippy -D warnings, tests (--locked, --no-fail-fast).
           Every step runs even after one failed; the end repeats each step's time and every
           failed test with where it failed and how to run it again. A whole run waits for
           another one on this machine (/tmp/craftcrew-ci.lock). With -p: clippy and tests of
           those crates only, for the work of one task (no lock)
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
  cli-versions [--probe]
           the installed claude, codex and agy against the versions CraftCrew was tested with;
           --probe also starts each with a task's arguments and an empty prompt, as `craftcrew
           doctor` does (nothing is sent to a model). Fails when one is outside its range or
           refuses an argument (by hand, not part of ci)
  layers   check the layers: egui/eframe only in craftcrew-ui-egui and craftcrew-app, and
           craftcrew-ui-egui only with craftcrew-proto and craftcrew-ipc (docs/ARCHITECTURE.md)
  smoke    the whole chain with the real VectorCraft, PhotoCraft, Claude and Codex (spends a little
           of the subscription; by hand, not part of ci), plus the command lists of the newer
           apps read headless from their CLIs (no window) → result in docs/SMOKE.md
  smoke --generate codex|gemini
           instead of the chain: one prompt to that real CLI for one picture from its own image
           tool (spends a little of the subscription's image allowance; by hand, by you, never by
           ci or an agent) → the command, the events, where the file landed, lines about a
           permission and the time in docs/SMOKE.md (`cargo xtask smoke --help`)
  record-fixtures
           record what the real claude and codex print for one read-only prompt (spends a little
           of the subscription; by hand, not part of ci; agy is not recorded yet) →
           crates/testkit/fixtures/real/
  recipe-schema
           write recipes/schema.json (JSON Schema of recipes, for completion in the editor)
  no-api   subscription only: no package with `anthropic`/`openai`/`gemini`/`genai` in its name,
           no API host in the code, claude/codex/agy start only through spawn_agent_process
";

const SMOKE_USAGE: &str = "\
usage: cargo xtask smoke [--generate codex|gemini]

Both forms use the real CLIs on your subscriptions, so they are run by hand and are not part of
`cargo xtask ci`. The result is appended to docs/SMOKE.md.

  (no option)
           the whole chain with the real VectorCraft, PhotoCraft, Claude and Codex in a temporary
           folder with isolated app profiles; both apps must not be running
  --generate codex|gemini
           one prompt to the real `codex` (ChatGPT plan) or `agy` (Google AI plan) asking its own
           image tool for one picture, with the flags of a standard task and no apps. Records the
           exact command, every kind of event the CLI printed, the pictures that appeared and
           where, the lines about a permission, and the time; the whole output stays in a
           temporary folder. Then write the four answers in docs/SMOKE.md (see \"How to check an
           agent's image tool\" there). It spends a little of the plan's image allowance.
  -h, --help
           this text; nothing is run
";

/// What `cargo xtask smoke <args>` asks for.
#[derive(Debug, PartialEq, Eq)]
enum SmokeArgs {
    Help,
    /// The whole chain with the real apps and agents.
    Chain,
    /// One picture from that agent's own image tool.
    Generate(craftcrew_proto::AgentKind),
}

/// The arguments after `smoke`. Anything not understood is an error, so that a mistyped option
/// never starts the chain.
fn smoke_args(args: &[String]) -> Result<SmokeArgs, String> {
    let mut asked = SmokeArgs::Chain;
    let mut rest = args.iter().map(String::as_str);
    while let Some(arg) = rest.next() {
        match arg {
            "-h" | "--help" | "help" => return Ok(SmokeArgs::Help),
            "--generate" => {
                let name = rest.next().ok_or_else(|| format!("`--generate` needs an agent: codex or gemini\n\n{SMOKE_USAGE}"))?;
                asked = SmokeArgs::Generate(generate::agent(name)?);
            }
            other => match other.strip_prefix("--generate=") {
                Some(name) => asked = SmokeArgs::Generate(generate::agent(name)?),
                None => return Err(format!("unknown option `{other}`\n\n{SMOKE_USAGE}")),
            },
        }
    }
    Ok(asked)
}

fn cmd_smoke(args: &[String]) -> Result<(), String> {
    match smoke_args(args)? {
        SmokeArgs::Help => {
            print!("{SMOKE_USAGE}");
            Ok(())
        }
        SmokeArgs::Chain => root().and_then(|r| smoke::cmd(&r)),
        SmokeArgs::Generate(agent) => root().and_then(|r| generate::cmd(&r, agent)),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("ci") => ci::parse(args.get(1..).unwrap_or_default()).and_then(|o| ci::cmd(&o)),
        Some("layers") => cmd_layers(),
        #[cfg(unix)]
        Some("check-windows") => root().and_then(|r| check_windows::cmd(&r)),
        Some("no-api") => cmd_no_api(),
        Some("cli-versions") => cli_versions::cmd(args.get(1..).unwrap_or_default()),
        Some("smoke") => cmd_smoke(args.get(1..).unwrap_or_default()),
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
    println!("{:<20} {:<6} workspace dependencies", "crate", "layer");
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
        let layer = layers::layer_of(name).map_or_else(|| "?".to_owned(), |l| l.to_string());
        println!("{name:<20} {layer:<6} {}", if deps.is_empty() { "-".to_owned() } else { deps.join(", ") });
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
    violations.extend(no_api::http_client_violations(packages.iter().copied()));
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

#[cfg(test)]
mod tests {
    use super::*;
    use craftcrew_proto::AgentKind;

    fn smoke(args: &[&str]) -> Result<SmokeArgs, String> {
        smoke_args(&args.iter().map(|a| (*a).to_owned()).collect::<Vec<_>>())
    }

    #[test]
    fn smoke_takes_generate_and_help_and_nothing_it_does_not_know() {
        assert_eq!(smoke(&[]), Ok(SmokeArgs::Chain));
        assert_eq!(smoke(&["--generate", "codex"]), Ok(SmokeArgs::Generate(AgentKind::Codex)));
        assert_eq!(smoke(&["--generate=gemini"]), Ok(SmokeArgs::Generate(AgentKind::Gemini)));
        // Asking for help never starts anything, wherever it stands.
        for help in [&["--help"][..], &["-h"], &["--generate", "codex", "--help"]] {
            assert_eq!(smoke(help), Ok(SmokeArgs::Help));
        }
        assert!(smoke(&["--generate"]).unwrap_err().contains("needs an agent"));
        assert!(smoke(&["--generate", "claude"]).unwrap_err().contains("no image tool"));
        // A mistyped option is an error, not the chain.
        assert!(smoke(&["--generat", "codex"]).unwrap_err().contains("unknown option `--generat`"));
        assert!(SMOKE_USAGE.contains("--generate codex|gemini") && USAGE.contains("smoke --generate codex|gemini"));
    }
}

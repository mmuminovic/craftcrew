//! `ork`: Orkestar from the terminal.
//!
//! ```text
//! ork [--help] [--version]
//! ```
//!
//! Commands (`ork daemon`, `ork mcp`, app management, tasks) arrive with the tasks that need
//! them; the CLI will be a client of `ork daemon`, which holds the connections to the apps.

use std::process::ExitCode;

use clap::{ArgAction, CommandFactory, Parser};

/// Help layout with Serbian headings (clap's own are English).
const HELP_TEMPLATE: &str = "{about-with-newline}\nUpotreba: {usage}\n\n{all-args}{after-help}";

/// Orkestar: upravljanje zvaničnim ArtCraft aplikacijama (VectorCraft, PhotoCraft, LightCraft,
/// DesignCraft, EffectCraft, FilmCraft) preko Claude Code-a i Codex-a, uz mesečnu pretplatu.
#[derive(Debug, Parser)]
#[command(
    name = "ork",
    version,
    help_template = HELP_TEMPLATE,
    override_usage = "ork [OPCIJE]",
    disable_help_flag = true,
    disable_version_flag = true,
    next_help_heading = "Opcije"
)]
struct Cli {
    /// Prikaži pomoć
    #[arg(short = 'h', long = "help", action = ArgAction::Help)]
    help: Option<bool>,

    /// Prikaži verziju
    #[arg(short = 'V', long = "version", action = ArgAction::Version)]
    version: Option<bool>,
}

fn main() -> ExitCode {
    let _cli = Cli::parse();
    // No commands yet: `ork` alone shows what it is.
    match Cli::command().print_help() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("greška: ne mogu da ispišem pomoć: {e}");
            ExitCode::FAILURE
        }
    }
}

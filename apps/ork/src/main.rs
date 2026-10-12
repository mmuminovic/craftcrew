//! `ork`: Orkestar from the terminal.
//!
//! ```text
//! ork config path
//! ork config get <KLJUČ>
//! ork config set <KLJUČ> <VREDNOST>
//! ```
//!
//! More commands (`ork daemon`, `ork mcp`, app management, tasks) arrive with the tasks that
//! need them; the CLI will become a client of `ork daemon`, which holds the connections to
//! the apps.

use std::process::ExitCode;

use clap::{ArgAction, CommandFactory, Parser, Subcommand};
use orkestar_core::config;
use orkestar_core::paths::Paths;

/// Help layout with Serbian headings (clap's own are English). Every command repeats it, with
/// its own `-h/--help`, because neither is inherited.
const HELP_TEMPLATE: &str = "{about-with-newline}\nUpotreba: {usage}\n\n{all-args}{after-help}";

/// Orkestar: upravljanje zvaničnim ArtCraft aplikacijama (VectorCraft, PhotoCraft, LightCraft,
/// DesignCraft, EffectCraft, FilmCraft) preko Claude Code-a i Codex-a, uz mesečnu pretplatu.
#[derive(Debug, Parser)]
#[command(
    name = "ork",
    version,
    help_template = HELP_TEMPLATE,
    override_usage = "ork [OPCIJE] [KOMANDA]",
    disable_help_flag = true,
    disable_version_flag = true,
    disable_help_subcommand = true,
    subcommand_help_heading = "Komande",
    subcommand_value_name = "KOMANDA",
    next_help_heading = "Opcije"
)]
struct Cli {
    /// Prikaži pomoć
    #[arg(short = 'h', long = "help", action = ArgAction::Help)]
    help: Option<bool>,

    /// Prikaži verziju
    #[arg(short = 'V', long = "version", action = ArgAction::Version)]
    version: Option<bool>,

    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Podešavanja (~/.orkestar/config.toml)
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "ork config <KOMANDA>",
        disable_help_flag = true,
        disable_help_subcommand = true,
        subcommand_help_heading = "Komande",
        subcommand_value_name = "KOMANDA",
        next_help_heading = "Opcije",
        arg_required_else_help = true
    )]
    Config {
        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,

        #[command(subcommand)]
        action: ConfigCommand,
    },
}

#[derive(Debug, Subcommand)]
enum ConfigCommand {
    /// Putanja do config.toml (pravi ga sa podrazumevanim vrednostima ako ne postoji)
    #[command(help_template = HELP_TEMPLATE, override_usage = "ork config path", disable_help_flag = true, next_help_heading = "Opcije")]
    Path {
        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Prikaži vrednost podešavanja, npr. `default_permission` ili `apps.photocraft.control_port`
    #[command(help_template = HELP_TEMPLATE, override_usage = "ork config get <KLJUČ>", disable_help_flag = true, next_help_heading = "Opcije")]
    Get {
        /// Podešavanje, tačkasta putanja (npr. concurrency.global)
        #[arg(value_name = "KLJUČ", help_heading = "Argumenti")]
        key: String,

        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Promeni podešavanje; komentari u fajlu ostaju
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "ork config set <KLJUČ> <VREDNOST>",
        disable_help_flag = true,
        next_help_heading = "Opcije",
        after_help = "Primeri:\n  ork config set default_permission dangerous\n  ork config set concurrency.global 4\n  \
                      ork config set app_dirs /Applications,~/Applications\n  ork config set apps.photocraft.control_port 7878"
    )]
    Set {
        /// Podešavanje, tačkasta putanja (npr. apps.photocraft.control_port)
        #[arg(value_name = "KLJUČ", help_heading = "Argumenti")]
        key: String,

        /// Nova vrednost; liste kao a,b ili ["a", "b"]
        #[arg(value_name = "VREDNOST", help_heading = "Argumenti", allow_hyphen_values = true)]
        value: String,

        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = match cli.command {
        Some(Command::Config { action, .. }) => cmd_config(action),
        // `ork` alone shows what it is.
        None => Cli::command().print_help().map_err(|e| format!("ne mogu da ispišem pomoć: {e}")),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("greška: {e}");
            ExitCode::FAILURE
        }
    }
}

fn cmd_config(action: ConfigCommand) -> Result<(), String> {
    let paths = Paths::from_env().map_err(|e| e.to_string())?;
    match action {
        ConfigCommand::Path { .. } => {
            println!("{}", config::init(&paths).map_err(|e| e.to_string())?.display());
        }
        ConfigCommand::Get { key, .. } => match config::get(&paths, &key).map_err(|e| e.to_string())? {
            Some(value) => println!("{value}"),
            None => return Err(format!("„{key}“ nije postavljeno")),
        },
        ConfigCommand::Set { key, value, .. } => {
            config::set(&paths, &key, &value).map_err(|e| e.to_string())?;
            let shown = config::get(&paths, &key).map_err(|e| e.to_string())?.unwrap_or_default();
            println!("{key} = {shown}");
        }
    }
    Ok(())
}

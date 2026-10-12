//! `ork`: Orkestar from the terminal.
//!
//! ```text
//! ork daemon [--foreground | --stop | --status]
//! ork apps [--json]
//! ork config path
//! ork config get <KLJUČ>
//! ork config set <KLJUČ> <VREDNOST>
//! ```
//!
//! Every command except `ork daemon --foreground` is a client of `ork daemon`, which holds the
//! connections to the apps; it is started in the background when it is not running.

mod daemon_client;

use std::process::ExitCode;
use std::time::{Duration, Instant};

use clap::{ArgAction, CommandFactory, Parser, Subcommand};
use orkestar_core::paths::Paths;
use orkestar_daemon::{DaemonError, LockState, lock_state};
use orkestar_ipc::Client;
use orkestar_proto::ipc::{AppStatus, ChannelState, DaemonStatus};
use serde_json::{Value, json};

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
    /// Pozadinski proces koji drži veze sa aplikacijama (pokreće se sam kad zatreba)
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "ork daemon [--foreground | --stop | --status]",
        disable_help_flag = true,
        next_help_heading = "Opcije",
        after_help = "Bez opcija pokreće daemon u pozadini ako ne radi."
    )]
    Daemon {
        /// Radi u ovom terminalu (log i na stderr)
        #[arg(long, conflicts_with_all = ["stop", "status"])]
        foreground: bool,

        /// Zaustavi daemon
        #[arg(long, conflicts_with = "status")]
        stop: bool,

        /// Da li daemon radi i sa kojim podacima
        #[arg(long)]
        status: bool,

        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Zvanične ArtCraft aplikacije: gde su, koja verzija, da li rade i da li kanal odgovara
    #[command(help_template = HELP_TEMPLATE, override_usage = "ork apps [--json]", disable_help_flag = true, next_help_heading = "Opcije")]
    Apps {
        /// Ispiši kao JSON
        #[arg(long)]
        json: bool,

        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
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
        Some(Command::Daemon { foreground, stop, status, .. }) => cmd_daemon(foreground, stop, status),
        Some(Command::Apps { json, .. }) => cmd_apps(json),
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

/// The daemon for this `~/.orkestar`, started if needed.
fn daemon() -> Result<Client, String> {
    let paths = Paths::from_env().map_err(|e| e.to_string())?;
    let (client, _, _) = daemon_client::connect_or_start(&paths)?;
    Ok(client)
}

fn request(client: &Client, method: &str, params: Value) -> Result<Value, String> {
    client.request(method, params).map_err(|e| e.to_string())
}

fn cmd_apps(json: bool) -> Result<(), String> {
    let client = daemon()?;
    let value = request(&client, "apps.list", Value::Null)?;
    if json {
        println!("{}", serde_json::to_string_pretty(&value).map_err(|e| e.to_string())?);
        return Ok(());
    }
    let apps: Vec<AppStatus> = serde_json::from_value(value).map_err(|e| format!("neočekivan odgovor daemon-a: {e}"))?;
    for s in &apps {
        print!("{}", describe_app(s));
    }
    Ok(())
}

/// Two lines for an installed app (where, which version; running, channel, cli), one otherwise.
fn describe_app(s: &AppStatus) -> String {
    const INDENT: &str = "             ";
    let name = s.app.display_name();
    let cli = format!("{}-cli: {}", s.app, s.cli_version.as_deref().unwrap_or("nije instaliran"));
    let mut out = if s.installed {
        let running = s.pid.map_or_else(|| "ne".to_owned(), |pid| format!("da (pid {pid})"));
        let channel = match s.channel {
            ChannelState::Responds => "odgovara",
            ChannelState::NoAnswer => "ne odgovara",
            ChannelState::TokenMissing => "traži token, a Orkestar ga nema",
            ChannelState::TokenRejected => "odbija token",
        };
        let port = s.control_port.map_or_else(|| "?".to_owned(), |p| p.to_string());
        format!(
            "{name:<12} {}  {}\n{INDENT}radi: {running} · kanal {port}: {channel} · {cli}\n",
            s.version.as_deref().unwrap_or("verzija nepoznata"),
            s.path.as_deref().unwrap_or("")
        )
    } else if s.cli_version.is_some() {
        format!("{name:<12} nije instalirano · {cli}\n")
    } else {
        format!("{name:<12} nije instalirano\n")
    };
    if let Some(problem) = &s.problem {
        out.push_str(&format!("{INDENT}⚠ {problem}\n"));
    }
    out
}

fn cmd_config(action: ConfigCommand) -> Result<(), String> {
    let client = daemon()?;
    match action {
        ConfigCommand::Path { .. } => {
            let reply = request(&client, "config.path", Value::Null)?;
            println!("{}", reply["path"].as_str().unwrap_or_default());
        }
        ConfigCommand::Get { key, .. } => match request(&client, "config.get", json!({"key": key}))?["value"].as_str() {
            Some(value) => println!("{value}"),
            None => return Err(format!("„{key}“ nije postavljeno")),
        },
        ConfigCommand::Set { key, value, .. } => {
            let reply = request(&client, "config.set", json!({"key": key, "value": value}))?;
            println!("{key} = {}", reply["value"].as_str().unwrap_or_default());
        }
    }
    Ok(())
}

fn cmd_daemon(foreground: bool, stop: bool, status: bool) -> Result<(), String> {
    let paths = Paths::from_env().map_err(|e| e.to_string())?;
    if foreground {
        orkestar_daemon::init_logging(&paths).map_err(|e| e.to_string())?;
        return orkestar_daemon::run(paths, orkestar_daemon::builtin()).map_err(|e| match e {
            DaemonError::AlreadyRunning { .. } => format!("{e}; zaustavi ga sa `ork daemon --stop`"),
            e => e.to_string(),
        });
    }
    if status {
        return daemon_status(&paths);
    }
    if stop {
        return daemon_stop(&paths);
    }
    let (_, hello, started) = daemon_client::connect_or_start(&paths)?;
    if started {
        println!("daemon pokrenut (pid {})", hello.pid);
    } else {
        println!("daemon već radi (pid {})", hello.pid);
    }
    Ok(())
}

fn daemon_status(paths: &Paths) -> Result<(), String> {
    let Some((client, _)) = daemon_client::connect(paths)? else {
        return Err(match lock_state(paths) {
            LockState::Held { pid } => format!("daemon{} ne odgovara", pid.map(|p| format!(" (pid {p})")).unwrap_or_default()),
            LockState::Free => "daemon ne radi".to_owned(),
        });
    };
    let s: DaemonStatus = client.call("status", &json!({})).map_err(|e| e.to_string())?;
    let uptime = s.uptime_ms / 1000;
    println!("daemon radi");
    println!("  pid:        {}", s.pid);
    println!("  verzija:    {} (protokol {})", s.version, s.protocol);
    println!("  radi:       {} min {} s", uptime / 60, uptime % 60);
    println!("  socket:     {}", s.socket);
    println!("  podaci:     {}", s.home);
    println!("  veze:       {}", s.connections);
    Ok(())
}

fn daemon_stop(paths: &Paths) -> Result<(), String> {
    let Some((client, hello)) = daemon_client::connect(paths)? else {
        if let LockState::Held { pid } = lock_state(paths) {
            return Err(format!("daemon{} ne odgovara; zaustavi ga ručno", pid.map(|p| format!(" (pid {p})")).unwrap_or_default()));
        }
        println!("daemon ne radi");
        return Ok(());
    };
    request(&client, "shutdown", Value::Null)?;
    drop(client);
    // Done when it has let go of the lock (after removing its socket).
    let deadline = Instant::now() + daemon_client::HELLO_TIMEOUT;
    while lock_state(paths) != LockState::Free {
        if Instant::now() > deadline {
            return Err(format!("daemon (pid {}) se nije zaustavio za {} s", hello.pid, daemon_client::HELLO_TIMEOUT.as_secs()));
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    println!("daemon zaustavljen (pid {})", hello.pid);
    Ok(())
}

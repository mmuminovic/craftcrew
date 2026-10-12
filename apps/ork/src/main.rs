//! `ork`: Orkestar from the terminal.
//!
//! ```text
//! ork daemon [--foreground | --stop | --status]
//! ork apps [--json]
//! ork apps status <APP> [--json]
//! ork apps start <APP>
//! ork apps stop <APP> [--force]
//! ork apps restart <APP> [--yes] [--force]
//! ork apps always-on <APP> [--off]
//! ork app <APP> call <METHOD> [JSON]
//! ork app <APP> inspect
//! ork app <APP> screenshot [--out <FILE>] [--focus]
//! ork config path
//! ork config get <KLJUČ>
//! ork config set <KLJUČ> <VREDNOST>
//! ```
//!
//! Every command except `ork daemon --foreground` is a client of `ork daemon`, which holds the
//! connections to the apps; it is started in the background when it is not running.

/// `println!` that does not panic when stdout is closed (`ork app … inspect | head`): what no
/// one reads is dropped.
macro_rules! outln {
    ($($arg:tt)*) => {{
        use std::io::Write as _;
        let _ = writeln!(std::io::stdout(), $($arg)*);
    }};
}

/// `print!` without the panic, as [`outln!`].
macro_rules! out {
    ($($arg:tt)*) => {{
        use std::io::Write as _;
        let _ = write!(std::io::stdout(), $($arg)*);
    }};
}

mod daemon_client;

use std::io::{IsTerminal, Write as _};
use std::process::ExitCode;
use std::time::{Duration, Instant};

use clap::{ArgAction, CommandFactory, Parser, Subcommand};
use orkestar_core::paths::Paths;
use orkestar_daemon::{DaemonError, LockState, lock_state};
use orkestar_ipc::Client;
use orkestar_proto::CraftApp;
use orkestar_proto::ipc::{AlwaysOn, AppStarted, AppState, AppStatus, AppStopped, ChannelState, DaemonStatus, QuitHow};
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
    /// Zvanične ArtCraft aplikacije: spisak, pokretanje sa kanalom, zatvaranje
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "ork apps [--json] | ork apps <KOMANDA> <APLIKACIJA>",
        disable_help_flag = true,
        disable_help_subcommand = true,
        subcommand_help_heading = "Komande",
        subcommand_value_name = "KOMANDA",
        next_help_heading = "Opcije",
        after_help = "Bez komande prikazuje svih 6 aplikacija. Aplikacije: vectorcraft, photocraft, lightcraft, designcraft, effectcraft, filmcraft."
    )]
    Apps {
        /// Ispiši kao JSON
        #[arg(long)]
        json: bool,

        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,

        #[command(subcommand)]
        action: Option<AppsCommand>,
    },
    /// Zahtevi aplikaciji koja radi sa kontrolnim kanalom
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "ork app <APLIKACIJA> <KOMANDA>",
        disable_help_flag = true,
        disable_help_subcommand = true,
        subcommand_help_heading = "Komande",
        subcommand_value_name = "KOMANDA",
        next_help_heading = "Opcije",
        after_help = "Aplikacija mora da radi sa kanalom (`ork apps start <APLIKACIJA>`).\n\
                      Izmena se posle greške u prenosu ne šalje ponovo: proveri dokument pa odluči.\n\n\
                      Primeri:\n  ork app vectorcraft inspect\n  ork app vectorcraft screenshot --out snimak.png\n  \
                      ork app vectorcraft call engine.execute '{\"command\":\"file.new\",\"params\":{}}'"
    )]
    App {
        /// vectorcraft, photocraft, lightcraft, designcraft, effectcraft ili filmcraft
        #[arg(value_name = "APLIKACIJA", help_heading = "Argumenti")]
        app: String,

        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,

        #[command(subcommand)]
        action: AppCommand,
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
enum AppsCommand {
    /// Stanje jedne aplikacije
    #[command(help_template = HELP_TEMPLATE, override_usage = "ork apps status <APLIKACIJA> [--json]", disable_help_flag = true, next_help_heading = "Opcije")]
    Status {
        /// vectorcraft, photocraft, lightcraft, designcraft, effectcraft ili filmcraft
        #[arg(value_name = "APLIKACIJA", help_heading = "Argumenti")]
        app: String,
        /// Ispiši kao JSON
        #[arg(long)]
        json: bool,
        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Pokreni instaliranu aplikaciju sa kontrolnim kanalom (ili se prikači ako ga već ima)
    #[command(help_template = HELP_TEMPLATE, override_usage = "ork apps start <APLIKACIJA>", disable_help_flag = true, next_help_heading = "Opcije")]
    Start {
        /// vectorcraft, photocraft, lightcraft, designcraft, effectcraft ili filmcraft
        #[arg(value_name = "APLIKACIJA", help_heading = "Argumenti")]
        app: String,
        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Zatvori aplikaciju regularno (ona pita za čuvanje izmena)
    #[command(help_template = HELP_TEMPLATE, override_usage = "ork apps stop <APLIKACIJA> [--force]", disable_help_flag = true, next_help_heading = "Opcije")]
    Stop {
        /// vectorcraft, photocraft, lightcraft, designcraft, effectcraft ili filmcraft
        #[arg(value_name = "APLIKACIJA", help_heading = "Argumenti")]
        app: String,
        /// Pošalji SIGTERM umesto regularnog zatvaranja (nesačuvane izmene se gube)
        #[arg(long)]
        force: bool,
        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Zatvori aplikaciju regularno i pokreni je sa kontrolnim kanalom (traži potvrdu)
    #[command(help_template = HELP_TEMPLATE, override_usage = "ork apps restart <APLIKACIJA> [--yes] [--force]", disable_help_flag = true, next_help_heading = "Opcije")]
    Restart {
        /// vectorcraft, photocraft, lightcraft, designcraft, effectcraft ili filmcraft
        #[arg(value_name = "APLIKACIJA", help_heading = "Argumenti")]
        app: String,
        /// Bez pitanja (za skripte)
        #[arg(long)]
        yes: bool,
        /// Zatvori sa SIGTERM umesto regularno
        #[arg(long)]
        force: bool,
        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Uključi kanal i kad se aplikacija otvori iz Dock-a ili Finder-a (launchctl setenv)
    #[command(name = "always-on", help_template = HELP_TEMPLATE, override_usage = "ork apps always-on <APLIKACIJA> [--off]", disable_help_flag = true, next_help_heading = "Opcije")]
    AlwaysOn {
        /// vectorcraft, photocraft, lightcraft, designcraft, effectcraft ili filmcraft
        #[arg(value_name = "APLIKACIJA", help_heading = "Argumenti")]
        app: String,
        /// Isključi
        #[arg(long)]
        off: bool,
        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
}

#[derive(Debug, Subcommand)]
enum AppCommand {
    /// Pošalji metodu kontrolnog kanala (npr. engine.execute, ui.inspect, document.list)
    #[command(help_template = HELP_TEMPLATE, override_usage = "ork app <APLIKACIJA> call <METODA> [JSON] [--read]", disable_help_flag = true, next_help_heading = "Opcije")]
    Call {
        /// Metoda, npr. engine.execute
        #[arg(value_name = "METODA", help_heading = "Argumenti")]
        method: String,
        /// Parametri kao JSON objekat (podrazumevano {})
        #[arg(value_name = "JSON", help_heading = "Argumenti", allow_hyphen_values = true)]
        params: Option<String>,
        /// Metoda samo čita: posle greške u prenosu pokušaj još jednom
        #[arg(long)]
        read: bool,
        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Stanje interfejsa aplikacije (ui.inspect)
    #[command(help_template = HELP_TEMPLATE, override_usage = "ork app <APLIKACIJA> inspect", disable_help_flag = true, next_help_heading = "Opcije")]
    Inspect {
        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Snimak prozora aplikacije kao PNG (podrazumevano u ~/Orkestar/snimci)
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "ork app <APLIKACIJA> screenshot [--out <FAJL>] [--focus]",
        disable_help_flag = true,
        next_help_heading = "Opcije",
        after_help = "Prozor se ne podiže i ne uzima fokus, pa pokriven ili minimizovan prozor ne daje snimak; tada pomaže --focus."
    )]
    Screenshot {
        /// Gde da sačuva PNG
        #[arg(long, value_name = "FAJL")]
        out: Option<std::path::PathBuf>,
        /// Podigni prozor ispred ostalih pre snimanja (uzima fokus)
        #[arg(long)]
        focus: bool,
        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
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
        Some(Command::Apps { json, action: None, .. }) => cmd_apps(json),
        Some(Command::Apps { action: Some(action), .. }) => cmd_apps_action(action),
        Some(Command::App { app, action, .. }) => cmd_app(&app, action),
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
        outln!("{}", serde_json::to_string_pretty(&value).map_err(|e| e.to_string())?);
        return Ok(());
    }
    let apps: Vec<AppStatus> = serde_json::from_value(value).map_err(|e| format!("neočekivan odgovor daemon-a: {e}"))?;
    for s in &apps {
        out!("{}", describe_app(s));
    }
    Ok(())
}

fn parse_app(name: &str) -> Result<CraftApp, String> {
    name.trim().to_ascii_lowercase().parse::<CraftApp>().map_err(|e| e.to_string())
}

fn cmd_apps_action(action: AppsCommand) -> Result<(), String> {
    match action {
        AppsCommand::Status { app, json, .. } => {
            let app = parse_app(&app)?;
            let value = request(&daemon()?, "apps.status", json!({"app": app}))?;
            if json {
                outln!("{}", serde_json::to_string_pretty(&value).map_err(|e| e.to_string())?);
            } else {
                let s: AppStatus = serde_json::from_value(value).map_err(|e| e.to_string())?;
                out!("{}", describe_status(&s));
            }
        }
        AppsCommand::Start { app, .. } => {
            let app = parse_app(&app)?;
            let started: AppStarted = call(&daemon()?, "apps.start", json!({"app": app}))?;
            out!("{}", describe_started(&started, false));
        }
        AppsCommand::Stop { app, force, .. } => {
            let app = parse_app(&app)?;
            let stopped: AppStopped = call(&daemon()?, "apps.stop", json!({"app": app, "force": force}))?;
            outln!("{}", describe_stopped(&stopped));
        }
        AppsCommand::Restart { app, yes, force, .. } => {
            let app = parse_app(&app)?;
            let client = daemon()?;
            let status: AppStatus = call(&client, "apps.status", json!({"app": app}))?;
            let name = app.display_name();
            let pid = status.pid.unwrap_or(0);
            let question = match status.state {
                AppState::NotInstalled => return Err(format!("{name} nije instaliran")),
                AppState::NotRunning => None,
                AppState::RunningWithoutChannel => Some(format!(
                    "{name} radi bez kontrolnog kanala (pid {pid}). Zatvoriću ga regularno (moći ćete da sačuvate izmene) i pokrenuti sa kanalom. Nastaviti?"
                )),
                AppState::RunningWithChannel => {
                    Some(format!("{name} radi (pid {pid}). Zatvoriću ga regularno (moći ćete da sačuvate izmene) i ponovo pokrenuti. Nastaviti?"))
                }
            };
            if let (Some(q), false) = (question, yes)
                && !confirm(&q)?
            {
                return Err("otkazano".into());
            }
            let started: AppStarted = call(&client, "apps.restart", json!({"app": app, "confirmed": true, "force": force}))?;
            out!("{}", describe_started(&started, true));
        }
        AppsCommand::AlwaysOn { app, off, .. } => {
            let app = parse_app(&app)?;
            let result: AlwaysOn = call(&daemon()?, "apps.always_on", json!({"app": app, "on": !off}))?;
            let name = app.display_name();
            if result.on {
                outln!(
                    "{name}: kanal se uključuje i kad se aplikacija otvori iz Dock-a ili Finder-a (port {}).",
                    result.port.map_or_else(|| "?".to_owned(), |p| p.to_string())
                );
                outln!("Važi od sledećeg otvaranja; aplikacija koja već radi mora da se ponovo pokrene. Daemon to obnavlja posle restarta računara.");
                for (k, v) in &result.vars {
                    outln!("  launchctl setenv {k} {v}");
                }
            } else {
                outln!("{name}: kanal se više ne uključuje pri otvaranju iz Dock-a ili Finder-a.");
            }
        }
    }
    Ok(())
}

/// How long `ork app` waits for the daemon: an app has 55 s to answer, and a long PhotoCraft
/// job up to 10 minutes.
const APP_REQUEST_TIMEOUT: Duration = Duration::from_secs(11 * 60);

fn cmd_app(app: &str, action: AppCommand) -> Result<(), String> {
    let app = parse_app(app)?;
    let client = daemon()?.with_timeout(APP_REQUEST_TIMEOUT);
    match action {
        AppCommand::Call { method, params, read, .. } => {
            let params: Value = match params {
                Some(text) => serde_json::from_str(&text).map_err(|e| format!("parametri nisu ispravan JSON: {e}"))?,
                None => json!({}),
            };
            if !params.is_object() {
                return Err("parametri moraju biti JSON objekat, npr. '{\"command\":\"file.new\"}'".into());
            }
            let result = request(&client, "app.call", json!({"app": app, "method": method, "params": params, "read": read}))?;
            outln!("{}", serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?);
        }
        AppCommand::Inspect { .. } => {
            let result = request(&client, "app.inspect", json!({"app": app}))?;
            outln!("{}", serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?);
        }
        AppCommand::Screenshot { out, focus, .. } => {
            // The daemon has its own working directory.
            let out = match out {
                Some(p) if p.is_relative() => Some(std::env::current_dir().map_err(|e| e.to_string())?.join(p)),
                other => other,
            };
            let shot = request(&client, "app.screenshot", json!({"app": app, "out": out, "focus": focus})).map_err(|e| {
                // Only when the app itself could not take the picture.
                if focus || !e.contains("ui.screenshot") {
                    e
                } else {
                    format!("{e}\nako je prozor pokriven ili minimizovan: `ork app {app} screenshot --focus` ga podiže ispred ostalih (uzima fokus)")
                }
            })?;
            let path = shot["path"].as_str().unwrap_or("?");
            outln!("{path} ({}×{}, {} B)", shot["width"], shot["height"], shot["bytes"]);
        }
    }
    Ok(())
}

fn call<T: serde::de::DeserializeOwned>(client: &Client, method: &str, params: Value) -> Result<T, String> {
    serde_json::from_value(request(client, method, params)?).map_err(|e| format!("neočekivan odgovor daemon-a: {e}"))
}

/// Ask the user in the terminal; scripts must pass `--yes`.
fn confirm(question: &str) -> Result<bool, String> {
    if !std::io::stdin().is_terminal() {
        return Err(format!("{question}\npotrebna je potvrda: pokrenite u terminalu ili dodajte --yes"));
    }
    out!("{question} [d/N] ");
    std::io::stdout().flush().map_err(|e| e.to_string())?;
    let mut answer = String::new();
    std::io::stdin().read_line(&mut answer).map_err(|e| e.to_string())?;
    Ok(matches!(answer.trim().to_lowercase().as_str(), "d" | "da" | "y" | "yes"))
}

fn describe_started(s: &AppStarted, restarted: bool) -> String {
    let name = s.status.app.display_name();
    let pid = s.status.pid.map_or_else(|| "?".to_owned(), |p| p.to_string());
    let mut out = String::new();
    if s.port_changed {
        out.push_str(&format!("{name} dobija port {} (željeni je bio zauzet ili pripada drugoj aplikaciji; upisano u podešavanja)\n", s.port));
    }
    if s.attached {
        out.push_str(&format!("{name} već radi sa kanalom na portu {} (pid {pid}); Orkestar ga koristi\n", s.port));
    } else {
        let verb = if restarted { "ponovo pokrenut" } else { "pokrenut" };
        out.push_str(&format!("{name} {verb} sa kanalom na portu {} (pid {pid})\n", s.port));
    }
    out
}

fn describe_stopped(s: &AppStopped) -> String {
    let name = s.app.display_name();
    match s.how {
        None => format!("{name} ne radi"),
        Some(QuitHow::Channel) => format!("{name} zatvoren (preko kontrolnog kanala)"),
        Some(QuitHow::Os) => format!("{name} zatvoren (preko macOS-a)"),
        Some(QuitHow::Signal) => format!("{name} zaustavljen (SIGTERM)"),
    }
}

fn describe_status(s: &AppStatus) -> String {
    let name = s.app.display_name();
    let state = match s.state {
        AppState::NotInstalled => "nije instaliran".to_owned(),
        AppState::NotRunning => "ne radi".to_owned(),
        AppState::RunningWithoutChannel => format!("radi bez kontrolnog kanala (`ork apps restart {}` ga pokreće sa kanalom)", s.app),
        AppState::RunningWithChannel => "radi sa kanalom".to_owned(),
    };
    let mut out = format!("{name}: {state}\n");
    if let Some(v) = &s.version {
        out.push_str(&format!("  verzija:  {v}\n"));
    }
    if let Some(p) = &s.path {
        out.push_str(&format!("  putanja:  {p}\n"));
    }
    if let Some(pid) = s.pid {
        out.push_str(&format!("  pid:      {pid}\n"));
    }
    if let Some(port) = s.control_port {
        out.push_str(&format!("  kanal:    {port} ({})\n", channel_text(s.channel)));
    }
    out.push_str(&format!("  {}-cli: {}\n", s.app, s.cli_version.as_deref().unwrap_or("nije instaliran")));
    if let Some(problem) = &s.problem {
        out.push_str(&format!("  ⚠ {problem}\n"));
    }
    out
}

fn channel_text(channel: ChannelState) -> &'static str {
    match channel {
        ChannelState::Responds => "odgovara",
        ChannelState::NoAnswer => "ne odgovara",
        ChannelState::TokenMissing => "traži token, a Orkestar ga nema",
        ChannelState::TokenRejected => "odbija token",
    }
}

/// Two lines for an installed app (where, which version; running, channel, cli), one otherwise.
fn describe_app(s: &AppStatus) -> String {
    const INDENT: &str = "             ";
    let name = s.app.display_name();
    let cli = format!("{}-cli: {}", s.app, s.cli_version.as_deref().unwrap_or("nije instaliran"));
    let mut out = if s.installed {
        let running = s.pid.map_or_else(|| "ne".to_owned(), |pid| format!("da (pid {pid})"));
        let channel = channel_text(s.channel);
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
            outln!("{}", reply["path"].as_str().unwrap_or_default());
        }
        ConfigCommand::Get { key, .. } => match request(&client, "config.get", json!({"key": key}))?["value"].as_str() {
            Some(value) => outln!("{value}"),
            None => return Err(format!("„{key}“ nije postavljeno")),
        },
        ConfigCommand::Set { key, value, .. } => {
            let reply = request(&client, "config.set", json!({"key": key, "value": value}))?;
            outln!("{key} = {}", reply["value"].as_str().unwrap_or_default());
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
        outln!("daemon pokrenut (pid {})", hello.pid);
    } else {
        outln!("daemon već radi (pid {})", hello.pid);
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
    outln!("daemon radi");
    outln!("  pid:        {}", s.pid);
    outln!("  verzija:    {} (protokol {})", s.version, s.protocol);
    outln!("  radi:       {} min {} s", uptime / 60, uptime % 60);
    outln!("  socket:     {}", s.socket);
    outln!("  podaci:     {}", s.home);
    outln!("  veze:       {}", s.connections);
    Ok(())
}

fn daemon_stop(paths: &Paths) -> Result<(), String> {
    let Some((client, hello)) = daemon_client::connect(paths)? else {
        if let LockState::Held { pid } = lock_state(paths) {
            return Err(format!("daemon{} ne odgovara; zaustavi ga ručno", pid.map(|p| format!(" (pid {p})")).unwrap_or_default()));
        }
        outln!("daemon ne radi");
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
    outln!("daemon zaustavljen (pid {})", hello.pid);
    Ok(())
}

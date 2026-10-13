//! `ork`: Orkestar from the terminal.
//!
//! ```text
//! ork run "<prompt>" [--apps a,b | --all] [--mode per_app|single] [--agent claude|codex|both] [--input <fajl>] [--permissions … | --read-only | --dangerously-skip-permissions] [--max-turns n] [--model m] [--detach] [-f prompt.md]
//! ork tasks [--state <STANJE>] [--app <APLIKACIJA>] [--limit <N>] [--json]
//! ork show <ID> [--json]
//! ork attach <ID|SERIJA>
//! ork continue <ID> "<prompt>" [-f <FAJL>] [--detach]
//! ork cancel <ID> | --all
//! ork open <ID>
//! ork transfer <OD> <DO> --format <FORMAT> --as place|open [--name <IME>] [--with-agent] [--agent claude|codex] [IZBOR REŽIMA] [--detach]
//! ork razmena clean --older-than <DANI> [--yes] [--json]
//! ork recipe list [--json]
//! ork recipe show <IME|FAJL>
//! ork recipe run <IME|FAJL> [--var <K=V>]… [IZBOR REŽIMA] [--dry-run] [--detach]
//! ork recipe runs [--limit <N>] [--json]
//! ork recipe resume <ID> [--detach]
//! ork recipe pick <ID> <KORAK>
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
//! ork app <APP> commands [--filter <TEXT>] [--version <V>] [--refresh] [--json]
//! ork app <APP> diff <OLD> <NEW> [--json]
//! ork updates [--refresh] [--json]
//! ork install <APP> [--yes]
//! ork update <APP> | --all [--yes]
//! ork install-cli <APP> [--yes]
//! ork rollback <APP> [--yes]
//! ork doctor [--json]
//! ork mcp --task <ID>
//! ork approvals [--all] [--watch] [--json]
//! ork approve <ID> [--deny | --always]
//! ork permissions [--app <APP>]… [--permissions <REŽIM> | --read-only | --dangerously-skip-permissions] [--json]
//! ork audit [--dangerous] [--limit <N>] [--json]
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

mod approval_prompt;
mod daemon_client;
mod mcp_bridge;
mod permission_args;
mod recipe_cmd;
mod run;
mod tasks_cmd;
mod transfer_cmd;

use std::io::{IsTerminal, Write as _};
use std::process::ExitCode;
use std::time::{Duration, Instant};

use clap::{ArgAction, CommandFactory, Parser, Subcommand};
use orkestar_core::paths::Paths;
use orkestar_daemon::{DaemonError, LockState, lock_state};
use orkestar_ipc::Client;
use orkestar_proto::ipc::{
    AgentLogin, AgentStatus, AlwaysOn, AppCommands, AppStarted, AppState, AppStatus, AppStopped, AppUpdate, AuditRecord, ChannelState, CommandInfo,
    CommandsDiff, DaemonStatus, DoctorReport, InstallDone, InstallPlan, QuitHow, ResolvedPermission, UpdateState,
};
use orkestar_proto::{CommandKind, CraftApp, InstallAction};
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
    /// Pokreni agenta: jedan prompt u jednu ili više aplikacija
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "ork run \"<PROMPT>\" [--apps <A,B> | --all] [--mode per_app|single] [--agent claude|codex|both] [--input <FAJL>] [IZBOR REŽIMA] [--max-turns <N>] [--model <M>] [--detach] [-f <FAJL>]",
        disable_help_flag = true,
        next_help_heading = "Opcije",
        after_help = RUN_HELP
    )]
    Run {
        /// Šta agent treba da uradi (ili -f FAJL, ili preko stdin-a)
        #[arg(value_name = "PROMPT", help_heading = "Argumenti")]
        prompt: Option<String>,
        /// Prompt iz fajla
        #[arg(short = 'f', long = "file", value_name = "FAJL")]
        file: Option<std::path::PathBuf>,
        /// Aplikacije, odvojene zarezom (vectorcraft,photocraft)
        #[arg(long, value_name = "A,B", value_delimiter = ',', conflicts_with = "all")]
        apps: Vec<String>,
        /// Sve instalirane aplikacije
        #[arg(long)]
        all: bool,
        /// per_app (agent po aplikaciji, istovremeno) ili single (jedan agent za sve)
        #[arg(long, value_name = "NAČIN")]
        mode: Option<String>,
        /// claude, codex ili both (oba, svaki u headless sesiji; podrazumevano default_agent)
        #[arg(long, value_name = "AGENT")]
        agent: Option<String>,
        /// Fajl čiju kopiju dobija svaki zadatak, u svom folderu (uz --agent both: svaki agent svoju)
        #[arg(long, value_name = "FAJL")]
        input: Option<std::path::PathBuf>,
        #[command(flatten)]
        permission: permission_args::PermissionArgs,
        /// Najviše koraka agenta
        #[arg(long, value_name = "N")]
        max_turns: Option<u32>,
        /// Model (za Claude `--model`, za Codex `-m`); podrazumevano model CLI-ja
        #[arg(long, value_name = "MODEL")]
        model: Option<String>,
        /// Samo pokreni i vrati ID serije
        #[arg(long)]
        detach: bool,
        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Prenesi aktivni dokument jedne aplikacije u drugu (bez AI, ili uz agenta)
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "ork transfer <OD> <DO> --format <FORMAT> --as place|open [--name <IME>] [--with-agent] [--agent claude|codex] [IZBOR REŽIMA] [--detach]",
        disable_help_flag = true,
        next_help_heading = "Opcije",
        after_help = TRANSFER_HELP
    )]
    Transfer {
        /// Aplikacija iz koje se izvozi aktivni dokument
        #[arg(value_name = "OD", help_heading = "Argumenti")]
        from: String,
        /// Aplikacija u koju ide
        #[arg(value_name = "DO", help_heading = "Argumenti")]
        to: String,
        /// Format izvoza, kako ga izvorna aplikacija zove (png, jpg, svg, pdf, …)
        #[arg(long, value_name = "FORMAT")]
        format: String,
        /// place: postavi u aktivni dokument; open: otvori kao novi dokument
        #[arg(long = "as", value_name = "NAČIN")]
        as_: String,
        /// Ime fajla u ~/Orkestar/razmena umesto <dokument>-<vreme>; snimanje preko postojećeg je rizično
        #[arg(long, value_name = "IME")]
        name: Option<String>,
        /// Neka prenos uradi agent (jedan agent za obe aplikacije)
        #[arg(long)]
        with_agent: bool,
        /// claude ili codex, kad prenos radi agent (podrazumevano default_agent)
        #[arg(long, value_name = "AGENT")]
        agent: Option<String>,
        #[command(flatten)]
        permission: permission_args::PermissionArgs,
        /// Samo pokreni i vrati ID zadatka
        #[arg(long)]
        detach: bool,
        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Recepti: kombinacije koraka kroz više aplikacija
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "ork recipe <KOMANDA>",
        disable_help_flag = true,
        disable_help_subcommand = true,
        subcommand_help_heading = "Komande",
        subcommand_value_name = "KOMANDA",
        next_help_heading = "Opcije",
        arg_required_else_help = true,
        after_help = "Ugrađeni recepti su u Orkestru; svoje stavi u ~/.orkestar/recipes/<ime>.toml (isto ime zamenjuje ugrađeni).\n\
                      Šema za dopunjavanje u editoru: recipes/schema.json."
    )]
    Recipe {
        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,

        #[command(subcommand)]
        action: RecipeCommand,
    },
    /// Folder za razmenu između aplikacija (~/Orkestar/razmena)
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "ork razmena clean --older-than <DANI> [--yes] [--json]",
        disable_help_flag = true,
        disable_help_subcommand = true,
        subcommand_help_heading = "Komande",
        subcommand_value_name = "KOMANDA",
        next_help_heading = "Opcije",
        arg_required_else_help = true
    )]
    Razmena {
        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,

        #[command(subcommand)]
        action: RazmenaCommand,
    },
    /// Zadaci, najnoviji prvi
    #[command(help_template = HELP_TEMPLATE, override_usage = "ork tasks [--state <STANJE>] [--app <APLIKACIJA>] [--limit <N>] [--json]", disable_help_flag = true, next_help_heading = "Opcije")]
    Tasks {
        /// queued, running, waiting_approval, done, failed, limited ili cancelled
        #[arg(long, value_name = "STANJE")]
        state: Option<String>,
        /// Samo zadaci ove aplikacije
        #[arg(long, value_name = "APLIKACIJA")]
        app: Option<String>,
        /// Najviše ovoliko zadataka
        #[arg(long, value_name = "N", default_value_t = 30)]
        limit: u32,
        /// Ispiši kao JSON
        #[arg(long)]
        json: bool,
        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Sve o jednom zadatku: prompt, aplikacije, agent, režim, stanje, završni tekst, snimci, fajlovi
    #[command(help_template = HELP_TEMPLATE, override_usage = "ork show <ID> [--json]", disable_help_flag = true, next_help_heading = "Opcije", after_help = TASK_ID_HELP)]
    Show {
        /// ID zadatka (dovoljan je jedinstven početak)
        #[arg(value_name = "ID", help_heading = "Argumenti")]
        id: String,
        /// Ispiši kao JSON
        #[arg(long)]
        json: bool,
        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Prati zadatak ili celu seriju uživo
    #[command(help_template = HELP_TEMPLATE, override_usage = "ork attach <ID|SERIJA>", disable_help_flag = true, next_help_heading = "Opcije", after_help = TASK_ID_HELP)]
    Attach {
        /// ID zadatka ili serije (`ork run --detach` ispisuje seriju)
        #[arg(value_name = "ID|SERIJA", help_heading = "Argumenti")]
        what: String,
        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Nastavi razgovor sa istim agentom: ista sesija, isti folder zadatka
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "ork continue <ID> \"<PROMPT>\" [-f <FAJL>] [--detach]",
        disable_help_flag = true,
        next_help_heading = "Opcije",
        after_help = "Claude nastavlja sa --resume <sesija>, Codex sa exec resume <sesija>. Nastavak je nov zadatak\n\
                      (`ork show` prikazuje oba), u istom folderu ~/Orkestar/zadaci/<ID>/."
    )]
    Continue {
        /// ID zadatka koji se nastavlja (dovoljan je jedinstven početak)
        #[arg(value_name = "ID", help_heading = "Argumenti")]
        id: String,
        /// Šta dalje (ili -f FAJL, ili preko stdin-a)
        #[arg(value_name = "PROMPT", help_heading = "Argumenti")]
        prompt: Option<String>,
        /// Prompt iz fajla
        #[arg(short = 'f', long = "file", value_name = "FAJL")]
        file: Option<std::path::PathBuf>,
        /// Samo pokreni i vrati ID
        #[arg(long)]
        detach: bool,
        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Otkaži zadatak (ili sve sa --all); agent koji radi se zaustavlja
    #[command(help_template = HELP_TEMPLATE, override_usage = "ork cancel <ID> | --all", disable_help_flag = true, next_help_heading = "Opcije", after_help = TASK_ID_HELP)]
    Cancel {
        /// ID zadatka (dovoljan je jedinstven početak)
        #[arg(value_name = "ID", help_heading = "Argumenti", required_unless_present = "all", conflicts_with = "all")]
        id: Option<String>,
        /// Svi zadaci koji rade ili čekaju
        #[arg(long)]
        all: bool,
        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Otvori folder zadatka u Finder-u
    #[command(help_template = HELP_TEMPLATE, override_usage = "ork open <ID>", disable_help_flag = true, next_help_heading = "Opcije", after_help = TASK_ID_HELP)]
    Open {
        /// ID zadatka (dovoljan je jedinstven početak)
        #[arg(value_name = "ID", help_heading = "Argumenti")]
        id: String,
        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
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
    /// Zvanična izdanja: instalirana i najnovija verzija svih 6 aplikacija
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "ork updates [--refresh] [--json]",
        disable_help_flag = true,
        next_help_heading = "Opcije",
        after_help = "Izdanja su na github.com/storytold/<aplikacija>/releases. Orkestar ih proverava najviše na\n\
                      `updates.check_every_hours` sati (GitHub bez prijave dozvoljava 60 upita na sat), a ako\n\
                      provera ne uspe, prikazuje poslednje poznato stanje."
    )]
    Updates {
        /// Proveri odmah, bez keša
        #[arg(long)]
        refresh: bool,
        /// Ispiši kao JSON
        #[arg(long)]
        json: bool,
        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Instaliraj najnovije zvanično izdanje aplikacije koja nije instalirana (i njen <app>-cli)
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "ork install <APLIKACIJA> [--yes]",
        disable_help_flag = true,
        next_help_heading = "Opcije",
        after_help = INSTALL_HELP
    )]
    Install {
        /// vectorcraft, photocraft, lightcraft, designcraft, effectcraft ili filmcraft
        #[arg(value_name = "APLIKACIJA", help_heading = "Argumenti")]
        app: String,
        /// Bez pitanja (za skripte)
        #[arg(long)]
        yes: bool,
        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Ažuriraj instaliranu aplikaciju i njen <app>-cli na najnovije zvanično izdanje
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "ork update <APLIKACIJA> | --all [--yes]",
        disable_help_flag = true,
        next_help_heading = "Opcije",
        after_help = INSTALL_HELP
    )]
    Update {
        /// vectorcraft, photocraft, lightcraft, designcraft, effectcraft ili filmcraft
        #[arg(value_name = "APLIKACIJA", help_heading = "Argumenti", required_unless_present = "all", conflicts_with = "all")]
        app: Option<String>,
        /// Sve instalirane aplikacije za koje ima novo izdanje
        #[arg(long)]
        all: bool,
        /// Bez pitanja (za skripte)
        #[arg(long)]
        yes: bool,
        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Instaliraj <app>-cli iz izdanja instalirane verzije aplikacije
    #[command(
        name = "install-cli",
        help_template = HELP_TEMPLATE,
        override_usage = "ork install-cli <APLIKACIJA> [--yes]",
        disable_help_flag = true,
        next_help_heading = "Opcije",
        after_help = INSTALL_HELP
    )]
    InstallCli {
        /// vectorcraft, photocraft, lightcraft, designcraft, effectcraft ili filmcraft
        #[arg(value_name = "APLIKACIJA", help_heading = "Argumenti")]
        app: String,
        /// Bez pitanja (za skripte)
        #[arg(long)]
        yes: bool,
        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Vrati prethodnu verziju aplikacije iz ~/.orkestar/stare-verzije
    #[command(help_template = HELP_TEMPLATE, override_usage = "ork rollback <APLIKACIJA> [--yes]", disable_help_flag = true, next_help_heading = "Opcije")]
    Rollback {
        /// vectorcraft, photocraft, lightcraft, designcraft, effectcraft ili filmcraft
        #[arg(value_name = "APLIKACIJA", help_heading = "Argumenti")]
        app: String,
        /// Bez pitanja (za skripte)
        #[arg(long)]
        yes: bool,
        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Provera: agenti prijavljeni preko pretplate, aplikacije i ažuriranja
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "ork doctor [--json]",
        disable_help_flag = true,
        next_help_heading = "Opcije",
        after_help = "Claude Code mora biti prijavljen preko claude.ai (Pro/Max), a Codex preko ChatGPT naloga;\n\
                      Orkestar nikad ne koristi API ključeve. Ažuriranja su iz keša (`ork updates` proverava\n\
                      ponovo). Izlazni kod je 1 ako neki agent ne može da radi preko pretplate."
    )]
    Doctor {
        /// Ispiši kao JSON
        #[arg(long)]
        json: bool,
        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// MCP server za agenta zadatka (Orkestar MCP hub preko stdio); pokreće ga agent, ne korisnik
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "ork mcp --task <ID>",
        disable_help_flag = true,
        next_help_heading = "Opcije",
        after_help = "JSON-RPC 2.0 na stdin/stdout: tools/list i tools/call idu daemon-u (hub.list, hub.call). Alati važe samo za aplikacije zadatka."
    )]
    Mcp {
        /// Zadatak čijem agentu se služi
        #[arg(long = "task", value_name = "ID")]
        task: String,
        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Zahtevi za odobrenje rizičnih radnji (gašenje, zatvaranje bez čuvanja, snimanje preko fajla, brisanje…)
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "ork approvals [--all] [--watch] [--json]",
        disable_help_flag = true,
        next_help_heading = "Opcije",
        after_help = "Agent čeka odgovor do `approval_timeout_s` sekundi, pa se radnja odbija.\n\
                      Odgovor: `ork approve <ID>` (dozvoli), `--deny` (odbij), `--always` (dozvoli istu radnju u istoj aplikaciji do kraja zadatka).\n\
                      Sa --watch u terminalu pita za svaki zahtev: d (dozvoli), n (odbij), u (uvek za ovaj zadatak)."
    )]
    Approvals {
        /// I rešeni zahtevi, ne samo oni koji čekaju
        #[arg(long)]
        all: bool,
        /// Prati nove zahteve; u terminalu pita za svaki
        #[arg(long, conflicts_with_all = ["all", "json"])]
        watch: bool,
        /// Ispiši kao JSON
        #[arg(long)]
        json: bool,
        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Odgovori na zahtev za odobrenje: dozvoli (podrazumevano), odbij ili dozvoli do kraja zadatka
    #[command(help_template = HELP_TEMPLATE, override_usage = "ork approve <ID> [--deny | --always]", disable_help_flag = true, next_help_heading = "Opcije")]
    Approve {
        /// Broj zahteva (`ork approvals`)
        #[arg(value_name = "ID", help_heading = "Argumenti")]
        id: i64,
        /// Odbij
        #[arg(long, conflicts_with = "always")]
        deny: bool,
        /// Dozvoli istu radnju u istoj aplikaciji do kraja zadatka
        #[arg(long)]
        always: bool,
        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Koji režim dozvola bi važio za zadatak i odakle dolazi
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "ork permissions [--app <APLIKACIJA>]… [--permissions <REŽIM> | --read-only | --dangerously-skip-permissions] [--json]",
        disable_help_flag = true,
        next_help_heading = "Opcije",
        after_help = PERMISSIONS_HELP
    )]
    Permissions {
        /// Aplikacija zadatka (može više puta)
        #[arg(long = "app", value_name = "APLIKACIJA")]
        apps: Vec<String>,
        #[command(flatten)]
        choice: permission_args::PermissionArgs,
        /// Ispiši kao JSON
        #[arg(long)]
        json: bool,
        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Audit: rad u dangerous režimu, instalacije, ažuriranja i vraćanja verzija
    #[command(help_template = HELP_TEMPLATE, override_usage = "ork audit [--dangerous] [--limit <N>] [--json]", disable_help_flag = true, next_help_heading = "Opcije")]
    Audit {
        /// Samo pokretanja u režimu Dangerously skip permissions
        #[arg(long)]
        dangerous: bool,
        /// Najviše ovoliko zapisa, najnoviji prvi
        #[arg(long, value_name = "N", default_value_t = 50)]
        limit: u32,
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
    /// Komande koje instalirana verzija ume, razvrstane na čitanje, izmenu i rizične
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "ork app <APLIKACIJA> commands [--filter <TEKST>] [--version <VERZIJA>] [--refresh] [--json]",
        disable_help_flag = true,
        next_help_heading = "Opcije",
        after_help = "Spisak daje sama aplikacija (engine.commands). Orkestar ga čita kad se poveže sa\n\
                      aplikacijom i čuva po verziji, pa se vidi i kad aplikacija ne radi."
    )]
    Commands {
        /// Samo komande čiji id ili naziv sadrži ovaj tekst
        #[arg(long, value_name = "TEKST")]
        filter: Option<String>,
        /// Druga sačuvana verzija (podrazumevano instalirana)
        #[arg(long, value_name = "VERZIJA")]
        version: Option<String>,
        /// Pročitaj spisak ponovo iz aplikacije (mora da radi sa kanalom)
        #[arg(long)]
        refresh: bool,
        /// Ispiši kao JSON
        #[arg(long)]
        json: bool,
        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Šta je novo: komande dodate, uklonjene i promenjene između dve sačuvane verzije
    #[command(help_template = HELP_TEMPLATE, override_usage = "ork app <APLIKACIJA> diff <STARA> <NOVA> [--json]", disable_help_flag = true, next_help_heading = "Opcije")]
    Diff {
        /// Starija verzija, npr. 0.8.0
        #[arg(value_name = "STARA", help_heading = "Argumenti")]
        old: String,
        /// Novija verzija, npr. 0.9.0
        #[arg(value_name = "NOVA", help_heading = "Argumenti")]
        new: String,
        /// Ispiši kao JSON
        #[arg(long)]
        json: bool,
        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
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
enum RecipeCommand {
    /// Ugrađeni i tvoji recepti
    #[command(help_template = HELP_TEMPLATE, override_usage = "ork recipe list [--json]", disable_help_flag = true, next_help_heading = "Opcije")]
    List {
        /// Ispiši kao JSON
        #[arg(long)]
        json: bool,
        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Šta recept radi: promenljive, koraci, provera
    #[command(help_template = HELP_TEMPLATE, override_usage = "ork recipe show <IME|FAJL>", disable_help_flag = true, next_help_heading = "Opcije")]
    Show {
        /// Ime recepta ili putanja do .toml fajla
        #[arg(value_name = "IME|FAJL", help_heading = "Argumenti")]
        recipe: String,
        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Pokreni recept (ili samo prikaži korake sa --dry-run)
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "ork recipe run <IME|FAJL> [--var <K=V>]… [IZBOR REŽIMA] [--dry-run] [--detach]",
        disable_help_flag = true,
        next_help_heading = "Opcije",
        after_help = "Izabrani režim (--permissions, --read-only, --dangerously-skip-permissions) zamenjuje režim svih koraka.\n\n\
                      Primeri:\n  ork recipe run raw-do-pdf --var foto=~/Pictures/koncert.raw --dry-run\n  ork recipe run ./moj-recept.toml --yolo"
    )]
    Run {
        /// Ime recepta ili putanja do .toml fajla
        #[arg(value_name = "IME|FAJL", help_heading = "Argumenti")]
        recipe: String,
        /// Promenljiva recepta, ime=vrednost (može više puta)
        #[arg(long = "var", value_name = "K=V")]
        vars: Vec<String>,
        #[command(flatten)]
        permission: permission_args::PermissionArgs,
        /// Samo prikaži razrešene korake, aplikacije, promptove i režime; ništa ne pokreći
        #[arg(long)]
        dry_run: bool,
        /// Samo pokreni i vrati ID
        #[arg(long)]
        detach: bool,
        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Pokretanja recepata, najnovija prva
    #[command(help_template = HELP_TEMPLATE, override_usage = "ork recipe runs [--limit <N>] [--json]", disable_help_flag = true, next_help_heading = "Opcije")]
    Runs {
        /// Najviše ovoliko
        #[arg(long, value_name = "N", default_value_t = 20)]
        limit: u32,
        /// Ispiši kao JSON
        #[arg(long)]
        json: bool,
        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Izaberi rezultat jednog koraka (npr. posle „bolji od dva“) i otvori ga u aplikaciji
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "ork recipe pick <ID> <KORAK>",
        disable_help_flag = true,
        next_help_heading = "Opcije",
        after_help = "Rezultat izabranog koraka (`rezultat.*` u folderu njegovog zadatka) otvara se kao novi dokument u\n\
                      aplikaciji sa prozorom. Primer: ork recipe pick k3x9p2 b"
    )]
    Pick {
        /// ID pokretanja (`ork recipe runs`)
        #[arg(value_name = "ID", help_heading = "Argumenti")]
        id: String,
        /// Korak čiji rezultat biraš (u receptu bolji-od-dva: a ili b)
        #[arg(value_name = "KORAK", help_heading = "Argumenti")]
        step: String,
        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Ponovo pokreni neuspele i neizvršene korake jednog pokretanja
    #[command(help_template = HELP_TEMPLATE, override_usage = "ork recipe resume <ID> [--detach]", disable_help_flag = true, next_help_heading = "Opcije")]
    Resume {
        /// ID pokretanja (`ork recipe runs`)
        #[arg(value_name = "ID", help_heading = "Argumenti")]
        id: String,
        /// Samo pokreni
        #[arg(long)]
        detach: bool,
        /// Prikaži pomoć
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
}

#[derive(Debug, Subcommand)]
enum RazmenaCommand {
    /// Obriši fajlove starije od zadatog broja dana (uz potvrdu); Orkestar ih sam nikad ne briše
    #[command(help_template = HELP_TEMPLATE, override_usage = "ork razmena clean --older-than <DANI> [--yes] [--json]", disable_help_flag = true, next_help_heading = "Opcije")]
    Clean {
        /// Starost u danima (npr. 30)
        #[arg(long, value_name = "DANI")]
        older_than: String,
        /// Bez pitanja (za skripte)
        #[arg(long)]
        yes: bool,
        /// Ispiši kao JSON
        #[arg(long)]
        json: bool,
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
        Some(Command::Run { prompt, file, apps, all, mode, agent, input, permission, max_turns, model, detach, .. }) => {
            cmd_run(prompt, file, apps, all, mode, agent, input, &permission, max_turns, model, detach)
        }
        Some(Command::Transfer { from, to, format, as_, name, with_agent, agent, permission, detach, .. }) => {
            cmd_transfer(&from, &to, format, &as_, name, with_agent, agent, &permission, detach)
        }
        Some(Command::Recipe { action, .. }) => cmd_recipe(action),
        Some(Command::Razmena { action: RazmenaCommand::Clean { older_than, yes, json, .. }, .. }) => {
            transfer_cmd::parse_days(&older_than).and_then(|days| daemon().and_then(|c| transfer_cmd::clean(&c, days, yes, json)))
        }
        Some(Command::Daemon { foreground, stop, status, .. }) => cmd_daemon(foreground, stop, status),
        Some(Command::Apps { json, action: None, .. }) => cmd_apps(json),
        Some(Command::Apps { action: Some(action), .. }) => cmd_apps_action(action),
        Some(Command::App { app, action, .. }) => cmd_app(&app, action),
        Some(Command::Updates { refresh, json, .. }) => cmd_updates(refresh, json),
        Some(Command::Install { app, yes, .. }) => parse_app(&app).and_then(|app| cmd_install(&[app], InstallAction::Install, yes)),
        Some(Command::Update { app: Some(app), yes, .. }) => parse_app(&app).and_then(|app| cmd_install(&[app], InstallAction::Update, yes)),
        Some(Command::Update { app: None, yes, .. }) => cmd_update_all(yes),
        Some(Command::InstallCli { app, yes, .. }) => parse_app(&app).and_then(|app| cmd_install(&[app], InstallAction::InstallCli, yes)),
        Some(Command::Rollback { app, yes, .. }) => parse_app(&app).and_then(|app| cmd_install(&[app], InstallAction::Rollback, yes)),
        Some(Command::Doctor { json, .. }) => cmd_doctor(json),
        Some(Command::Tasks { state, app, limit, json, .. }) => cmd_tasks(state, app, limit, json),
        Some(Command::Show { id, json, .. }) => daemon().and_then(|c| tasks_cmd::show(&c, &id, json)),
        Some(Command::Attach { what, .. }) => daemon().and_then(|c| tasks_cmd::attach(&c.with_timeout(APP_REQUEST_TIMEOUT), &what)),
        Some(Command::Continue { id, prompt, file, detach, .. }) => run::read_prompt(prompt, file.as_deref())
            .and_then(|prompt| daemon().and_then(|c| tasks_cmd::continue_task(&c.with_timeout(APP_REQUEST_TIMEOUT), &id, &prompt, detach))),
        Some(Command::Cancel { id, .. }) => daemon().and_then(|c| tasks_cmd::cancel(&c, id.as_deref())),
        Some(Command::Open { id, .. }) => daemon().and_then(|c| tasks_cmd::open(&c, &id)),
        Some(Command::Approvals { watch: true, .. }) => daemon().and_then(|c| approval_prompt::watch(&c, None)),
        Some(Command::Approvals { all, json, .. }) => cmd_approvals(all, json),
        Some(Command::Approve { id, deny, always, .. }) => cmd_approve(id, deny, always),
        Some(Command::Mcp { task, .. }) => daemon().and_then(|c| mcp_bridge::serve(c.with_timeout(APP_REQUEST_TIMEOUT), &task)),
        Some(Command::Permissions { apps, choice, json, .. }) => cmd_permissions(&apps, &choice, json),
        Some(Command::Audit { dangerous, limit, json, .. }) => cmd_audit(dangerous, limit, json),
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
        AppCommand::Commands { filter, version, refresh, json, .. } => {
            let value = request(&client, "app.commands", json!({"app": app, "version": version, "filter": filter, "refresh": refresh}))?;
            if json {
                outln!("{}", serde_json::to_string_pretty(&value).map_err(|e| e.to_string())?);
            } else {
                let list: AppCommands = serde_json::from_value(value).map_err(|e| format!("neočekivan odgovor daemon-a: {e}"))?;
                out!("{}", describe_commands(&list, filter.as_deref()));
            }
        }
        AppCommand::Diff { old, new, json, .. } => {
            let value = request(&client, "app.diff", json!({"app": app, "old": old, "new": new}))?;
            if json {
                outln!("{}", serde_json::to_string_pretty(&value).map_err(|e| e.to_string())?);
            } else {
                let diff: CommandsDiff = serde_json::from_value(value).map_err(|e| format!("neočekivan odgovor daemon-a: {e}"))?;
                out!("{}", describe_diff(&diff));
            }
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

/// `n` with the Serbian form that goes with it: `forms` for 1, for 2–4 and for the rest
/// (`1 komanda`, `3 komande`, `12 komandi`).
fn count(n: usize, forms: [&str; 3]) -> String {
    let [one, few, many] = forms;
    let form = match (n % 10, n % 100) {
        (_, 11..=14) => many,
        (1, _) => one,
        (2..=4, _) => few,
        _ => many,
    };
    format!("{n} {form}")
}

const COMMANDS: [&str; 3] = ["komanda", "komande", "komandi"];

/// One line per command: kind, id, label, and for a risky one what makes it so.
fn command_lines(commands: &[CommandInfo], mark: &str) -> String {
    let width = commands.iter().map(|c| c.id.chars().count()).max().unwrap_or(0).min(44);
    let mut text = String::new();
    for c in commands {
        let mut line = format!("{mark}{:<7}  {:<width$}  {}", c.kind.label(), c.id, c.label.as_deref().unwrap_or(""));
        if let Some(risk) = c.risk {
            line.push_str(&format!(" — {}", risk.label()));
            if let Some(note) = &c.note {
                line.push_str(&format!(": {note}"));
            }
        }
        text.push_str(line.trim_end());
        text.push('\n');
    }
    text
}

fn describe_commands(list: &AppCommands, filter: Option<&str>) -> String {
    let name = list.app.display_name();
    let by_kind = |k: CommandKind| list.commands.iter().filter(|c| c.kind == k).count();
    let kinds = format!("čitanje {}, izmena {}, rizično {}", by_kind(CommandKind::Read), by_kind(CommandKind::Modify), by_kind(CommandKind::Risky));
    let read_at = orkestar_core::time::utc_minute(list.fetched_at);
    let head = match filter {
        Some(f) => format!(
            "{name} {}: {} od {} (filter „{f}“; {kinds}); pročitano {read_at}",
            list.version,
            list.commands.len(),
            count(list.total, COMMANDS)
        ),
        None => format!("{name} {}: {} ({kinds}); pročitano {read_at}", list.version, count(list.total, COMMANDS)),
    };
    if list.commands.is_empty() {
        return format!("{head}\n");
    }
    format!("{head}\n\n{}", command_lines(&list.commands, ""))
}

fn describe_diff(diff: &CommandsDiff) -> String {
    let name = diff.app.display_name();
    let head = format!("{name} {} → {}", diff.old, diff.new);
    if diff.added.is_empty() && diff.removed.is_empty() && diff.changed.is_empty() {
        return format!("{head}: komande su iste\n");
    }
    let mut text = format!(
        "{head}: {}, {}, {}\n\n",
        count(diff.added.len(), ["nova", "nove", "novih"]),
        count(diff.removed.len(), ["uklonjena", "uklonjene", "uklonjenih"]),
        count(diff.changed.len(), ["promenjena", "promenjene", "promenjenih"]),
    );
    text.push_str(&command_lines(&diff.added, "+ "));
    text.push_str(&command_lines(&diff.removed, "- "));
    let width = diff.changed.iter().map(|c| c.new.id.chars().count()).max().unwrap_or(0).min(44);
    for c in &diff.changed {
        let mut what = Vec::new();
        if c.old.params != c.new.params {
            what.push("parametri".to_owned());
        }
        if c.old.label != c.new.label {
            what.push(format!("naziv „{}“ → „{}“", c.old.label.as_deref().unwrap_or(""), c.new.label.as_deref().unwrap_or("")));
        }
        if (c.old.kind, c.old.risk) != (c.new.kind, c.new.risk) {
            what.push(format!("{} → {}", c.old.kind.label(), c.new.kind.label()));
        }
        text.push_str(&format!("~ {:<7}  {:<width$}  {}\n", c.new.kind.label(), c.new.id, what.join(", ")));
    }
    text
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

fn cmd_updates(refresh: bool, json: bool) -> Result<(), String> {
    let value = request(&daemon()?, "updates.list", json!({"refresh": refresh}))?;
    if json {
        outln!("{}", serde_json::to_string_pretty(&value).map_err(|e| e.to_string())?);
        return Ok(());
    }
    let list: Vec<AppUpdate> = serde_json::from_value(value).map_err(|e| format!("neočekivan odgovor daemon-a: {e}"))?;
    out!("{}", describe_updates(&list));
    Ok(())
}

/// A table of the apps' versions, then what went wrong and how old the answer is.
fn describe_updates(list: &[AppUpdate]) -> String {
    let yes_no = |present: bool| if present { "da" } else { "ne" };
    let mut rows = vec![["aplikacija", "instalirano", "najnovija", "izdata", "DMG", "CLI zip", "SHA256SUMS", "stanje"].map(str::to_owned)];
    for u in list {
        let latest = u.latest.as_ref();
        let has = |f: fn(&orkestar_proto::ipc::Release) -> bool| latest.map_or("?", |r| yes_no(f(r))).to_owned();
        rows.push([
            u.app.display_name().to_owned(),
            u.installed.clone().unwrap_or_else(|| "—".into()),
            latest.map_or_else(|| "?".into(), |r| r.version.clone()),
            latest.and_then(|r| r.published_at.as_deref()).and_then(|d| d.get(..10)).unwrap_or("?").to_owned(),
            has(|r| r.dmg.is_some()),
            has(|r| r.cli_zip.is_some()),
            has(|r| r.sums.is_some()),
            u.state.label().to_owned(),
        ]);
    }
    let widths: Vec<usize> = (0..8).map(|i| rows.iter().filter_map(|r| r.get(i)).map(|c| c.chars().count()).max().unwrap_or(0)).collect();
    let mut text = String::new();
    for row in &rows {
        let line: Vec<String> = row.iter().zip(&widths).map(|(cell, w)| format!("{cell:<w$}")).collect();
        text.push_str(line.join("  ").trim_end());
        text.push('\n');
    }
    text.push('\n');
    for u in list {
        if let Some(e) = &u.error {
            let known = match (&u.latest, u.checked_at) {
                (Some(_), Some(at)) => format!("; prikazano je poslednje poznato izdanje (provereno {})", orkestar_core::time::utc_minute(at)),
                _ => String::new(),
            };
            text.push_str(&format!("{}: provera nije uspela: {e}{known}\n", u.app.display_name()));
        }
    }
    let oldest = list.iter().filter(|u| u.cached).filter_map(|u| u.checked_at).min();
    match oldest {
        Some(at) => text.push_str(&format!("Iz keša, provereno {}; `ork updates --refresh` proverava odmah.\n", orkestar_core::time::utc_minute(at))),
        None if list.iter().all(|u| u.error.is_none()) => text.push_str("Upravo provereno.\n"),
        None => {}
    }
    text
}

const INSTALL_HELP: &str = "Fajlovi se prvo preuzimaju u ~/.orkestar/cache/downloads i proveravaju prema SHA256SUMS.txt\n\
                            izdanja; tek posle potvrde se išta menja. Aplikacija koja radi zatvara se regularno (moći\n\
                            ćete da sačuvate izmene), nikad nasilno. Prethodna verzija ide u ~/.orkestar/stare-verzije\n\
                            (`ork rollback` je vraća). Bez sudo-a: ako nema prava za install_dir, javlja se greška.";

/// Downloads and installs take long; quitting an app waits up to 30 s for the user.
const INSTALL_TIMEOUT: Duration = Duration::from_secs(60 * 60);

/// `ork update --all`: every installed app with a newer release.
fn cmd_update_all(yes: bool) -> Result<(), String> {
    let list: Vec<AppUpdate> = call(&daemon()?, "updates.list", json!({}))?;
    for u in list.iter().filter(|u| u.installed.is_some()) {
        if let Some(e) = &u.error {
            eprintln!("upozorenje: {}: provera izdanja nije uspela: {e}", u.app.display_name());
        }
    }
    let apps: Vec<CraftApp> = list.iter().filter(|u| u.state == UpdateState::UpdateAvailable).map(|u| u.app).collect();
    if apps.is_empty() {
        outln!("Sve instalirane aplikacije su na najnovijoj zvaničnoj verziji.");
        return Ok(());
    }
    cmd_install(&apps, InstallAction::Update, yes)
}

/// Prepare (download and check) every app, show the plans, ask once, then apply them.
fn cmd_install(apps: &[CraftApp], action: InstallAction, yes: bool) -> Result<(), String> {
    let client = daemon()?.with_timeout(INSTALL_TIMEOUT);
    let mut plans = Vec::new();
    let mut failed = Vec::new();
    for &app in apps {
        if action != InstallAction::Rollback {
            outln!("{}: preuzimam i proveravam izdanje…", app.display_name());
        }
        match call::<InstallPlan>(&client, "updates.prepare", json!({"app": app, "action": action})) {
            Ok(plan) => {
                out!("{}", describe_plan(&plan));
                plans.push(plan);
            }
            Err(e) if apps.len() > 1 => {
                eprintln!("greška: {e}");
                failed.push(app);
            }
            Err(e) => return Err(e),
        }
    }
    if plans.is_empty() {
        return Err("ništa nije pripremljeno".into());
    }
    if !yes && !confirm("Nastaviti?")? {
        return Err("otkazano; ništa nije promenjeno".into());
    }
    for plan in &plans {
        let params = json!({"app": plan.app, "action": plan.action, "from_version": plan.from_version, "to_version": plan.to_version});
        match call::<InstallDone>(&client, "updates.apply", params) {
            Ok(done) => out!("{}", describe_done(&done)),
            Err(e) if plans.len() > 1 => {
                eprintln!("greška: {e}");
                failed.push(plan.app);
            }
            Err(e) => return Err(e),
        }
    }
    if failed.is_empty() {
        Ok(())
    } else {
        Err(format!("nije uspelo za: {}", failed.iter().map(|a| a.display_name()).collect::<Vec<_>>().join(", ")))
    }
}

fn describe_plan(plan: &InstallPlan) -> String {
    let name = plan.app.display_name();
    let from = plan.from_version.as_deref().unwrap_or("?");
    let to = &plan.to_version;
    let what = match plan.action {
        InstallAction::Install => format!("{name}: instalacija {to}"),
        InstallAction::Update => format!("{name}: ažuriranje {from} → {to}"),
        InstallAction::InstallCli => format!("{name}: {}-cli {to}", plan.app),
        InstallAction::Rollback => format!("{name}: vraćanje {from} → {to}"),
    };
    let mut text = format!("{what}\n");
    if !plan.files.is_empty() {
        text.push_str("  Preuzeto i provereno prema SHA256SUMS.txt:\n");
        for f in &plan.files {
            text.push_str(&format!("    {} ({:.1} MB, sha256 {})\n", f.name, f.size as f64 / 1_000_000.0, f.sha256));
        }
    }
    text.push_str("  Koraci:\n");
    for (i, step) in plan.steps.iter().enumerate() {
        text.push_str(&format!("    {}. {step}\n", i + 1));
    }
    for w in &plan.warnings {
        text.push_str(&format!("  upozorenje: {w}\n"));
    }
    text
}

fn describe_done(done: &InstallDone) -> String {
    let name = done.app.display_name();
    let to = &done.to_version;
    let from = done.from_version.as_deref().unwrap_or("?");
    let mut text = match done.action {
        InstallAction::Install => format!("{name} {to} je instaliran: {}\n", done.app_path.as_deref().unwrap_or("?")),
        InstallAction::Update => format!("{name} je ažuriran: {from} → {to}\n"),
        InstallAction::InstallCli => format!("{}-cli {to} je instaliran\n", done.app),
        InstallAction::Rollback => format!("{name} je vraćen: {from} → {to}\n"),
    };
    if let Some(old) = &done.old_path {
        text.push_str(&format!("  Prethodna verzija je sačuvana u {old}; `ork rollback {}` je vraća.\n", done.app));
    }
    if let Some(cli) = &done.cli_path {
        let says = done.cli_version.as_deref().map(|v| format!(" („{v}“)")).unwrap_or_default();
        text.push_str(&format!("  {}-cli: {cli}{says}\n", done.app));
    }
    if done.restarted {
        text.push_str(&format!("  {name} je ponovo pokrenut sa kontrolnim kanalom.\n"));
    }
    for w in &done.warnings {
        text.push_str(&format!("  upozorenje: {w}\n"));
    }
    text
}

/// The agents check themselves and the CLIs can take a while to answer.
const DOCTOR_TIMEOUT: Duration = Duration::from_secs(90);

fn cmd_doctor(json: bool) -> Result<(), String> {
    // Names only: the values (keys) never leave this process.
    let env: Vec<String> = std::env::vars_os().map(|(name, _)| name.to_string_lossy().into_owned()).collect();
    let value = request(&daemon()?.with_timeout(DOCTOR_TIMEOUT), "doctor", json!({"env": env}))?;
    if json {
        outln!("{}", serde_json::to_string_pretty(&value).map_err(|e| e.to_string())?);
        return Ok(());
    }
    let report: DoctorReport = serde_json::from_value(value).map_err(|e| format!("neočekivan odgovor daemon-a: {e}"))?;
    out!("{}", describe_doctor(&report));
    let blocked: Vec<&str> = report.agents.iter().filter(|a| !a.ok()).map(|a| agent_name(a.agent)).collect();
    if blocked.is_empty() { Ok(()) } else { Err(format!("ne može da radi preko pretplate: {}", blocked.join(", "))) }
}

fn agent_name(agent: orkestar_proto::AgentKind) -> &'static str {
    match agent {
        orkestar_proto::AgentKind::Claude => "Claude Code",
        orkestar_proto::AgentKind::Codex => "Codex",
    }
}

fn describe_agent(a: &AgentStatus) -> String {
    let login = match a.login {
        AgentLogin::Subscription => {
            let method = a.auth_method.as_deref().unwrap_or("pretplata");
            match &a.subscription_type {
                Some(plan) => format!("✓ {method} ({plan})"),
                None => format!("✓ {method}"),
            }
        }
        AgentLogin::ApiKey => format!("✗ API ključ{}", a.auth_method.as_deref().map(|m| format!(" ({m})")).unwrap_or_default()),
        AgentLogin::NotLoggedIn => "✗ nije prijavljen".to_owned(),
        AgentLogin::Unknown if a.path.is_none() => "✗ nije pronađen".to_owned(),
        AgentLogin::Unknown => "✗ nepoznato".to_owned(),
    };
    let mut out = format!(
        "  {:<12} {:<10} {:<18} {}\n",
        format!("{}:", agent_name(a.agent)),
        a.version.as_deref().unwrap_or("?"),
        login,
        a.path.as_deref().unwrap_or("")
    );
    if let Some(problem) = &a.problem {
        out.push_str(&format!("               ⚠ {problem}\n"));
    }
    out
}

/// Agents, apps, updates and the shell, in that order.
fn describe_doctor(r: &DoctorReport) -> String {
    let mut text = String::from("Agenti (samo pretplata, bez API ključeva)\n");
    for a in &r.agents {
        text.push_str(&describe_agent(a));
    }
    text.push_str("\nAplikacije\n");
    for s in &r.apps {
        for line in describe_app(s).lines() {
            text.push_str(&format!("  {line}\n"));
        }
    }
    text.push_str("\nAžuriranja\n");
    let newer: Vec<&AppUpdate> = r.updates.iter().filter(|u| matches!(u.state, UpdateState::UpdateAvailable | UpdateState::Available)).collect();
    for u in &newer {
        let latest = u.latest.as_ref().map_or("?", |l| l.version.as_str());
        match &u.installed {
            Some(installed) => text.push_str(&format!("  {:<12} {installed} → {latest}  (`ork update {}`)\n", u.app.display_name(), u.app)),
            None => text.push_str(&format!("  {:<12} {latest} dostupna, nije instalirana  (`ork install {}`)\n", u.app.display_name(), u.app)),
        }
    }
    let checked = r.updates.iter().filter_map(|u| u.checked_at).min();
    match checked {
        None => text.push_str("  Izdanja još nisu proverena: `ork updates`.\n"),
        Some(at) => {
            if !newer.iter().any(|u| u.state == UpdateState::UpdateAvailable) {
                text.push_str("  Instalirane aplikacije su na najnovijoj verziji.\n");
            }
            text.push_str(&format!("  Iz keša, provereno {}; `ork updates --refresh` proverava odmah.\n", orkestar_core::time::utc_minute(at)));
        }
    }
    for u in r.updates.iter().filter(|u| u.error.is_some()) {
        text.push_str(&format!("  ⚠ {}: poslednja provera nije uspela: {}\n", u.app.display_name(), u.error.as_deref().unwrap_or("")));
    }
    if !r.shell_api_vars.is_empty() {
        text.push_str(&format!(
            "\n⚠ U ovom shell-u su postavljene API promenljive: {}.\n  Orkestar ih nikad ne prosleđuje agentima, ali `claude` ili `codex` pokrenut ručno odavde bi naplaćivao API umesto pretplate.\n",
            r.shell_api_vars.join(", ")
        ));
    }
    if !r.daemon_api_vars.is_empty() {
        text.push_str(&format!(
            "\n⚠ Daemon je pokrenut sa API promenljivama: {}. Agenti ih ne dobijaju (okruženje se čisti pre svakog pokretanja).\n",
            r.daemon_api_vars.join(", ")
        ));
    }
    text
}

const TASK_ID_HELP: &str = "ID zadatka može da se skrati na jedinstven početak (npr. `ork show ab` za ab12cd).";

fn cmd_tasks(state: Option<String>, app: Option<String>, limit: u32, json: bool) -> Result<(), String> {
    let state = state.map(|s| s.trim().to_ascii_lowercase().parse::<orkestar_proto::TaskState>().map_err(|e| e.to_string())).transpose()?;
    let app = app.map(|a| parse_app(&a)).transpose()?;
    tasks_cmd::list(&daemon()?, state, app, limit, json)
}

const RUN_HELP: &str = "Primeri:\n  ork run \"Nacrtaj logo i izvezi PNG\" --apps vectorcraft\n  \
                        ork run \"Pripremi kampanju\" --apps vectorcraft,photocraft --mode per_app\n  \
                        ork run -f zadatak.md --all --mode single --agent codex\n  \
                        ork run \"Pojednostavi logo\" --apps vectorcraft --agent both --input logo.svg\n\n\
                        --agent both: Claude i Codex rade isti zadatak istovremeno, svaki u headless sesiji zvaničnog\n\
                        <app>-cli (bez prozora), nad svojom kopijom ulaznog fajla. Traži instaliran <app>-cli.\n\
                        Izlaz je uživo; pitanja za odobrenje se postavljaju u terminalu (d/n/u). Ctrl+C otkazuje seriju.\n\
                        Rezultati, snimci i sažetak su u ~/Orkestar/zadaci/<id>/.";

#[allow(clippy::too_many_arguments)]
fn cmd_run(
    prompt: Option<String>,
    file: Option<std::path::PathBuf>,
    apps: Vec<String>,
    all: bool,
    mode: Option<String>,
    agent: Option<String>,
    input: Option<std::path::PathBuf>,
    permission: &permission_args::PermissionArgs,
    max_turns: Option<u32>,
    model: Option<String>,
    detach: bool,
) -> Result<(), String> {
    let (agent, both) = match agent.as_deref().map(run::parse_agent).transpose()? {
        Some(run::AgentChoice::One(a)) => (Some(a), false),
        Some(run::AgentChoice::Both) => (None, true),
        None => (None, false),
    };
    let input = match input {
        Some(p) => Some(std::fs::canonicalize(&p).map_err(|e| format!("--input {}: {e}", p.display()))?),
        None => None,
    };
    let mode =
        mode.map(|m| m.trim().to_ascii_lowercase().replace('-', "_").parse::<orkestar_proto::RunMode>().map_err(|e| e.to_string())).transpose()?;
    let apps = apps.iter().filter(|a| !a.trim().is_empty()).map(|a| parse_app(a)).collect::<Result<Vec<_>, _>>()?;
    let prompt = run::read_prompt(prompt, file.as_deref())?;
    let req = run::RunRequest { prompt, apps, all, mode, agent, both, input, permission: permission.explicit(), max_turns, model, detach };
    run::run(&daemon()?.with_timeout(APP_REQUEST_TIMEOUT), &req)
}

const TRANSFER_HELP: &str = "Fajl ide u ~/Orkestar/razmena kao <dokument>-<vreme>.<format> i nikad ne piše preko drugog.\n\
                             Zadatak (`kind = transfer`) beleži svaki korak i snimak odredišta: `ork show <ID>`.\n\
                             Ako aplikacija ne može neki korak bez AI (npr. postavljanje u PhotoCraft), prenos radi agent.\n\n\
                             Primeri:\n  ork transfer photocraft vectorcraft --format png --as place\n  \
                             ork transfer vectorcraft photocraft --format png --as open\n  \
                             ork transfer vectorcraft designcraft --format svg --as place --with-agent";

fn cmd_recipe(action: RecipeCommand) -> Result<(), String> {
    match action {
        RecipeCommand::List { json, .. } => recipe_cmd::list(json),
        RecipeCommand::Show { recipe, .. } => recipe_cmd::show(&recipe),
        RecipeCommand::Run { recipe, vars, permission, dry_run, detach, .. } => {
            let args = recipe_cmd::RunArgs { query: recipe, vars, permission: permission.explicit(), dry_run, detach };
            recipe_cmd::run(&daemon()?.with_timeout(APP_REQUEST_TIMEOUT), &args)
        }
        RecipeCommand::Runs { limit, json, .. } => recipe_cmd::runs(&daemon()?, limit, json),
        RecipeCommand::Pick { id, step, .. } => recipe_cmd::pick(&daemon()?.with_timeout(APP_REQUEST_TIMEOUT), &id, &step),
        RecipeCommand::Resume { id, detach, .. } => recipe_cmd::resume(&daemon()?.with_timeout(APP_REQUEST_TIMEOUT), &id, detach),
    }
}

#[allow(clippy::too_many_arguments)]
fn cmd_transfer(
    from: &str,
    to: &str,
    format: String,
    as_: &str,
    name: Option<String>,
    with_agent: bool,
    agent: Option<String>,
    permission: &permission_args::PermissionArgs,
    detach: bool,
) -> Result<(), String> {
    let as_ = as_.trim().to_ascii_lowercase().parse::<orkestar_proto::TransferAs>().map_err(|e| e.to_string())?;
    let agent = match agent.as_deref().map(run::parse_agent).transpose()? {
        Some(run::AgentChoice::One(a)) => Some(a),
        Some(run::AgentChoice::Both) => return Err("prenos radi jedan agent: --agent claude ili --agent codex".into()),
        None => None,
    };
    let args = transfer_cmd::TransferArgs {
        from: parse_app(from)?,
        to: parse_app(to)?,
        format,
        as_,
        name: name.filter(|n| !n.trim().is_empty()),
        with_agent,
        agent,
        permission: permission.explicit(),
        detach,
    };
    transfer_cmd::transfer(&daemon()?.with_timeout(APP_REQUEST_TIMEOUT), args)
}

const PERMISSIONS_HELP: &str = "Redosled: izbor za zadatak > korak recepta > [apps.<aplikacija>].default_permission > default_permission.\n\
                                Režim „Dangerously skip permissions“ se bira sa --dangerously-skip-permissions (--yolo) ili\n\
                                `ork config set default_permission dangerous` / `ork config set apps.<aplikacija>.default_permission dangerous`.\n\
                                CLI ne traži potvrdu; svako pokretanje u tom režimu upisuje se u audit (`ork audit --dangerous`).";

/// `text` in red when stdout is a terminal.
fn red(text: &str) -> String {
    if std::io::stdout().is_terminal() { format!("\x1b[1;31m{text}\x1b[0m") } else { text.to_owned() }
}

fn cmd_permissions(apps: &[String], choice: &permission_args::PermissionArgs, json: bool) -> Result<(), String> {
    let apps: Vec<CraftApp> = apps.iter().map(|a| parse_app(a)).collect::<Result<_, _>>()?;
    let value = request(&daemon()?, "permissions.resolve", json!({"explicit": choice.explicit(), "apps": apps}))?;
    if json {
        outln!("{}", serde_json::to_string_pretty(&value).map_err(|e| e.to_string())?);
        return Ok(());
    }
    let r: ResolvedPermission = serde_json::from_value(value).map_err(|e| format!("neočekivan odgovor daemon-a: {e}"))?;
    out!("{}", describe_permission(&r, std::io::stdout().is_terminal()));
    Ok(())
}

fn describe_permission(r: &ResolvedPermission, color: bool) -> String {
    let mut text = format!("Režim: {} ({}) — {}\n", r.mode.label_sr(), r.mode, r.source.label_sr());
    text.push_str(&format!("  {}\n", r.mode.description_sr()));
    if !r.apps.is_empty() {
        text.push_str("Aplikacije:\n");
        for a in &r.apps {
            text.push_str(&format!("  {:<12} {} ({})\n", a.app.display_name(), a.mode.label_sr(), a.source.label_sr()));
        }
    }
    if r.mode.is_dangerous() || r.apps.iter().any(|a| a.mode.is_dangerous()) {
        let line = "⚠ Dangerously skip permissions: agent radi u aplikacijama bez ikakvog pitanja; svako pokretanje se upisuje u audit.";
        text.push_str(&format!("{}\n", if color { red(line) } else { line.to_owned() }));
    }
    text
}

fn cmd_audit(dangerous: bool, limit: u32, json: bool) -> Result<(), String> {
    let action = dangerous.then_some(orkestar_core::permissions::DANGEROUS_RUN);
    let value = request(&daemon()?, "audit.list", json!({"action": action, "limit": limit}))?;
    if json {
        outln!("{}", serde_json::to_string_pretty(&value).map_err(|e| e.to_string())?);
        return Ok(());
    }
    let records: Vec<AuditRecord> = serde_json::from_value(value).map_err(|e| format!("neočekivan odgovor daemon-a: {e}"))?;
    out!("{}", describe_audit(&records, dangerous, std::io::stdout().is_terminal()));
    Ok(())
}

/// One line per record, newest first: time, action, task, what.
fn describe_audit(records: &[AuditRecord], dangerous_only: bool, color: bool) -> String {
    if records.is_empty() {
        return if dangerous_only { "Nema pokretanja u režimu Dangerously skip permissions.\n".into() } else { "Audit je prazan.\n".into() };
    }
    let rows: Vec<[String; 4]> = records
        .iter()
        .map(|r| {
            [
                orkestar_core::time::utc_minute(r.ts).trim_end_matches(" UTC").to_owned(),
                r.action.clone(),
                r.task_id.clone().unwrap_or_else(|| "—".into()),
                audit_details(r),
            ]
        })
        .collect();
    let header = ["vreme (UTC)", "radnja", "zadatak", "šta"].map(str::to_owned);
    let widths: Vec<usize> =
        (0..3).map(|i| rows.iter().chain(std::iter::once(&header)).filter_map(|r| r.get(i)).map(|c| c.chars().count()).max().unwrap_or(0)).collect();
    let line = |row: &[String; 4]| {
        let cells: Vec<String> = row.iter().zip(widths.iter().chain(std::iter::once(&0))).map(|(c, w)| format!("{c:<w$}")).collect();
        format!("{}\n", cells.join("  ").trim_end())
    };
    let mut text = line(&header);
    for (row, record) in rows.iter().zip(records) {
        let l = line(row);
        text.push_str(&if color && record.action == orkestar_core::permissions::DANGEROUS_RUN { format!("{}\n", red(l.trim_end())) } else { l });
    }
    text
}

/// What a record says, in a few words.
fn audit_details(r: &AuditRecord) -> String {
    let d = &r.details;
    let text = |key: &str| d.get(key).and_then(Value::as_str);
    if r.action == orkestar_core::permissions::DANGEROUS_RUN {
        let apps: Vec<&str> = d.get("apps").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
        let source = text("source").and_then(|s| s.parse::<orkestar_proto::PermissionSource>().ok()).map_or("?", |s| s.label_sr());
        return format!(
            "{} · {} · {source}",
            text("agent").unwrap_or("bez agenta"),
            if apps.is_empty() { "bez aplikacija".to_owned() } else { apps.join(", ") }
        );
    }
    if let Some(app) = text("app") {
        return format!("{app} {} → {} ({})", text("from").unwrap_or("—"), text("to").unwrap_or("?"), text("result").unwrap_or("?"));
    }
    d.to_string()
}

fn cmd_approvals(all: bool, json: bool) -> Result<(), String> {
    let value = request(&daemon()?, "approvals.list", json!({"all": all}))?;
    if json {
        outln!("{}", serde_json::to_string_pretty(&value).map_err(|e| e.to_string())?);
        return Ok(());
    }
    let list: Vec<orkestar_proto::ipc::ApprovalInfo> = serde_json::from_value(value).map_err(|e| format!("neočekivan odgovor daemon-a: {e}"))?;
    if list.is_empty() {
        outln!("{}", if all { "Nema zahteva za odobrenje." } else { "Nijedan zahtev ne čeka odobrenje." });
        return Ok(());
    }
    for a in &list {
        let when = orkestar_core::time::utc_minute(a.created_at);
        let state = a.decision.map_or("čeka", approval_prompt::decision_label);
        outln!("#{:<4} {}  {:<8} {:<12} {} — {}", a.id, when, a.task_id, a.app.display_name(), a.reason.as_deref().unwrap_or(&a.action), state);
    }
    if list.iter().any(|a| a.decision.is_none()) {
        outln!("\nOdgovor: `ork approve <ID>` (dozvoli), `--deny` (odbij), `--always` (uvek za ovaj zadatak).");
    }
    Ok(())
}

fn cmd_approve(id: i64, deny: bool, always: bool) -> Result<(), String> {
    let decision = if deny {
        orkestar_proto::ApprovalDecision::Denied
    } else if always {
        orkestar_proto::ApprovalDecision::Always
    } else {
        orkestar_proto::ApprovalDecision::Approved
    };
    let done = approval_prompt::decide(&daemon()?, id, decision)?;
    outln!(
        "#{}: {} — {}: {}",
        done.id,
        done.decision.map_or("?", approval_prompt::decision_label),
        done.app.display_name(),
        done.reason.as_deref().unwrap_or(&done.action)
    );
    Ok(())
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

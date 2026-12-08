//! `craftcrew`: CraftCrew from the terminal.
//!
//! ```text
//! craftcrew run "<prompt>" [--apps a,b | --all] [--mode per_app|single] [--agent claude|codex|gemini|both] [--input <file>] [--permissions … | --read-only | --dangerously-skip-permissions] [--max-turns n] [--model [agent=]m]… [--effort [agent=]e]… [--detach] [-f prompt.md]
//! craftcrew tasks [--state <STATE>] [--app <APP>] [--limit <N>] [--json]
//! craftcrew show <ID> [--json]
//! craftcrew attach <ID|BATCH>
//! craftcrew continue <ID> "<prompt>" [--model <M>] [--effort <E>] [-f <FILE>] [--detach]
//! craftcrew cancel <ID> | --all
//! craftcrew open <ID>
//! craftcrew transfer <FROM> <TO> --format <FORMAT> --as place|open [--name <NAME>] [--with-agent] [--agent claude|codex|gemini] [PERMISSION MODE] [--detach]
//! craftcrew exchange clean --older-than <DAYS> [--yes] [--json]
//! craftcrew session list [--json]
//! craftcrew session send [--id <SESSION>] "<prompt>" [--apps a,b] [--agent claude|codex|gemini] [--plan-first [--auto-accept] [--auto-next]] [--wait | --detach] …
//! craftcrew session phases <SESSION> [--json]
//! craftcrew session decide <SESSION> plan|<N> approve|improve|decline [--comment <TEXT>] [--wait]
//! craftcrew session next <SESSION> [--wait]
//! craftcrew session auto <SESSION> [--accept on|off] [--next on|off]
//! craftcrew session cancel-project <SESSION>
//! craftcrew session mode <SESSION> single|per-app
//! craftcrew session agents <SESSION> [--json]
//! craftcrew recipe list [--json]
//! craftcrew recipe show <NAME|FILE>
//! craftcrew recipe run <NAME|FILE> [--var <K=V>]… [PERMISSION MODE] [--dry-run] [--detach]
//! craftcrew recipe runs [--limit <N>] [--json]
//! craftcrew recipe resume <ID> [--detach]
//! craftcrew recipe pick <ID> <STEP>
//! craftcrew daemon [--foreground | --stop | --status]
//! craftcrew apps [--json]
//! craftcrew apps status <APP> [--json]
//! craftcrew apps start <APP>
//! craftcrew apps stop <APP> [--force]
//! craftcrew apps stop --started [--force]
//! craftcrew apps restart <APP> [--yes] [--force]
//! craftcrew apps always-on <APP> [--off]
//! craftcrew app <APP> call <METHOD> [JSON]
//! craftcrew app <APP> inspect
//! craftcrew app <APP> screenshot [--out <FILE>] [--focus]
//! craftcrew app <APP> commands [--filter <TEXT>] [--version <V>] [--refresh | --headless] [--json]
//! craftcrew app <APP> diff <OLD> <NEW> [--json]
//! craftcrew app <APP> unreviewed [--json]
//! craftcrew app <APP> review <ID> --as <edit|risky>
//! craftcrew app <APP> review --reset <ID>
//! craftcrew updates [--refresh] [--json]
//! craftcrew install <APP> [--yes]
//! craftcrew update <APP> | --all [--yes]
//! craftcrew install-cli <APP> [--yes]
//! craftcrew rollback <APP> [--yes]
//! craftcrew build <APP> [--ref <TAG>] [--yes]
//! craftcrew doctor [--json]
//! craftcrew agents models [claude|codex|gemini] [--refresh] [--json]
//! craftcrew agents capabilities [claude|codex|gemini] [--refresh] [--json]
//! craftcrew mcp --task <ID>
//! craftcrew approvals [--all] [--watch] [--json]
//! craftcrew approve <ID> [--deny | --always | --always-command]
//! craftcrew permissions [--app <APP>]… [--permissions <MODE> | --read-only | --dangerously-skip-permissions] [--json]
//! craftcrew audit [--dangerous] [--limit <N>] [--json]
//! craftcrew config path
//! craftcrew config get <KEY>
//! craftcrew config set <KEY> <VALUE>
//! ```
//!
//! Every command except `craftcrew daemon --foreground` is a client of `craftcrew daemon`, which holds the
//! connections to the apps; it is started in the background when it is not running.

// The commands clap parses once per run: their largest variants (larger on Windows) cost nothing.
#![allow(clippy::large_enum_variant)]
// stdout may be a closed pipe (`craftcrew tasks --json | head -1`): `println!` would panic there.
// Everything is printed with `outln!` / `out!` below, which drop what no one reads.
#![deny(clippy::print_stdout)]

/// `println!` that does not panic when stdout is closed (`craftcrew app … inspect | head`): what no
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

mod agents_cmd;
mod approval_prompt;
mod daemon_client;
mod deps_cmd;
mod exit;
mod history_cmd;
mod images_cmd;
mod mcp_bridge;
mod mcp_control;
mod mcp_files;
mod permission_args;
mod recipe_cmd;
mod run;
mod session_cmd;
mod skills_cmd;
mod tasks_cmd;
mod transfer_cmd;
mod tts_cmd;

use std::io::{IsTerminal, Write as _};
use std::process::ExitCode;
use std::time::{Duration, Instant};

use clap::{ArgAction, CommandFactory, Parser, Subcommand};
use craftcrew_core::paths::Paths;
use craftcrew_daemon::{DaemonError, LockState, lock_state};
use craftcrew_ipc::Client;
use craftcrew_proto::ipc::{
    AgentLogin, AgentStatus, AlwaysOn, AppCommands, AppStarted, AppState, AppStatus, AppStopped, AppUpdate, ApprovalInfo, AuditRecord, ChannelState,
    CommandInfo, CommandsDiff, DaemonStatus, DoctorReport, InstallDone, InstallPlan, QuitHow, ResolvedPermission, StartedStopped, StopOutcome,
    Unreviewed, UpdateState, WhatsNew,
};
use craftcrew_proto::{CommandKind, CraftApp, InstallAction};
use serde_json::{Value, json};

/// Help layout with our own headings and help texts. Every command repeats it, with its own
/// `-h/--help`, because neither is inherited.
/// `craftcrew apps --help`: what it shows, and every app's name.
fn apps_after_help() -> String {
    format!("Without a command it shows every app. Apps: {}.", CraftApp::NAMES.join(", "))
}

/// The version with the commit this program was built from, for `--version`: `0.9.0 (1a2b3c4)`,
/// `0.9.0 (1a2b3c4, dirty)` when the sources differed from that commit, plain `0.9.0` when it was
/// not built in a git checkout (`build.rs`).
pub const VERSION_LONG: &str = env!("CRAFTCREW_VERSION_LONG");

const HELP_TEMPLATE: &str = "{about-with-newline}\nUsage: {usage}\n\n{all-args}{after-help}";

/// CraftCrew: drive the ArtCraft apps (VectorCraft, PhotoCraft, FilmCraft, DeckCraft and the others:
/// `craftcrew apps`) with Claude Code, Codex and Gemini (the Antigravity CLI, `agy`), on your monthly
/// subscriptions.
#[derive(Debug, Parser)]
#[command(
    name = "craftcrew",
    version = VERSION_LONG,
    help_template = HELP_TEMPLATE,
    after_help = exit::HELP,
    override_usage = "craftcrew [OPTIONS] [COMMAND]",
    disable_help_flag = true,
    disable_version_flag = true,
    disable_help_subcommand = true,
    subcommand_help_heading = "Commands",
    subcommand_value_name = "COMMAND",
    next_help_heading = "Options"
)]
struct Cli {
    /// Show help
    #[arg(short = 'h', long = "help", action = ArgAction::Help)]
    help: Option<bool>,

    /// Show version
    #[arg(short = 'V', long = "version", action = ArgAction::Version)]
    version: Option<bool>,

    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Run an agent: one prompt in one or more apps
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew run \"<PROMPT>\" [--apps <A,B> | --all] [--mode per_app|single] [--agent claude|codex|gemini|both] [--input <FILE>] [--folder <DIR>]... [--image <FILE>]... [PERMISSION MODE] [--max-turns <N>] [--model [AGENT=]<M>]... [--effort [AGENT=]<E>]... [--detach] [-f <FILE>]",
        disable_help_flag = true,
        next_help_heading = "Options",
        after_help = RUN_HELP
    )]
    Run {
        /// What the agent should do (or -f FILE, or through stdin)
        #[arg(value_name = "PROMPT", help_heading = "Arguments")]
        prompt: Option<String>,
        /// Prompt from a file
        #[arg(short = 'f', long = "file", value_name = "FILE")]
        file: Option<std::path::PathBuf>,
        /// Apps, separated by commas (vectorcraft,photocraft)
        #[arg(long, value_name = "A,B", value_delimiter = ',', conflicts_with = "all")]
        apps: Vec<String>,
        /// All installed apps
        #[arg(long)]
        all: bool,
        /// per_app (agent per app, at the same time) or single (one agent for all)
        #[arg(long, value_name = "MODE")]
        mode: Option<String>,
        /// claude, codex, gemini or both (Claude and Codex, each in a headless session; default: default_agent)
        #[arg(long, value_name = "AGENT")]
        agent: Option<String>,
        /// A file every task gets a copy of, in its own folder (with --agent both: each agent its own)
        #[arg(long, value_name = "FILE")]
        input: Option<std::path::PathBuf>,
        /// A folder or file with the material to work from (repeatable): the agent reads it, the apps open files from it, results go to the task folder
        #[arg(long = "folder", value_name = "DIR")]
        folders: Vec<std::path::PathBuf>,
        /// A picture the agent sees with the prompt (repeatable; PNG, JPEG or WebP, the first 4 are shown): it is material too, so the apps can open it
        #[arg(long = "image", value_name = "FILE")]
        images: Vec<std::path::PathBuf>,
        #[command(flatten)]
        permission: permission_args::PermissionArgs,
        /// Maximum agent turns
        #[arg(long, value_name = "N")]
        max_turns: Option<u32>,
        /// Model (see `craftcrew agents models`); with --agent both one per agent: claude=opus codex=gpt-6-sol (repeatable). Default: [agents.<agent>] model, then the CLI's
        #[arg(long, value_name = "MODEL")]
        model: Vec<String>,
        /// Effort (low, medium, high, … as the model offers; see `craftcrew agents models`); with --agent both one per agent: codex=high (repeatable). Default: [agents.<agent>] effort, then the CLI's
        #[arg(long, value_name = "EFFORT")]
        effort: Vec<String>,
        /// Just start and print the batch ID
        #[arg(long)]
        detach: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Transfer one app's active document to another (without AI, or with an agent)
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew transfer <FROM> <TO> --format <FORMAT> --as place|open [--name <NAME>] [--with-agent] [--agent claude|codex|gemini] [PERMISSION MODE] [--detach]",
        disable_help_flag = true,
        next_help_heading = "Options",
        after_help = TRANSFER_HELP
    )]
    Transfer {
        /// The app whose active document is exported
        #[arg(value_name = "FROM", help_heading = "Arguments")]
        from: String,
        /// The app it goes to
        #[arg(value_name = "TO", help_heading = "Arguments")]
        to: String,
        /// Export format, as the source app names it (png, jpg, svg, pdf, …)
        #[arg(long, value_name = "FORMAT")]
        format: String,
        /// place: place into the active document; open: open as a new document
        #[arg(long = "as", value_name = "HOW")]
        as_: String,
        /// File name in ~/CraftCrew/exchange instead of <document>-<time>; overwriting an existing one is risky
        #[arg(long, value_name = "NAME")]
        name: Option<String>,
        /// Let an agent do the transfer (one agent for both apps)
        #[arg(long)]
        with_agent: bool,
        /// claude, codex or gemini, when an agent does the transfer (default: default_agent)
        #[arg(long, value_name = "AGENT")]
        agent: Option<String>,
        #[command(flatten)]
        permission: permission_args::PermissionArgs,
        /// Just start and print the task ID
        #[arg(long)]
        detach: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Recipes: combinations of steps across several apps
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew recipe <COMMAND>",
        disable_help_flag = true,
        disable_help_subcommand = true,
        subcommand_help_heading = "Commands",
        subcommand_value_name = "COMMAND",
        next_help_heading = "Options",
        arg_required_else_help = true,
        after_help = "Built-in recipes come with CraftCrew; put your own in ~/.craftcrew/recipes/<name>.toml (the same name replaces a built-in one).\n\
                      Schema for completion in the editor: recipes/schema.json."
    )]
    Recipe {
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,

        #[command(subcommand)]
        action: RecipeCommand,
    },
    /// The exchange folder between apps (~/CraftCrew/exchange)
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew exchange clean --older-than <DAYS> [--yes] [--json]",
        disable_help_flag = true,
        disable_help_subcommand = true,
        subcommand_help_heading = "Commands",
        subcommand_value_name = "COMMAND",
        next_help_heading = "Options",
        arg_required_else_help = true
    )]
    Exchange {
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,

        #[command(subcommand)]
        action: ExchangeCommand,
    },
    /// Tasks, newest first
    #[command(help_template = HELP_TEMPLATE, override_usage = "craftcrew tasks [--state <STATE>] [--app <APP>] [--limit <N>] [--json]", disable_help_flag = true, next_help_heading = "Options")]
    Tasks {
        /// queued, running, waiting_approval, done, failed, limited or cancelled
        #[arg(long, value_name = "STATE")]
        state: Option<String>,
        /// Only this app's tasks
        #[arg(long, value_name = "APP")]
        app: Option<String>,
        /// At most this many tasks
        #[arg(long, value_name = "N", default_value_t = 30)]
        limit: u32,
        /// Print as JSON
        #[arg(long)]
        json: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Everything about one task: prompt, apps, agent, mode, state, final text, screenshots, files
    #[command(help_template = HELP_TEMPLATE, override_usage = "craftcrew show <ID> [--json]", disable_help_flag = true, next_help_heading = "Options", after_help = TASK_ID_HELP)]
    Show {
        /// Task ID (a unique prefix is enough)
        #[arg(value_name = "ID", help_heading = "Arguments")]
        id: String,
        /// Print as JSON
        #[arg(long)]
        json: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Follow a task or a whole batch live
    #[command(help_template = HELP_TEMPLATE, override_usage = "craftcrew attach <ID|BATCH>", disable_help_flag = true, next_help_heading = "Options", after_help = TASK_ID_HELP)]
    Attach {
        /// Task or batch ID (`craftcrew run --detach` prints the batch)
        #[arg(value_name = "ID|BATCH", help_heading = "Arguments")]
        what: String,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Continue the conversation with the same agent: same session, same task folder
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew continue <ID> \"<PROMPT>\" [--model <M>] [--effort <E>] [-f <FILE>] [--detach]",
        disable_help_flag = true,
        next_help_heading = "Options",
        after_help = "Claude continues with --resume <session>, Codex with exec resume <session>, Gemini with --conversation <id>.\n\
                      The continuation is a new task\n\
                      (`craftcrew show` shows both), in the same folder ~/CraftCrew/tasks/<ID>/."
    )]
    Continue {
        /// ID of the task to continue (a unique prefix is enough)
        #[arg(value_name = "ID", help_heading = "Arguments")]
        id: String,
        /// What next (or -f FILE, or through stdin)
        #[arg(value_name = "PROMPT", help_heading = "Arguments")]
        prompt: Option<String>,
        /// Prompt from a file
        #[arg(short = 'f', long = "file", value_name = "FILE")]
        file: Option<std::path::PathBuf>,
        /// Another model from here on (see `craftcrew agents models`); default: the task's
        #[arg(long, value_name = "MODEL")]
        model: Option<String>,
        /// Another effort from here on (see `craftcrew agents models`); default: the task's
        #[arg(long, value_name = "EFFORT")]
        effort: Option<String>,
        /// Just start and print the ID
        #[arg(long)]
        detach: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Go on with a task that was interrupted, cancelled or stopped by a usage limit
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew resume <ID> [--detach]",
        disable_help_flag = true,
        next_help_heading = "Options",
        after_help = "The same task goes back into the queue and its agent resumes the session it had (Claude with --resume,\n\
                      Codex with exec resume, Gemini with --conversation). A task that worked when the daemon stopped has not\n\
                      ended: at the daemon's next start a part of a session (a message, a crew's step, a plan, a phase)\n\
                      goes on by itself in its conversation, once; any other task, and a part the daemon stopped under a\n\
                      second time, is then marked interrupted (`craftcrew show <ID>` says so) and waits for this command.\n\
                      To say something new instead, use `craftcrew continue`. A unique prefix of the ID is enough."
    )]
    Resume {
        /// ID of the task to resume (a unique prefix is enough)
        #[arg(value_name = "ID", help_heading = "Arguments")]
        id: String,
        /// Just put it back into the queue and print its state
        #[arg(long)]
        detach: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Cancel a task (or all with --all); a running agent is stopped
    #[command(help_template = HELP_TEMPLATE, override_usage = "craftcrew cancel <ID> | --all", disable_help_flag = true, next_help_heading = "Options", after_help = TASK_ID_HELP)]
    Cancel {
        /// Task ID (a unique prefix is enough)
        #[arg(value_name = "ID", help_heading = "Arguments", required_unless_present = "all", conflicts_with = "all")]
        id: Option<String>,
        /// All tasks that are running or waiting
        #[arg(long)]
        all: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Open the task's folder in Finder
    #[command(help_template = HELP_TEMPLATE, override_usage = "craftcrew open <ID>", disable_help_flag = true, next_help_heading = "Options", after_help = TASK_ID_HELP)]
    Open {
        /// Task ID (a unique prefix is enough)
        #[arg(value_name = "ID", help_heading = "Arguments")]
        id: String,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// The background process that holds the connections to the apps (starts by itself when needed)
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew daemon [--foreground | --stop [--if-idle] [--other-build] | --status]",
        disable_help_flag = true,
        next_help_heading = "Options",
        after_help = "Without options it starts the daemon in the background if it is not running.\n\
                      Stopping the daemon stops its agents, and ends no work for good: when it starts again a part of a\n\
                      session goes on by itself, once, and any other task that worked is marked interrupted\n\
                      (`craftcrew resume <ID>` goes on with it). To end work, cancel it: `craftcrew cancel <ID>` or `--all`.\n\
                      The CraftCrew window uses `--stop --other-build` when it opens and `--stop --if-idle` when it closes,\n\
                      so work started here or by an MCP client goes on while the window comes and goes."
    )]
    Daemon {
        /// Run in this terminal (log to stderr too)
        #[arg(long, conflicts_with_all = ["stop", "status"])]
        foreground: bool,

        /// Stop the daemon
        #[arg(long, conflicts_with = "status")]
        stop: bool,

        /// With --stop: only when no task or recipe is working; otherwise it stays and they are listed
        #[arg(long, requires = "stop")]
        if_idle: bool,

        /// With --stop: only when it is another build of CraftCrew than this program
        #[arg(long, requires = "stop")]
        other_build: bool,

        /// Whether the daemon is running, and with which data
        #[arg(long)]
        status: bool,

        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// The official ArtCraft apps: list, start with the channel, quit
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew apps [--json] | craftcrew apps <COMMAND> <APP>",
        disable_help_flag = true,
        disable_help_subcommand = true,
        subcommand_help_heading = "Commands",
        subcommand_value_name = "COMMAND",
        next_help_heading = "Options",
        after_help = apps_after_help()
    )]
    Apps {
        /// Print as JSON
        #[arg(long)]
        json: bool,

        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,

        #[command(subcommand)]
        action: Option<AppsCommand>,
    },
    /// Requests to an app running with the control channel
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew app <APP> <COMMAND>",
        disable_help_flag = true,
        disable_help_subcommand = true,
        subcommand_help_heading = "Commands",
        subcommand_value_name = "COMMAND",
        next_help_heading = "Options",
        after_help = "The app must be running with the channel (`craftcrew apps start <APP>`).\n\
                      A change is not sent again after a connection error: check the document, then decide.\n\n\
                      Examples:\n  craftcrew app vectorcraft inspect\n  craftcrew app vectorcraft screenshot --out screenshot.png\n  \
                      craftcrew app vectorcraft call engine.execute '{\"command\":\"file.new\",\"params\":{}}'"
    )]
    App {
        /// The app, as `craftcrew apps` names it (vectorcraft, photocraft, …)
        #[arg(value_name = "APP", help_heading = "Arguments")]
        app: String,

        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,

        #[command(subcommand)]
        action: AppCommand,
    },
    /// Official releases: installed and latest version of every app
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew updates [--refresh] [--json]",
        disable_help_flag = true,
        next_help_heading = "Options",
        after_help = "Releases are at github.com/storytold/<app>/releases. CraftCrew checks them at most every\n\
                      `updates.check_every_hours` hours (GitHub allows 60 requests an hour without signing in), and if\n\
                      a check fails, it shows the last known state."
    )]
    Updates {
        /// Check now, without the cache
        #[arg(long)]
        refresh: bool,
        /// Print as JSON
        #[arg(long)]
        json: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Install the latest official release of an app that is not installed (and its <app>-cli)
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew install <APP> [--yes]",
        disable_help_flag = true,
        next_help_heading = "Options",
        after_help = INSTALL_HELP
    )]
    Install {
        /// The app, as `craftcrew apps` names it (vectorcraft, photocraft, …)
        #[arg(value_name = "APP", help_heading = "Arguments")]
        app: String,
        /// Don't ask (for scripts)
        #[arg(long)]
        yes: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Update an installed app and its <app>-cli to the latest official release
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew update <APP> | --all [--yes]",
        disable_help_flag = true,
        next_help_heading = "Options",
        after_help = INSTALL_HELP
    )]
    Update {
        /// The app, as `craftcrew apps` names it (vectorcraft, photocraft, …)
        #[arg(value_name = "APP", help_heading = "Arguments", required_unless_present = "all", conflicts_with = "all")]
        app: Option<String>,
        /// All installed apps with a new release
        #[arg(long)]
        all: bool,
        /// Don't ask (for scripts)
        #[arg(long)]
        yes: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Install <app>-cli from the release of the app's installed version
    #[command(
        name = "install-cli",
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew install-cli <APP> [--yes]",
        disable_help_flag = true,
        next_help_heading = "Options",
        after_help = INSTALL_HELP
    )]
    InstallCli {
        /// The app, as `craftcrew apps` names it (vectorcraft, photocraft, …)
        #[arg(value_name = "APP", help_heading = "Arguments")]
        app: String,
        /// Don't ask (for scripts)
        #[arg(long)]
        yes: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Build an app from its source at a release's tag (git + cargo), in place of the installed one
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew build <APP> [--ref <TAG>] [--yes]",
        disable_help_flag = true,
        next_help_heading = "Options",
        after_help = BUILD_HELP
    )]
    Build {
        /// The app, as `craftcrew apps` names it (vectorcraft, photocraft, …)
        #[arg(value_name = "APP", help_heading = "Arguments")]
        app: String,
        /// The tag to build (default: apps.<app>.git_ref, else the latest release's v<version>)
        #[arg(long = "ref", value_name = "TAG")]
        git_ref: Option<String>,
        /// Don't ask (for scripts)
        #[arg(long)]
        yes: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Bring back an app's previous version from ~/.craftcrew/old-versions
    #[command(help_template = HELP_TEMPLATE, override_usage = "craftcrew rollback <APP> [--yes]", disable_help_flag = true, next_help_heading = "Options")]
    Rollback {
        /// The app, as `craftcrew apps` names it (vectorcraft, photocraft, …)
        #[arg(value_name = "APP", help_heading = "Arguments")]
        app: String,
        /// Don't ask (for scripts)
        #[arg(long)]
        yes: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Check: agents signed in with a subscription, apps and updates
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew doctor [--json]",
        disable_help_flag = true,
        next_help_heading = "Options",
        after_help = "Claude Code must be signed in with claude.ai (Pro/Max), Codex with a ChatGPT account, and Gemini (`agy`,\n\
                      optional) with a Google AI Pro/Ultra account; CraftCrew never uses API keys. Updates come from the cache\n\
                      (`craftcrew updates` checks again). The exit code is 1 if Claude Code or Codex cannot work on the\n\
                      subscription; Gemini missing or signed out is only a warning."
    )]
    Doctor {
        /// Print as JSON
        #[arg(long)]
        json: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// MCP server: CraftCrew for your own Claude Code or Claude Desktop (with --task: the hub of a task's agent)
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew mcp [--task <ID>]",
        disable_help_flag = true,
        next_help_heading = "Options",
        after_help = MCP_HELP
    )]
    Mcp {
        /// Serve the hub of this task's agent (CraftCrew starts that itself)
        #[arg(long = "task", value_name = "ID")]
        task: Option<String>,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Approval requests for risky actions (quitting, closing without saving, overwriting a file, deleting…)
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew approvals [--all] [--watch] [--json]",
        disable_help_flag = true,
        next_help_heading = "Options",
        after_help = "The agent waits for an answer up to `approval_timeout_s` seconds, then the action is denied.\n\
                      Answer: `craftcrew approve <ID>` (allow), `--deny` (deny), `--always` (allow the same action in the same app for the rest of the task).\n\
                      With --watch it asks about each request in the terminal: y (allow), n (deny), a (always for this task)."
    )]
    Approvals {
        /// Answered requests too, not only waiting ones
        #[arg(long)]
        all: bool,
        /// Follow new requests; asks about each one in the terminal
        #[arg(long, conflicts_with_all = ["all", "json"])]
        watch: bool,
        /// Print as JSON
        #[arg(long)]
        json: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Answer an approval request: allow (default), deny, or allow for the rest of the task
    #[command(help_template = HELP_TEMPLATE, override_usage = "craftcrew approve <ID> [--deny | --always | --always-command]", disable_help_flag = true, next_help_heading = "Options")]
    Approve {
        /// Request number (`craftcrew approvals`)
        #[arg(value_name = "ID", help_heading = "Arguments")]
        id: i64,
        /// Deny
        #[arg(long, conflicts_with_all = ["always", "always_command"])]
        deny: bool,
        /// Allow the same action in the same app for the rest of the task
        #[arg(long, conflicts_with = "always_command")]
        always: bool,
        /// Allow it, and review its new commands as edits for good (in every task and version)
        #[arg(long)]
        always_command: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Which permission mode a task would get, and where it comes from
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew permissions [--app <APP>]… [--permissions <MODE> | --read-only | --dangerously-skip-permissions] [--json]",
        disable_help_flag = true,
        next_help_heading = "Options",
        after_help = PERMISSIONS_HELP
    )]
    Permissions {
        /// The task's app (can be repeated)
        #[arg(long = "app", value_name = "APP")]
        apps: Vec<String>,
        #[command(flatten)]
        choice: permission_args::PermissionArgs,
        /// Print as JSON
        #[arg(long)]
        json: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Audit: work in dangerous mode, approvals and who decided them, changed permission settings, installs, updates and rollbacks
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew audit [--dangerous] [--limit <N>] [--json]\n       craftcrew audit --verify [--json]",
        disable_help_flag = true,
        next_help_heading = "Options",
        after_help = AUDIT_HELP
    )]
    Audit {
        /// Only runs in Dangerously skip permissions mode
        #[arg(long, conflicts_with = "verify")]
        dangerous: bool,
        /// Check that no record was changed or removed: every record carries the hash of the one before it
        #[arg(long)]
        verify: bool,
        /// At most this many records, newest first
        #[arg(long, value_name = "N", default_value_t = 50)]
        limit: u32,
        /// Print as JSON
        #[arg(long)]
        json: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// History: remove what CraftCrew keeps of its own past beyond a number of days
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew history <COMMAND>",
        disable_help_flag = true,
        disable_help_subcommand = true,
        subcommand_help_heading = "Commands",
        subcommand_value_name = "COMMAND",
        next_help_heading = "Options",
        arg_required_else_help = true
    )]
    History {
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,

        #[command(subcommand)]
        action: HistoryCommand,
    },
    /// Sessions: conversations whose messages share one folder and the agent's session
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew session <COMMAND>",
        disable_help_flag = true,
        disable_help_subcommand = true,
        subcommand_help_heading = "Commands",
        subcommand_value_name = "COMMAND",
        next_help_heading = "Options",
        arg_required_else_help = true
    )]
    Session {
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,

        #[command(subcommand)]
        action: SessionCommand,
    },
    /// The agent CLIs: which models and efforts each offers, and what each can make
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew agents <COMMAND>",
        disable_help_flag = true,
        disable_help_subcommand = true,
        subcommand_help_heading = "Commands",
        subcommand_value_name = "COMMAND",
        next_help_heading = "Options",
        arg_required_else_help = true
    )]
    Agents {
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,

        #[command(subcommand)]
        action: AgentsCommand,
    },
    /// Media tools: FFmpeg, Python, the tool pack and the rest they need, as found on this machine
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew deps [--json]\n       craftcrew deps <COMMAND>",
        disable_help_flag = true,
        disable_help_subcommand = true,
        subcommand_help_heading = "Commands",
        subcommand_value_name = "COMMAND",
        next_help_heading = "Options",
        after_help = "Rows: ffmpeg (with ffprobe; a build with captions, titles and stabilizing), python (3.10 or newer),\n\
                      ffmpeg-skill (the pinned tool pack), whisper, whisper-model, caption-font, and homebrew on macOS.\n\
                      A row is ok, missing, too old, incomplete (found, but lacks something the tools use) or not readable.\n\
                      An exact program can be named with CRAFTCREW_FFMPEG, CRAFTCREW_FFPROBE, CRAFTCREW_PYTHON,\n\
                      CRAFTCREW_WHISPER, CRAFTCREW_WHISPER_MODEL, CRAFTCREW_CAPTION_FONT, CRAFTCREW_FFMPEG_SKILL and\n\
                      CRAFTCREW_BREW in the daemon's environment."
    )]
    Deps {
        /// Print as JSON
        #[arg(long)]
        json: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,

        #[command(subcommand)]
        action: Option<DepsCommand>,
    },
    /// Batch work on image files without AI: convert, resize, develop, or play an action list
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew images <convert|resize|develop|actions> <INPUT…> [OPTIONS]",
        disable_help_flag = true,
        disable_help_subcommand = true,
        subcommand_help_heading = "Commands",
        subcommand_value_name = "COMMAND",
        next_help_heading = "Options",
        after_help = images_cmd::HELP
    )]
    Images {
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,

        #[command(subcommand)]
        action: images_cmd::ImagesCommand,
    },
    /// Skills: how-tos agents get in their working folder (.claude/skills)
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew skills <COMMAND>",
        disable_help_flag = true,
        disable_help_subcommand = true,
        subcommand_help_heading = "Commands",
        subcommand_value_name = "COMMAND",
        next_help_heading = "Options",
        arg_required_else_help = true
    )]
    Skills {
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,

        #[command(subcommand)]
        action: SkillsCommand,
    },
    /// Prompt templates: ready briefs a message is shaped into (`session send --template`)
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew templates <COMMAND>",
        disable_help_flag = true,
        disable_help_subcommand = true,
        subcommand_help_heading = "Commands",
        subcommand_value_name = "COMMAND",
        next_help_heading = "Options",
        arg_required_else_help = true
    )]
    Templates {
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,

        #[command(subcommand)]
        action: TemplatesCommand,
    },
    /// The narrator: speak a text with Edge TTS (free) or ElevenLabs (your key) into a WAV and SRT
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew tts <COMMAND>",
        disable_help_flag = true,
        disable_help_subcommand = true,
        subcommand_help_heading = "Commands",
        subcommand_value_name = "COMMAND",
        next_help_heading = "Options",
        arg_required_else_help = true
    )]
    Tts {
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,

        #[command(subcommand)]
        action: TtsCommand,
    },
    /// Settings (~/.craftcrew/config.toml)
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew config <COMMAND>",
        disable_help_flag = true,
        disable_help_subcommand = true,
        subcommand_help_heading = "Commands",
        subcommand_value_name = "COMMAND",
        next_help_heading = "Options",
        arg_required_else_help = true
    )]
    Config {
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,

        #[command(subcommand)]
        action: ConfigCommand,
    },
}

#[derive(Debug, Subcommand)]
enum TtsCommand {
    /// The providers' settings, the ElevenLabs key (masked) and its characters this month
    #[command(help_template = HELP_TEMPLATE, override_usage = "craftcrew tts status [--refresh] [--json]", disable_help_flag = true, next_help_heading = "Options")]
    Status {
        /// Ask ElevenLabs for the characters now
        #[arg(long)]
        refresh: bool,
        /// As JSON
        #[arg(long)]
        json: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// A provider's voices (kept a day)
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew tts voices [--provider edge|elevenlabs] [--language CODE] [--refresh] [--json]",
        disable_help_flag = true,
        next_help_heading = "Options"
    )]
    Voices {
        /// edge or elevenlabs (default: narration.provider)
        #[arg(long, value_name = "PROVIDER")]
        provider: Option<String>,
        /// Only voices of this language, e.g. bs-BA (Edge) or bs (ElevenLabs)
        #[arg(long, value_name = "CODE")]
        language: Option<String>,
        /// Ask the provider again instead of the list kept for a day
        #[arg(long)]
        refresh: bool,
        /// As JSON
        #[arg(long)]
        json: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// The languages a provider speaks (ElevenLabs: those of narration.elevenlabs.model)
    #[command(help_template = HELP_TEMPLATE, override_usage = "craftcrew tts languages [--provider edge|elevenlabs] [--json]", disable_help_flag = true, next_help_heading = "Options")]
    Languages {
        /// edge or elevenlabs (default: narration.provider)
        #[arg(long, value_name = "PROVIDER")]
        provider: Option<String>,
        /// As JSON
        #[arg(long)]
        json: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// ElevenLabs' models that speak text
    #[command(help_template = HELP_TEMPLATE, override_usage = "craftcrew tts models [--refresh] [--json]", disable_help_flag = true, next_help_heading = "Options")]
    Models {
        /// Ask ElevenLabs again instead of the list kept for a day
        #[arg(long)]
        refresh: bool,
        /// As JSON
        #[arg(long)]
        json: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// The ElevenLabs API key (~/.craftcrew/tokens/elevenlabs)
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew tts key <COMMAND>",
        disable_help_flag = true,
        disable_help_subcommand = true,
        subcommand_help_heading = "Commands",
        subcommand_value_name = "COMMAND",
        next_help_heading = "Options",
        arg_required_else_help = true
    )]
    Key {
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,

        #[command(subcommand)]
        action: TtsKeyCommand,
    },
    /// Speak a text into a WAV (and SRT) in ~/CraftCrew/narration or --out
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew tts say <TEXT|-> [--provider edge|elevenlabs] [--voice ID] [--language CODE] [--out DIR] [--name NAME] [--json]",
        disable_help_flag = true,
        next_help_heading = "Options"
    )]
    Say {
        /// The text; - reads it from stdin
        #[arg(value_name = "TEXT", help_heading = "Arguments", allow_hyphen_values = true)]
        text: String,
        /// edge or elevenlabs (default: narration.provider)
        #[arg(long, value_name = "PROVIDER")]
        provider: Option<String>,
        /// A voice: an Edge ShortName (en-US-AriaNeural) or an ElevenLabs voice_id
        #[arg(long, value_name = "ID")]
        voice: Option<String>,
        /// The language, e.g. bs-BA (Edge picks a voice of it) or bs (ElevenLabs)
        #[arg(long, value_name = "CODE")]
        language: Option<String>,
        /// The folder for the files (default ~/CraftCrew/narration)
        #[arg(long, value_name = "DIR")]
        out: Option<std::path::PathBuf>,
        /// The file name without extension (default narration; -2, -3… when taken)
        #[arg(long, value_name = "NAME")]
        name: Option<String>,
        /// As JSON
        #[arg(long)]
        json: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
}

#[derive(Debug, Subcommand)]
enum TtsKeyCommand {
    /// Save the key: it is read from stdin or typed without echo, never given as an argument
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew tts key set   (the key on stdin, or typed when asked)",
        disable_help_flag = true,
        next_help_heading = "Options"
    )]
    Set {
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Remove the key from this Mac
    #[command(help_template = HELP_TEMPLATE, override_usage = "craftcrew tts key clear [--yes]", disable_help_flag = true, next_help_heading = "Options")]
    Clear {
        /// Do not ask for confirmation
        #[arg(long)]
        yes: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
}

#[derive(Debug, Subcommand)]
enum DepsCommand {
    /// Look again: every row, or the ones named
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew deps check [ID…] [--deep] [--json]",
        disable_help_flag = true,
        next_help_heading = "Options",
        after_help = "The exit code is 1 when a required row (ffmpeg, python, ffmpeg-skill) cannot be used."
    )]
    Check {
        /// ffmpeg, python, ffmpeg-skill, whisper, whisper-model, caption-font, homebrew (none: all)
        #[arg(value_name = "ID", help_heading = "Arguments")]
        ids: Vec<String>,
        /// Also run the slower checks: the tool pack's own doctor, whether whisper starts, Homebrew's version
        #[arg(long)]
        deep: bool,
        /// Print as JSON
        #[arg(long)]
        json: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Install what is missing: shows the plan, asks once, then runs it
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew deps install <ID…|--missing> [--yes] [--json]",
        disable_help_flag = true,
        next_help_heading = "Options",
        after_help = "A row is installed in one of three ways: a package manager command CraftCrew runs itself (Homebrew,\n\
                      winget, scoop), a command opened in a terminal window you finish yourself (anything that asks for a\n\
                      password, Homebrew's own installer), or a download checked against a pinned SHA-256 and unpacked\n\
                      under ~/.craftcrew/tools. Nothing runs before you agree. A row that needs Homebrew is not installed\n\
                      while Homebrew is missing: `craftcrew deps install homebrew` opens its installer. Each step is\n\
                      logged in ~/.craftcrew/logs/deps/<id>-install.log and written to the audit (`craftcrew audit`)."
    )]
    Install {
        /// ffmpeg, python, ffmpeg-skill, whisper, whisper-model, caption-font, homebrew
        #[arg(value_name = "ID", help_heading = "Arguments")]
        ids: Vec<String>,
        /// Every row that is not ok
        #[arg(long)]
        missing: bool,
        /// Do not ask before installing
        #[arg(long)]
        yes: bool,
        /// As JSON: the plan and the result with --yes, the plan alone (nothing installed) without
        #[arg(long)]
        json: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
}

#[derive(Debug, Subcommand)]
enum AgentsCommand {
    /// Install an agent CLI with its maker's installer, put it on PATH, and say how it is signed in
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew agents install <claude|codex|gemini|all> [--json]",
        disable_help_flag = true,
        next_help_heading = "Options",
        after_help = "Claude Code: claude.ai/install.sh (install.ps1 on Windows); Codex: chatgpt.com/codex/install.sh;\n\
                      Gemini: the Antigravity CLI, antigravity.google/cli/install.sh. A CLI that is there already is not\n\
                      installed again. Its folder is added to PATH when a new terminal would not find it (~/.zshrc,\n\
                      ~/.bash_profile or ~/.bashrc, fish's config.fish; on Windows the user's Path), then the sign-in\n\
                      is checked: `craftcrew agents sign-in <agent>` opens a terminal to sign in with your subscription."
    )]
    Install {
        /// claude, codex, gemini, or all three
        #[arg(value_name = "AGENT", help_heading = "Arguments")]
        agent: String,
        /// As JSON
        #[arg(long)]
        json: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Open a terminal that signs an agent CLI in with your subscription
    #[command(
        name = "sign-in",
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew agents sign-in <claude|codex|gemini>",
        disable_help_flag = true,
        next_help_heading = "Options",
        after_help = "Claude Code: `claude auth login` (choose your Claude.ai account), Codex: `codex login` (choose ChatGPT),\n\
                      Gemini: `agy` (sign in with your Google account). CraftCrew never signs in for you."
    )]
    SignIn {
        /// claude, codex or gemini
        #[arg(value_name = "AGENT", help_heading = "Arguments")]
        agent: String,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// The models and efforts each agent CLI offers, read from the CLI itself (kept a day)
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew agents models [claude|codex|gemini] [--refresh] [--json]",
        disable_help_flag = true,
        next_help_heading = "Options",
        after_help = "Codex: `codex debug models`; Claude Code: the aliases and efforts in `claude --help`; Gemini: `agy models`\n\
                      and the efforts in `agy --help`. The default effort is marked *. Kept in ~/.craftcrew/cache/agents/ for a\n\
                      day and while the CLI's version is the same; --refresh reads the CLIs again."
    )]
    Models {
        /// One agent: claude, codex or gemini (default: all three)
        #[arg(value_name = "AGENT", help_heading = "Arguments")]
        agent: Option<String>,
        /// Read the CLIs again instead of what was kept
        #[arg(long)]
        refresh: bool,
        /// As JSON
        #[arg(long)]
        json: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// What each agent can make from a prompt (pictures, video) and the programs that render code
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew agents capabilities [claude|codex|gemini] [--refresh] [--json]",
        disable_help_flag = true,
        next_help_heading = "Options",
        after_help = "Codex: its built-in image tool, from `codex features list` (the feature image_generation); Gemini: the\n\
                      Antigravity CLI's generate_image, assumed when agy is installed and signed in; Claude Code makes no\n\
                      picture. No agent makes a video on a subscription. Nothing is spent: only the sign-in and the\n\
                      feature list are asked (the list is kept a day; --refresh asks again). Never an API key."
    )]
    Capabilities {
        /// One agent: claude, codex or gemini (default: all three)
        #[arg(value_name = "AGENT", help_heading = "Arguments")]
        agent: Option<String>,
        /// Ask Codex for its feature list again instead of what was kept
        #[arg(long)]
        refresh: bool,
        /// As JSON
        #[arg(long)]
        json: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
}

#[derive(Debug, Subcommand)]
enum SkillsCommand {
    /// Every skill, built-in and yours (~/.craftcrew/skills), and whether agents may get it
    #[command(help_template = HELP_TEMPLATE, override_usage = "craftcrew skills list [<SEARCH>] [--all] [--json]", disable_help_flag = true, next_help_heading = "Options")]
    List {
        /// Only skills whose name or description contain these words
        #[arg(value_name = "SEARCH", help_heading = "Arguments")]
        search: Vec<String>,
        /// Also the skills in your own libraries (skills.sources: ~/.claude/skills, ~/.agents/skills), with what each is made of
        #[arg(long)]
        all: bool,
        /// As JSON
        #[arg(long)]
        json: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Copy a text skill of your libraries to ~/.craftcrew/skills (its frontmatter becomes name and description only)
    #[command(help_template = HELP_TEMPLATE, override_usage = "craftcrew skills import <ID>... [--as <NAME>] [--json]", disable_help_flag = true, next_help_heading = "Options")]
    Import {
        /// The skill's id (`craftcrew skills list --all`), e.g. claude:poster-rules
        #[arg(value_name = "ID", required = true, help_heading = "Arguments")]
        id: Vec<String>,
        /// The copy's name, when a skill of that name exists already
        #[arg(long = "as", value_name = "NAME")]
        as_name: Option<String>,
        /// As JSON
        #[arg(long)]
        json: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Check every app command the skills, templates and recipes name against the installed apps' command lists
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew skills check [<NAME>...] [--notes] [--json]",
        after_help = "Ends with 1 when a name is not a command. The lists are the ones CraftCrew stored for the installed versions; no app is started.",
        disable_help_flag = true,
        next_help_heading = "Options"
    )]
    Check {
        /// Only these: names of skills, ids of templates, names of recipes
        #[arg(value_name = "NAME", help_heading = "Arguments")]
        names: Vec<String>,
        /// Also what could not be decided (an app the text names has no whole list here)
        #[arg(long)]
        notes: bool,
        /// As JSON
        #[arg(long)]
        json: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// The skills a message would be given, each with why
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew skills preview [\"<PROMPT>\"] [--apps <A,B>] [--template <ID>] [--session <ID>] [--skills <A,B> | --default] [--json]",
        disable_help_flag = true,
        next_help_heading = "Options"
    )]
    Preview {
        /// The message
        #[arg(value_name = "PROMPT", help_heading = "Arguments")]
        prompt: Option<String>,
        /// The apps it may use, separated by commas
        #[arg(long, alias = "app", value_name = "A,B", value_delimiter = ',')]
        apps: Vec<String>,
        /// Its template (`craftcrew templates list`)
        #[arg(long, value_name = "ID")]
        template: Option<String>,
        /// A session: its choice of skills and its narrator count
        #[arg(long, value_name = "ID")]
        session: Option<String>,
        /// A choice to try instead, separated by commas (\"none\" for none)
        #[arg(long, value_name = "A,B", value_delimiter = ',', conflicts_with = "default")]
        skills: Option<Vec<String>>,
        /// The default choice, whatever the session chose
        #[arg(long)]
        default: bool,
        /// As JSON
        #[arg(long)]
        json: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
}

#[derive(Debug, Subcommand)]
enum HistoryCommand {
    /// Remove the steps of old tasks, old app commands, prompt files and old command lists
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew history prune --older-than <DAYS> [--dry-run] [--json]",
        disable_help_flag = true,
        next_help_heading = "Options",
        after_help = "Never removed: the audit, a task's prompt, answer and files, and the steps of each session's last message.\n\
                      To have it done once a day: craftcrew config set history.keep_events_days <DAYS> (and history.keep_days)."
    )]
    Prune {
        /// What is older than this many days goes
        #[arg(long, value_name = "DAYS", value_parser = clap::value_parser!(u32).range(1..=36_500))]
        older_than: u32,
        /// Only say what would go; nothing is removed
        #[arg(long)]
        dry_run: bool,
        /// Print as JSON
        #[arg(long)]
        json: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
}

#[derive(Debug, Subcommand)]
enum TemplatesCommand {
    /// Every template, built-in and yours (~/.craftcrew/templates), by category
    #[command(help_template = HELP_TEMPLATE, override_usage = "craftcrew templates list [<SEARCH>] [--json]", disable_help_flag = true, next_help_heading = "Options")]
    List {
        /// Only templates whose id, name, category or description contain these words
        #[arg(value_name = "SEARCH", help_heading = "Arguments")]
        search: Vec<String>,
        /// As JSON
        #[arg(long)]
        json: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// One template with its brief
    #[command(help_template = HELP_TEMPLATE, override_usage = "craftcrew templates show <ID> [--json]", disable_help_flag = true, next_help_heading = "Options")]
    Show {
        /// The template (`craftcrew templates list`)
        #[arg(value_name = "ID", help_heading = "Arguments")]
        id: String,
        /// As JSON
        #[arg(long)]
        json: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
}

#[derive(Debug, Subcommand)]
enum SessionCommand {
    /// The sessions, the one used last first
    #[command(help_template = HELP_TEMPLATE, override_usage = "craftcrew session list [--json]", disable_help_flag = true, next_help_heading = "Options")]
    List {
        /// As JSON
        #[arg(long)]
        json: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Send a message to a session (without --id: a new session); follows it like `craftcrew run`
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew session send [--id <SESSION>] \"<PROMPT>\" [--apps <A,B> | --app <APP>] [--agent claude|codex|gemini] [--model <M>] [--effort <E>] [--per-app | --single] [--template <ID>] [--skills <A,B>] [--narrator edge|elevenlabs [--voice <ID>] [--language <CODE>]] [--folder <DIR>]... [--image <FILE>]... [PERMISSION MODE] [--fresh] [--plan-first [--auto-accept] [--auto-next]] [--wait | --detach] [-f <FILE>]",
        disable_help_flag = true,
        next_help_heading = "Options",
        after_help = SESSION_HELP
    )]
    Send {
        /// The session (`craftcrew session list`); without it a new one is made
        #[arg(long, value_name = "SESSION")]
        id: Option<String>,
        /// The message (or -f FILE, or through stdin)
        #[arg(value_name = "PROMPT", help_heading = "Arguments")]
        prompt: Option<String>,
        /// Message from a file
        #[arg(short = 'f', long = "file", value_name = "FILE")]
        file: Option<std::path::PathBuf>,
        /// The apps the agent may use, separated by commas (default: the session's, else every installed app; it starts only the ones it needs); --app for the one app of a message to an agent per app
        #[arg(long, alias = "app", value_name = "A,B", value_delimiter = ',')]
        apps: Vec<String>,
        /// claude, codex or gemini (default: the session's, else default_agent)
        #[arg(long, value_name = "AGENT")]
        agent: Option<String>,
        /// Model (see `craftcrew agents models`); default: the session's, then [agents.<agent>] model; "default" for that again
        #[arg(long, value_name = "MODEL")]
        model: Option<String>,
        /// Effort (see `craftcrew agents models`); default: the session's, then [agents.<agent>] effort; "default" for that again
        #[arg(long, value_name = "EFFORT")]
        effort: Option<String>,
        /// A folder or file with the material to work from (repeatable)
        #[arg(long = "folder", value_name = "DIR")]
        folders: Vec<std::path::PathBuf>,
        /// A picture the agent sees with the prompt (repeatable; PNG, JPEG or WebP, the first 4 are shown): it is material too, so the apps can open it
        #[arg(long = "image", value_name = "FILE")]
        images: Vec<std::path::PathBuf>,
        /// The skills the session's agent gets from this message on, separated by commas (`craftcrew skills list [--all]`; \"none\" for none)
        #[arg(long, value_name = "A,B", value_delimiter = ',')]
        skills: Option<Vec<String>>,
        /// A prompt template (`craftcrew templates list`): the message says what you want, the agent shapes it into the template's brief and gets its skills; the session's work goes with it until --no-template or another one
        #[arg(long, value_name = "ID", conflicts_with = "no_template")]
        template: Option<String>,
        /// The session's work goes without its template from this message on
        #[arg(long)]
        no_template: bool,
        #[command(flatten)]
        permission: permission_args::PermissionArgs,
        /// The session's narrator from this message on: edge or elevenlabs (`craftcrew session narrator` changes it alone)
        #[arg(long, value_name = "PROVIDER")]
        narrator: Option<String>,
        /// The narrator's voice: an Edge ShortName or an ElevenLabs voice_id (with --narrator)
        #[arg(long, value_name = "ID", requires = "narrator")]
        voice: Option<String>,
        /// The narrator's language, e.g. bs-BA (Edge) or bs (ElevenLabs) (with --narrator)
        #[arg(long, value_name = "CODE", requires = "narrator")]
        language: Option<String>,
        /// Start a fresh agent conversation (with the session's journal) instead of resuming the last one
        #[arg(long)]
        fresh: bool,
        /// An agent per app from this message on (each message names one app with --app)
        #[arg(long, conflicts_with = "single")]
        per_app: bool,
        /// One agent for every app from this message on
        #[arg(long)]
        single: bool,
        /// Work in phases: a plan first (no app), then each phase waits for your decision (a template made for phases turns it on by itself)
        #[arg(long, conflicts_with = "no_plan")]
        plan_first: bool,
        /// With a --template made for phases: no plan, do it as one message
        #[arg(long)]
        no_plan: bool,
        /// Talk only: the agent answers in words, read only and with no app's tools; nothing is made. The session's messages stay so until --work or --plan-first
        #[arg(long, conflicts_with_all = ["plan_first", "template", "work"])]
        talk: bool,
        /// Work again after --talk or --plan-first: the agent tells talk from work itself (the default of a new session)
        #[arg(long, conflicts_with_all = ["plan_first", "no_plan"])]
        work: bool,
        /// The task this message answers (the one that asked a quiz or offered to start): it goes on in exactly that conversation
        #[arg(long, value_name = "TASK")]
        reply_to: Option<String>,
        /// With --plan-first: the plan and every phase that ends well are approved by themselves (default: sessions.auto_accept)
        #[arg(long)]
        auto_accept: bool,
        /// With --plan-first: after an approval the next phase starts by itself (default: sessions.auto_next)
        #[arg(long)]
        auto_next: bool,
        /// With --plan-first: follow the work until it stops at a decision or ends, then print the report
        #[arg(long, conflicts_with = "detach")]
        wait: bool,
        /// Just send and print the IDs
        #[arg(long)]
        detach: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Work in phases: the plan, each phase's state, the latest report, why it stopped
    #[command(help_template = HELP_TEMPLATE, override_usage = "craftcrew session phases <SESSION> [--json]", disable_help_flag = true, next_help_heading = "Options")]
    Phases {
        /// The session (`craftcrew session list`)
        #[arg(value_name = "SESSION", help_heading = "Arguments")]
        id: String,
        /// As JSON (the daemon's ProjectInfo)
        #[arg(long)]
        json: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Approve, improve or decline the plan or a phase (an approved one too, for a later look)
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew session decide <SESSION> plan|<N> approve|improve|decline [--comment <TEXT>] [--wait]",
        disable_help_flag = true,
        next_help_heading = "Options",
        after_help = PHASES_HELP
    )]
    Decide {
        /// The session (`craftcrew session list`)
        #[arg(value_name = "SESSION", help_heading = "Arguments")]
        id: String,
        /// plan, or a phase's number
        #[arg(value_name = "TARGET", help_heading = "Arguments")]
        target: String,
        /// approve, improve or decline
        #[arg(value_name = "DECISION", help_heading = "Arguments")]
        decision: String,
        /// What should change (needed with improve)
        #[arg(long, value_name = "TEXT")]
        comment: Option<String>,
        /// Follow the work until it stops at a decision or ends, then print the report
        #[arg(long)]
        wait: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Start the next phase (without Auto-next it waits for this)
    #[command(help_template = HELP_TEMPLATE, override_usage = "craftcrew session next <SESSION> [--wait]", disable_help_flag = true, next_help_heading = "Options")]
    Next {
        /// The session (`craftcrew session list`)
        #[arg(value_name = "SESSION", help_heading = "Arguments")]
        id: String,
        /// Follow the work until it stops at a decision or ends, then print the report
        #[arg(long)]
        wait: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Auto-accept and Auto-next of the session's work in phases, from its next decision on
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew session auto <SESSION> [--accept on|off] [--next on|off]",
        disable_help_flag = true,
        next_help_heading = "Options",
        after_help = PHASES_HELP
    )]
    Auto {
        /// The session (`craftcrew session list`)
        #[arg(value_name = "SESSION", help_heading = "Arguments")]
        id: String,
        /// Auto-accept: on or off
        #[arg(long, value_name = "on|off")]
        accept: Option<String>,
        /// Auto-next: on or off
        #[arg(long, value_name = "on|off")]
        next: Option<String>,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// End the session's work in phases (a phase still working is cancelled; the files stay)
    #[command(help_template = HELP_TEMPLATE, override_usage = "craftcrew session cancel-project <SESSION>", disable_help_flag = true, next_help_heading = "Options")]
    CancelProject {
        /// The session (`craftcrew session list`)
        #[arg(value_name = "SESSION", help_heading = "Arguments")]
        id: String,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// One agent for every app, or an agent per app, from the session's next message on
    #[command(help_template = HELP_TEMPLATE, override_usage = "craftcrew session mode <SESSION> single|per-app", disable_help_flag = true, next_help_heading = "Options")]
    Mode {
        /// The session (`craftcrew session list`)
        #[arg(value_name = "SESSION", help_heading = "Arguments")]
        id: String,
        /// single or per-app
        #[arg(value_name = "MODE", help_heading = "Arguments")]
        mode: String,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Who speaks the session's voice-overs (the agents' narrate tool), from its next message on
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew session narrator <SESSION> edge|elevenlabs|default [--voice <ID>] [--language <CODE>]",
        disable_help_flag = true,
        next_help_heading = "Options",
        after_help = "default: the narrator of the settings (`craftcrew tts status`). Voices: `craftcrew tts voices --provider <PROVIDER>`."
    )]
    Narrator {
        /// The session (`craftcrew session list`)
        #[arg(value_name = "SESSION", help_heading = "Arguments")]
        id: String,
        /// edge, elevenlabs, or default
        #[arg(value_name = "PROVIDER", help_heading = "Arguments")]
        provider: String,
        /// An Edge ShortName (bs-BA-VesnaNeural) or an ElevenLabs voice_id
        #[arg(long, value_name = "ID")]
        voice: Option<String>,
        /// e.g. bs-BA (Edge) or bs (ElevenLabs)
        #[arg(long, value_name = "CODE")]
        language: Option<String>,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// The agents of a session with an agent per app: app, agent, messages, context, state
    #[command(help_template = HELP_TEMPLATE, override_usage = "craftcrew session agents <SESSION> [--json]", disable_help_flag = true, next_help_heading = "Options")]
    Agents {
        /// The session (`craftcrew session list`)
        #[arg(value_name = "SESSION", help_heading = "Arguments")]
        id: String,
        /// As JSON
        #[arg(long)]
        json: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
}

const PHASES_HELP: &str = "Auto-accept: the plan and every phase that ends well are approved by themselves (as Approve; locked by hashes the same way).\n\
                           Auto-next: after an approval (yours or automatic) the next phase starts by itself; without it, it waits for `craftcrew session next`.\n\
                           Both: CraftCrew works from the plan to the last phase without stopping.\n\n\
                           Examples:\n  craftcrew session send --plan-first --wait \"A 15 s promo video with a voice-over\"\n  \
                           craftcrew session decide k3x9q2 plan approve --wait\n  craftcrew session decide k3x9q2 2 improve --comment \"Slower, warmer voice\" --wait\n  \
                           craftcrew session auto k3x9q2 --accept on --next on";

const SESSION_HELP: &str = "Every message of a session works in ~/CraftCrew/sessions/<SESSION>/ and continues the agent's session of the\n\
                            message before (Claude --resume, Codex exec resume, Gemini --conversation), so it remembers what was said and\n\
                            done. A message to another agent starts its own session and is told what came before. Sessions are independent of each other.\n\n\
                            When the last conversation's context grew past sessions.fresh_after_tokens (150000 by default), or with\n\
                            --fresh, the message starts a fresh agent conversation with the session's journal (crew.md) instead.\n\n\
                            A new session has an agent per app (sessions.default_mode; --single for one agent): a message for one app\n\
                            (--app) resumes only that app's own conversation, one for several apps goes through a coordinator; the journal\n\
                            is what the agents share (`craftcrew session agents <SESSION>`).\n\n\
                            Without --skills a session's agent gets the skills that fit each message: the ones for its apps and its words, at most 11\n\
                            built-in ones (`craftcrew skills preview`). --skills gives exactly the named ones, also a text skill of your own\n\
                            libraries by its id (claude:<NAME>, `craftcrew skills list --all`).\n\n\
                            Examples:\n  craftcrew session send \"Draw a fox logo\"\n  craftcrew session send --id k3x9q2 \"Make it red and export a PNG\"\n  \
                            craftcrew session send --skills brand-kit,promo-video \"A 15 s promo for the app\"";

#[derive(Debug, Subcommand)]
enum AppsCommand {
    /// One app's state
    #[command(help_template = HELP_TEMPLATE, override_usage = "craftcrew apps status <APP> [--json]", disable_help_flag = true, next_help_heading = "Options")]
    Status {
        /// The app, as `craftcrew apps` names it (vectorcraft, photocraft, …)
        #[arg(value_name = "APP", help_heading = "Arguments")]
        app: String,
        /// Print as JSON
        #[arg(long)]
        json: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Start an installed app with the control channel (or attach if it already has one)
    #[command(help_template = HELP_TEMPLATE, override_usage = "craftcrew apps start <APP>", disable_help_flag = true, next_help_heading = "Options")]
    Start {
        /// The app, as `craftcrew apps` names it (vectorcraft, photocraft, …)
        #[arg(value_name = "APP", help_heading = "Arguments")]
        app: String,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Quit the app normally (it asks about saving changes)
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew apps stop <APP> [--force]\n       craftcrew apps stop --started [--force]",
        disable_help_flag = true,
        next_help_heading = "Options"
    )]
    Stop {
        /// The app, as `craftcrew apps` names it (vectorcraft, photocraft, …)
        #[arg(value_name = "APP", help_heading = "Arguments", required_unless_present = "started", conflicts_with = "started")]
        app: Option<String>,
        /// Quit every app CraftCrew started itself (not the ones you opened), one after another
        #[arg(long)]
        started: bool,
        /// Send SIGTERM instead of quitting normally (unsaved changes are lost)
        #[arg(long)]
        force: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Quit the app normally and start it with the control channel (asks for confirmation)
    #[command(help_template = HELP_TEMPLATE, override_usage = "craftcrew apps restart <APP> [--yes] [--force]", disable_help_flag = true, next_help_heading = "Options")]
    Restart {
        /// The app, as `craftcrew apps` names it (vectorcraft, photocraft, …)
        #[arg(value_name = "APP", help_heading = "Arguments")]
        app: String,
        /// Don't ask (for scripts)
        #[arg(long)]
        yes: bool,
        /// Quit with SIGTERM instead of normally
        #[arg(long)]
        force: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Turn the channel on also when the app is opened from the Dock or Finder (launchctl setenv)
    #[command(name = "always-on", help_template = HELP_TEMPLATE, override_usage = "craftcrew apps always-on <APP> [--off]", disable_help_flag = true, next_help_heading = "Options")]
    AlwaysOn {
        /// The app, as `craftcrew apps` names it (vectorcraft, photocraft, …)
        #[arg(value_name = "APP", help_heading = "Arguments")]
        app: String,
        /// Turn it off
        #[arg(long)]
        off: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
}

#[derive(Debug, Subcommand)]
enum AppCommand {
    /// Commands the installed version knows, sorted into read, modify and risky
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew app <APP> commands [--filter <TEXT>] [--version <VERSION>] [--refresh | --headless] [--json]",
        disable_help_flag = true,
        next_help_heading = "Options",
        after_help = "The app itself gives the list (engine.commands). CraftCrew reads it when it connects to\n\
                      the app and keeps it per version, so it can be seen even when the app is not running.\n\
                      --headless reads it from the installed <app>-cli instead, with a scratch HOME and profile:\n\
                      the app is never opened, so the commands only its window has are missing."
    )]
    Commands {
        /// Only commands whose id or label contains this text
        #[arg(long, value_name = "TEXT")]
        filter: Option<String>,
        /// Another saved version (default: the installed one)
        #[arg(long, value_name = "VERSION")]
        version: Option<String>,
        /// Read the list from the app again (it must be running with the channel)
        #[arg(long)]
        refresh: bool,
        /// Read the list now from the installed <app>-cli, headless (never opens the app)
        #[arg(long, conflicts_with = "refresh")]
        headless: bool,
        /// Print as JSON
        #[arg(long)]
        json: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// What's new: commands added, removed and changed between two saved versions
    #[command(help_template = HELP_TEMPLATE, override_usage = "craftcrew app <APP> diff <OLD> <NEW> [--json]", disable_help_flag = true, next_help_heading = "Options")]
    Diff {
        /// Older version, e.g. 0.8.0
        #[arg(value_name = "OLD", help_heading = "Arguments")]
        old: String,
        /// Newer version, e.g. 0.9.0
        #[arg(value_name = "NEW", help_heading = "Arguments")]
        new: String,
        /// Print as JSON
        #[arg(long)]
        json: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// New commands waiting for your review, with the version they came in and the word that made them suspicious
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew app <APP> unreviewed [--json]",
        disable_help_flag = true,
        next_help_heading = "Options",
        after_help = "A command new in a version, which the rules take for an edit only by default and whose id or\n\
                      parameters have a word such as delete, replace, load or publish, waits for your review: until\n\
                      then the Standard mode asks before an agent uses it and Auto refuses it.\n\
                      `craftcrew app <APP> review <ID> --as edit|risky` decides it for every version from then on."
    )]
    Unreviewed {
        /// Print as JSON
        #[arg(long)]
        json: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Review a command: an edit (allowed as edits are) or risky (asked about), for every version from now on
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew app <APP> review <ID> --as <edit|risky>\n       craftcrew app <APP> review --reset <ID>",
        disable_help_flag = true,
        next_help_heading = "Options"
    )]
    Review {
        /// Command id, e.g. variable.loadLibrary
        #[arg(value_name = "ID", help_heading = "Arguments", required_unless_present = "reset")]
        id: Option<String>,
        /// What it is: edit or risky
        #[arg(long = "as", value_name = "VERDICT", required_unless_present = "reset", conflicts_with = "reset")]
        verdict: Option<craftcrew_proto::ReviewVerdict>,
        /// Forget the review of this command
        #[arg(long, value_name = "ID")]
        reset: Option<String>,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Send a control channel method (e.g. engine.execute, ui.inspect, document.list)
    #[command(help_template = HELP_TEMPLATE, override_usage = "craftcrew app <APP> call <METHOD> [JSON] [--read]", disable_help_flag = true, next_help_heading = "Options")]
    Call {
        /// Method, e.g. engine.execute
        #[arg(value_name = "METHOD", help_heading = "Arguments")]
        method: String,
        /// Parameters as a JSON object (default {})
        #[arg(value_name = "JSON", help_heading = "Arguments", allow_hyphen_values = true)]
        params: Option<String>,
        /// The method only reads: after a connection error, try once more
        #[arg(long)]
        read: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// The app's interface state (ui.inspect)
    #[command(help_template = HELP_TEMPLATE, override_usage = "craftcrew app <APP> inspect", disable_help_flag = true, next_help_heading = "Options")]
    Inspect {
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Screenshot of the app's window as PNG (default in ~/CraftCrew/screenshots)
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew app <APP> screenshot [--out <FILE>] [--focus]",
        disable_help_flag = true,
        next_help_heading = "Options",
        after_help = "The window is not raised and does not take focus, so a covered or minimized window gives no screenshot; --focus helps then."
    )]
    Screenshot {
        /// Where to save the PNG
        #[arg(long, value_name = "FILE")]
        out: Option<std::path::PathBuf>,
        /// Raise the window above the others before the screenshot (takes focus)
        #[arg(long)]
        focus: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
}

#[derive(Debug, Subcommand)]
enum RecipeCommand {
    /// Built-in recipes and yours
    #[command(help_template = HELP_TEMPLATE, override_usage = "craftcrew recipe list [--json]", disable_help_flag = true, next_help_heading = "Options")]
    List {
        /// Print as JSON
        #[arg(long)]
        json: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// What a recipe does: variables, steps, check
    #[command(help_template = HELP_TEMPLATE, override_usage = "craftcrew recipe show <NAME|FILE>", disable_help_flag = true, next_help_heading = "Options")]
    Show {
        /// Recipe name or path to a .toml file
        #[arg(value_name = "NAME|FILE", help_heading = "Arguments")]
        recipe: String,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Run a recipe (or only show the steps with --dry-run)
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew recipe run <NAME|FILE> [--var <K=V>]… [PERMISSION MODE] [--dry-run] [--detach]",
        disable_help_flag = true,
        next_help_heading = "Options",
        after_help = "A chosen mode (--permissions, --read-only, --dangerously-skip-permissions) replaces the mode of every step.\n\n\
                      Examples:\n  craftcrew recipe run raw-to-pdf --var raw=~/Pictures/concert.raw --dry-run\n  craftcrew recipe run ./my-recipe.toml --yolo"
    )]
    Run {
        /// Recipe name or path to a .toml file
        #[arg(value_name = "NAME|FILE", help_heading = "Arguments")]
        recipe: String,
        /// Recipe variable, name=value (can be repeated)
        #[arg(long = "var", value_name = "K=V")]
        vars: Vec<String>,
        #[command(flatten)]
        permission: permission_args::PermissionArgs,
        /// Only show the resolved steps, apps, prompts and modes; start nothing
        #[arg(long)]
        dry_run: bool,
        /// Just start and print the ID
        #[arg(long)]
        detach: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Recipe runs, newest first
    #[command(help_template = HELP_TEMPLATE, override_usage = "craftcrew recipe runs [--limit <N>] [--json]", disable_help_flag = true, next_help_heading = "Options")]
    Runs {
        /// At most this many
        #[arg(long, value_name = "N", default_value_t = 20)]
        limit: u32,
        /// Print as JSON
        #[arg(long)]
        json: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Pick the result of one step (e.g. after "Better of two") and open it in the app
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew recipe pick <ID> <STEP>",
        disable_help_flag = true,
        next_help_heading = "Options",
        after_help = "The picked step's result (`result.*` in its task's folder) opens as a new document in\n\
                      the app with a window. Example: craftcrew recipe pick k3x9p2 b"
    )]
    Pick {
        /// Run ID (`craftcrew recipe runs`)
        #[arg(value_name = "ID", help_heading = "Arguments")]
        id: String,
        /// The step whose result you pick (in the better-of-two recipe: a or b)
        #[arg(value_name = "STEP", help_heading = "Arguments")]
        step: String,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Run a run's failed and unfinished steps again
    #[command(help_template = HELP_TEMPLATE, override_usage = "craftcrew recipe resume <ID> [--detach]", disable_help_flag = true, next_help_heading = "Options")]
    Resume {
        /// Run ID (`craftcrew recipe runs`)
        #[arg(value_name = "ID", help_heading = "Arguments")]
        id: String,
        /// Just start
        #[arg(long)]
        detach: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
}

#[derive(Debug, Subcommand)]
enum ExchangeCommand {
    /// Delete files older than the given number of days (after a confirmation); CraftCrew never deletes them by itself
    #[command(help_template = HELP_TEMPLATE, override_usage = "craftcrew exchange clean --older-than <DAYS> [--yes] [--json]", disable_help_flag = true, next_help_heading = "Options")]
    Clean {
        /// Age in days (e.g. 30)
        #[arg(long, value_name = "DAYS")]
        older_than: String,
        /// Don't ask (for scripts)
        #[arg(long)]
        yes: bool,
        /// Print as JSON
        #[arg(long)]
        json: bool,
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
}

#[derive(Debug, Subcommand)]
enum ConfigCommand {
    /// Path to config.toml (creates it with default values if missing)
    #[command(help_template = HELP_TEMPLATE, override_usage = "craftcrew config path", disable_help_flag = true, next_help_heading = "Options")]
    Path {
        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Show a setting's value, e.g. `default_permission` or `apps.photocraft.control_port`
    #[command(help_template = HELP_TEMPLATE, override_usage = "craftcrew config get <KEY>", disable_help_flag = true, next_help_heading = "Options")]
    Get {
        /// Setting, as a dotted path (e.g. concurrency.global)
        #[arg(value_name = "KEY", help_heading = "Arguments")]
        key: String,

        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
    /// Change a setting; comments in the file stay
    #[command(
        help_template = HELP_TEMPLATE,
        override_usage = "craftcrew config set <KEY> <VALUE>",
        disable_help_flag = true,
        next_help_heading = "Options",
        after_help = "Examples:\n  craftcrew config set default_permission dangerous\n  craftcrew config set concurrency.global 4\n  \
                      craftcrew config set app_dirs /Applications,~/Applications\n  craftcrew config set apps.photocraft.control_port 7878"
    )]
    Set {
        /// Setting, as a dotted path (e.g. apps.photocraft.control_port)
        #[arg(value_name = "KEY", help_heading = "Arguments")]
        key: String,

        /// New value; lists as a,b or ["a", "b"]
        #[arg(value_name = "VALUE", help_heading = "Arguments", allow_hyphen_values = true)]
        value: String,

        /// Show help
        #[arg(short = 'h', long = "help", action = ArgAction::Help)]
        help: Option<bool>,
    },
}

/// The command line: `args` as `std::env::args_os()` gives them, the program's name first. The
/// `craftcrew` binary calls it, and so does `craftcrew-app` for everything but its window (it carries
/// the whole CLI, the daemon among it, so one program is enough).
pub fn main_from<I, T>(args: I) -> ExitCode
where
    I: IntoIterator<Item = T>,
    T: Into<std::ffi::OsString> + Clone,
{
    let args: Vec<std::ffi::OsString> = args.into_iter().map(Into::into).collect();
    // With `--json` a script reads stdout: an error goes there too, as one JSON object.
    let as_json = args.iter().skip(1).take_while(|a| *a != "--").any(|a| a == "--json");
    let cli = match Cli::try_parse_from(&args) {
        Ok(cli) => cli,
        // Help and the version are not errors; clap prints them and ends with 0.
        Err(e) if !e.use_stderr() || !as_json => e.exit(),
        Err(e) => {
            let message = e.render().to_string();
            let message = message.trim().strip_prefix("error: ").unwrap_or(message.trim());
            outln!("{}", exit::json(message, exit::Exit::Usage));
            return ExitCode::from(exit::Exit::Usage.code());
        }
    };
    let result = match cli.command {
        Some(Command::Run { prompt, file, apps, all, mode, agent, input, folders, images, permission, max_turns, model, effort, detach, .. }) => {
            cmd_run(prompt, file, apps, all, mode, agent, input, folders, images, &permission, max_turns, &model, &effort, detach)
        }
        Some(Command::Transfer { from, to, format, as_, name, with_agent, agent, permission, detach, .. }) => {
            cmd_transfer(&from, &to, format, &as_, name, with_agent, agent, &permission, detach)
        }
        Some(Command::Recipe { action, .. }) => cmd_recipe(action),
        Some(Command::Exchange { action: ExchangeCommand::Clean { older_than, yes, json, .. }, .. }) => {
            transfer_cmd::parse_days(&older_than).and_then(|days| daemon().and_then(|c| transfer_cmd::clean(&c, days, yes, json)))
        }
        Some(Command::Daemon { foreground, stop, status, if_idle, other_build, .. }) => cmd_daemon(foreground, stop, status, if_idle, other_build),
        Some(Command::Apps { json, action: None, .. }) => cmd_apps(json),
        Some(Command::Apps { action: Some(action), .. }) => cmd_apps_action(action),
        Some(Command::App { app, action, .. }) => cmd_app(&app, action),
        Some(Command::Updates { refresh, json, .. }) => cmd_updates(refresh, json),
        Some(Command::Install { app, yes, .. }) => parse_app(&app).and_then(|app| cmd_install(&[app], InstallAction::Install, yes)),
        Some(Command::Update { app: Some(app), yes, .. }) => parse_app(&app).and_then(|app| cmd_install(&[app], InstallAction::Update, yes)),
        Some(Command::Update { app: None, yes, .. }) => cmd_update_all(yes),
        Some(Command::InstallCli { app, yes, .. }) => parse_app(&app).and_then(|app| cmd_install(&[app], InstallAction::InstallCli, yes)),
        Some(Command::Rollback { app, yes, .. }) => parse_app(&app).and_then(|app| cmd_install(&[app], InstallAction::Rollback, yes)),
        Some(Command::Build { app, git_ref, yes, .. }) => parse_app(&app).and_then(|app| cmd_build(app, git_ref.as_deref(), yes)),
        Some(Command::Doctor { json, .. }) => cmd_doctor(json),
        Some(Command::Deps { action: None, json, .. }) => daemon().and_then(|c| deps_cmd::list(c, json)),
        Some(Command::Deps { action: Some(DepsCommand::Check { ids, deep, json, .. }), .. }) => {
            daemon().and_then(|c| deps_cmd::check(c, &ids, deep, json))
        }
        Some(Command::Deps { action: Some(DepsCommand::Install { ids, missing, yes, json, .. }), .. }) => {
            daemon().and_then(|c| deps_cmd::install(c, &ids, missing, yes, json))
        }
        Some(Command::Images { action, .. }) => daemon().and_then(|c| images_cmd::run(c, action)),
        Some(Command::Tasks { state, app, limit, json, .. }) => cmd_tasks(state, app, limit, json),
        Some(Command::Show { id, json, .. }) => daemon().and_then(|c| tasks_cmd::show(&c, &id, json)),
        Some(Command::Attach { what, .. }) => daemon().and_then(|c| tasks_cmd::attach(&c.with_timeout(APP_REQUEST_TIMEOUT), &what)),
        Some(Command::Continue { id, prompt, file, model, effort, detach, .. }) => run::read_prompt(prompt, file.as_deref()).and_then(|prompt| {
            daemon().and_then(|c| tasks_cmd::continue_task(&c.with_timeout(APP_REQUEST_TIMEOUT), &id, &prompt, model, effort, detach))
        }),
        Some(Command::Resume { id, detach, .. }) => daemon().and_then(|c| tasks_cmd::resume(&c.with_timeout(APP_REQUEST_TIMEOUT), &id, detach)),
        Some(Command::Cancel { id, .. }) => daemon().and_then(|c| tasks_cmd::cancel(&c, id.as_deref())),
        Some(Command::Open { id, .. }) => daemon().and_then(|c| tasks_cmd::open(&c, &id)),
        Some(Command::Approvals { watch: true, .. }) => daemon().and_then(|c| approval_prompt::watch(&c, None)),
        Some(Command::Approvals { all, json, .. }) => cmd_approvals(all, json),
        Some(Command::Approve { id, deny, always, always_command, .. }) => cmd_approve(id, deny, always, always_command),
        Some(Command::Mcp { task: Some(task), .. }) => {
            daemon_client::set_client(&format!("hub:{task}"));
            daemon()
        }
        .and_then(|c| {
            let timeout = bridge_timeout(approval_timeout_s(&c), job_request_timeout());
            mcp_bridge::serve(c.with_timeout(timeout), &task)
        }),
        Some(Command::Mcp { task: None, .. }) => {
            daemon_client::set_client("craftcrew-mcp");
            daemon_client::Link::open(APP_REQUEST_TIMEOUT).and_then(mcp_control::serve)
        }
        Some(Command::Permissions { apps, choice, json, .. }) => cmd_permissions(&apps, &choice, json),
        Some(Command::Audit { verify: true, json, .. }) => cmd_audit_verify(json),
        Some(Command::Audit { dangerous, limit, json, .. }) => cmd_audit(dangerous, limit, json),
        Some(Command::History { action: HistoryCommand::Prune { older_than, dry_run, json, .. }, .. }) => {
            daemon().and_then(|c| history_cmd::prune(c, older_than, dry_run, json))
        }
        Some(Command::Session { action, .. }) => cmd_session(action),
        Some(Command::Skills { action: SkillsCommand::List { search, all, json, .. }, .. }) => {
            daemon().and_then(|c| skills_cmd::list(&c, &search, all, json))
        }
        Some(Command::Skills { action: SkillsCommand::Import { id, as_name, json, .. }, .. }) => {
            daemon().and_then(|c| skills_cmd::import(&c, &id, as_name.as_deref(), json))
        }
        Some(Command::Skills { action: SkillsCommand::Check { names, notes, json, .. }, .. }) => {
            daemon().and_then(|c| skills_cmd::check(&c, &names, notes, json))
        }
        Some(Command::Skills { action: SkillsCommand::Preview { prompt, apps, template, session, skills, default, json, .. }, .. }) => {
            let skills: Option<Vec<String>> =
                skills.map(|list| list.into_iter().map(|s| s.trim().to_owned()).filter(|s| !s.is_empty() && s != "none").collect());
            let apps = apps.iter().filter(|a| !a.trim().is_empty()).map(|a| parse_app(a)).collect::<Result<Vec<_>, _>>();
            apps.and_then(|apps| {
                let params = serde_json::json!({
                    "prompt": prompt.unwrap_or_default(), "apps": apps, "template": template, "session": session, "skills": skills, "default": default,
                });
                daemon().and_then(|c| skills_cmd::preview(&c, &params, json))
            })
        }
        Some(Command::Templates { action: TemplatesCommand::List { search, json, .. }, .. }) => {
            daemon().and_then(|c| session_cmd::templates(&c, &search, json))
        }
        Some(Command::Templates { action: TemplatesCommand::Show { id, json, .. }, .. }) => {
            daemon().and_then(|c| session_cmd::template(&c, &id, json))
        }
        Some(Command::Agents { action: AgentsCommand::Install { agent, json, .. }, .. }) => {
            agents_cmd::install_targets(&agent).and_then(|agents| daemon().and_then(|c| agents_cmd::install(c, &agents, json)))
        }
        Some(Command::Agents { action: AgentsCommand::SignIn { agent, .. }, .. }) => agent
            .parse::<craftcrew_proto::AgentKind>()
            .map_err(|e| e.to_string())
            .and_then(|agent| daemon().and_then(|c| agents_cmd::sign_in(c, agent))),
        Some(Command::Agents { action: AgentsCommand::Models { agent, refresh, json, .. }, .. }) => agent
            .as_deref()
            .map(|a| a.parse::<craftcrew_proto::AgentKind>().map_err(|e| e.to_string()))
            .transpose()
            .and_then(|agent| daemon().and_then(|c| agents_cmd::models(c, agent, refresh, json))),
        Some(Command::Agents { action: AgentsCommand::Capabilities { agent, refresh, json, .. }, .. }) => agent
            .as_deref()
            .map(|a| a.parse::<craftcrew_proto::AgentKind>().map_err(|e| e.to_string()))
            .transpose()
            .and_then(|agent| daemon().and_then(|c| agents_cmd::capabilities(c, agent, refresh, json))),
        Some(Command::Tts { action, .. }) => cmd_tts(action),
        Some(Command::Config { action, .. }) => cmd_config(action),
        // `craftcrew` alone shows what it is.
        None => Cli::command().print_help().map_err(|e| format!("cannot print the help: {e}")),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            let exit = exit::of(&e);
            // An error without words: the command has printed what there is to say (where the
            // work stopped for the user; a check that printed its findings; with `--json` the
            // data that says what is wrong).
            if !e.is_empty() {
                if as_json {
                    outln!("{}", exit::json(&e, exit));
                } else {
                    eprintln!("error: {e}");
                }
            }
            ExitCode::from(exit.code())
        }
    }
}

/// The daemon for this `~/.craftcrew`, started if needed.
fn daemon() -> Result<Client, String> {
    let paths = Paths::from_env().map_err(|e| e.to_string())?;
    let (client, _, _) = daemon_client::connect_or_start(&paths).map_err(|e| exit::with(exit::Exit::NoDaemon, e))?;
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
    let apps: Vec<AppStatus> = serde_json::from_value(value).map_err(|e| format!("unexpected answer from the daemon: {e}"))?;
    for s in &apps {
        out!("{}", describe_app(s));
    }
    Ok(())
}

fn parse_app(name: &str) -> Result<CraftApp, String> {
    name.trim().to_ascii_lowercase().parse::<CraftApp>().map_err(|e| exit::with(exit::Exit::Usage, e.to_string()))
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
        AppsCommand::Stop { app: Some(app), force, .. } => {
            let app = parse_app(&app)?;
            let stopped: AppStopped = call(&daemon()?, "apps.stop", json!({"app": app, "force": force}))?;
            outln!("{}", describe_stopped(&stopped));
        }
        AppsCommand::Stop { app: None, force, .. } => {
            let results: Vec<StartedStopped> = call(&daemon()?, "apps.stop_started", json!({"force": force}))?;
            out!("{}", describe_stopped_started(&results));
            if results.iter().any(|r| r.outcome != StopOutcome::Stopped) {
                return Err("not every app CraftCrew started has quit".into());
            }
        }
        AppsCommand::Restart { app, yes, force, .. } => {
            let app = parse_app(&app)?;
            let client = daemon()?;
            let status: AppStatus = call(&client, "apps.status", json!({"app": app}))?;
            let name = app.display_name();
            let pid = status.pid.unwrap_or(0);
            let question = match status.state {
                AppState::NotInstalled => return Err(format!("{name} is not installed")),
                AppState::NotRunning => None,
                AppState::RunningWithoutChannel => Some(format!(
                    "{name} is running without the control channel (pid {pid}). It will be quit normally (you can save your changes) and started with the channel. Continue?"
                )),
                AppState::RunningWithChannel => {
                    Some(format!("{name} is running (pid {pid}). It will be quit normally (you can save your changes) and started again. Continue?"))
                }
            };
            if let (Some(q), false) = (question, yes)
                && !confirm(&q)?
            {
                return Err("cancelled".into());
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
                    "{name}: the channel is turned on also when the app is opened from the Dock or Finder (port {}).",
                    result.port.map_or_else(|| "?".to_owned(), |p| p.to_string())
                );
                outln!(
                    "Applies from the next launch; an app that is already running must be restarted. The daemon renews it after the computer restarts."
                );
                for (k, v) in &result.vars {
                    outln!("  launchctl setenv {k} {v}");
                }
            } else {
                outln!("{name}: the channel is no longer turned on when the app is opened from the Dock or Finder.");
            }
        }
    }
    Ok(())
}

/// How long `craftcrew app` waits for the daemon: an app has 55 s to answer, and a long PhotoCraft
/// job up to 10 minutes.
const APP_REQUEST_TIMEOUT: Duration = Duration::from_secs(11 * 60);

/// How long a request that may follow a long job of a video or audio app waits for the daemon
/// (a hub call, `craftcrew app call`): as long as the daemon follows one (`[hub] job_minutes`)
/// and a little more, so the daemon's answer, not this deadline, ends it.
fn job_request_timeout() -> Duration {
    let job = Paths::from_env().ok().and_then(|paths| craftcrew_core::config::load_config(&paths).ok()).map(|config| config.hub.job_limit());
    job.map_or(APP_REQUEST_TIMEOUT, |job| APP_REQUEST_TIMEOUT.max(job + Duration::from_secs(120)))
}

/// How long a task's bridge waits for one tool call: the daemon may first wait for the user's
/// approval (`approval_timeout_s`) and then for the app (a long job as long as the daemon
/// follows one), so the bridge waits for both. With a fixed wait, an approval timeout set above
/// it would end the call here while the daemon still waits for the user.
fn bridge_timeout(approval_timeout_s: u64, app: Duration) -> Duration {
    app.saturating_add(Duration::from_secs(approval_timeout_s))
}

/// `approval_timeout_s` as the daemon reads it now (its default when it cannot be asked).
fn approval_timeout_s(client: &Client) -> u64 {
    let default = craftcrew_core::config::Config::default().approval_timeout_s;
    let reply = client.request("config.get", json!({"key": "approval_timeout_s"})).ok();
    reply.as_ref().and_then(|r| r["value"].as_str()).and_then(|v| v.parse().ok()).unwrap_or(default)
}

fn cmd_app(app: &str, action: AppCommand) -> Result<(), String> {
    let app = parse_app(app)?;
    // A call may start a long export or render, which the daemon follows to its end.
    let long = matches!(action, AppCommand::Call { .. });
    let client = daemon()?.with_timeout(if long { job_request_timeout() } else { APP_REQUEST_TIMEOUT });
    match action {
        AppCommand::Call { method, params, read, .. } => {
            let params: Value = match params {
                Some(text) => serde_json::from_str(&text).map_err(|e| format!("the parameters are not valid JSON: {e}"))?,
                None => json!({}),
            };
            if !params.is_object() {
                return Err("the parameters must be a JSON object, e.g. '{\"command\":\"file.new\"}'".into());
            }
            let result = request(&client, "app.call", json!({"app": app, "method": method, "params": params, "read": read}))?;
            outln!("{}", serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?);
        }
        AppCommand::Inspect { .. } => {
            let result = request(&client, "app.inspect", json!({"app": app}))?;
            outln!("{}", serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?);
        }
        AppCommand::Commands { filter, version, refresh, headless, json, .. } => {
            let value = request(
                &client,
                "app.commands",
                json!({"app": app, "version": version, "filter": filter, "refresh": refresh, "headless": headless}),
            )?;
            if json {
                outln!("{}", serde_json::to_string_pretty(&value).map_err(|e| e.to_string())?);
            } else {
                let list: AppCommands = serde_json::from_value(value).map_err(|e| format!("unexpected answer from the daemon: {e}"))?;
                out!("{}", describe_commands(&list, filter.as_deref()));
            }
        }
        AppCommand::Diff { old, new, json, .. } => {
            let value = request(&client, "app.diff", json!({"app": app, "old": old, "new": new}))?;
            if json {
                outln!("{}", serde_json::to_string_pretty(&value).map_err(|e| e.to_string())?);
            } else {
                let diff: CommandsDiff = serde_json::from_value(value).map_err(|e| format!("unexpected answer from the daemon: {e}"))?;
                out!("{}", describe_diff(&diff));
            }
        }
        AppCommand::Unreviewed { json, .. } => {
            let value = request(&client, "app.whats_new", json!({"app": app}))?;
            let news: Vec<WhatsNew> = serde_json::from_value(value).map_err(|e| format!("unexpected answer from the daemon: {e}"))?;
            if json {
                let waiting: Vec<&Unreviewed> = news.iter().flat_map(|n| &n.unreviewed).collect();
                outln!("{}", serde_json::to_string_pretty(&waiting).map_err(|e| e.to_string())?);
            } else {
                out!("{}", describe_unreviewed(app, news.first()));
            }
        }
        AppCommand::Review { id, verdict, reset, .. } => {
            let (command, verdict) = match (reset, id, verdict) {
                (Some(command), _, _) => (command, None),
                (None, Some(command), Some(verdict)) => (command, Some(verdict)),
                _ => return Err("give a command and `--as edit|risky`, or `--reset <ID>`".into()),
            };
            request(&client, "app.review", json!({"app": app, "command": command, "verdict": verdict}))?;
            let name = app.display_name();
            match verdict {
                Some(craftcrew_proto::ReviewVerdict::Edit) => outln!("{name}: `{command}` is an edit from now on (in every version)."),
                Some(craftcrew_proto::ReviewVerdict::Risky) => outln!("{name}: `{command}` is risky from now on: Standard asks, Auto refuses."),
                None => outln!("{name}: the review of `{command}` is forgotten."),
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
                    format!("{e}\nif the window is covered or minimized: `craftcrew app {app} screenshot --focus` raises it above the others (takes focus)")
                }
            })?;
            let path = shot["path"].as_str().unwrap_or("?");
            outln!("{path} ({}×{}, {} B)", shot["width"], shot["height"], shot["bytes"]);
        }
    }
    Ok(())
}

/// `n` with the form that goes with it: `forms` for 1 and for the rest (`1 command`,
/// `12 commands`).
fn count(n: usize, forms: [&str; 2]) -> String {
    let [one, many] = forms;
    format!("{n} {}", if n == 1 { one } else { many })
}

const COMMANDS: [&str; 2] = ["command", "commands"];

/// One line per command: kind, id, label, and for a risky one what makes it so.
fn command_lines(commands: &[CommandInfo], mark: &str) -> String {
    let width = commands.iter().map(|c| c.id.chars().count()).max().unwrap_or(0).min(44);
    let mut text = String::new();
    for c in commands {
        let mut line = format!("{mark}{:<7}  {:<width$}  {}", c.kind.label(), c.id, c.label.as_deref().unwrap_or(""));
        match (c.risk, &c.note) {
            (Some(risk), Some(note)) => line.push_str(&format!(" — {}: {note}", risk.label())),
            (Some(risk), None) => line.push_str(&format!(" — {}", risk.label())),
            // Risky by the user's review.
            (None, Some(note)) if c.kind == CommandKind::Risky => line.push_str(&format!(" — {note}")),
            _ => {}
        }
        text.push_str(line.trim_end());
        text.push('\n');
    }
    text
}

fn describe_commands(list: &AppCommands, filter: Option<&str>) -> String {
    let name = list.app.display_name();
    let by_kind = |k: CommandKind| list.commands.iter().filter(|c| c.kind == k).count();
    let kinds = format!("read {}, modify {}, risky {}", by_kind(CommandKind::Read), by_kind(CommandKind::Modify), by_kind(CommandKind::Risky));
    let read_at = craftcrew_core::time::utc_minute(list.fetched_at);
    let head = match filter {
        Some(f) => {
            format!("{name} {}: {} of {} (filter \"{f}\"; {kinds}); read {read_at}", list.version, list.commands.len(), count(list.total, COMMANDS))
        }
        None => format!("{name} {}: {} ({kinds}); read {read_at}", list.version, count(list.total, COMMANDS)),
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
        return format!("{head}: the commands are the same\n");
    }
    let mut text = format!("{head}: {} new, {} removed, {} changed\n\n", diff.added.len(), diff.removed.len(), diff.changed.len());
    text.push_str(&command_lines(&diff.added, "+ "));
    text.push_str(&command_lines(&diff.removed, "- "));
    let width = diff.changed.iter().map(|c| c.new.id.chars().count()).max().unwrap_or(0).min(44);
    for c in &diff.changed {
        let mut what = Vec::new();
        if c.old.params != c.new.params {
            what.push("parameters".to_owned());
        }
        if c.old.label != c.new.label {
            what.push(format!("label \"{}\" → \"{}\"", c.old.label.as_deref().unwrap_or(""), c.new.label.as_deref().unwrap_or("")));
        }
        if (c.old.kind, c.old.risk) != (c.new.kind, c.new.risk) {
            what.push(format!("{} → {}", c.old.kind.label(), c.new.kind.label()));
        }
        text.push_str(&format!("~ {:<7}  {:<width$}  {}\n", c.new.kind.label(), c.new.id, what.join(", ")));
    }
    text
}

fn call<T: serde::de::DeserializeOwned>(client: &Client, method: &str, params: Value) -> Result<T, String> {
    serde_json::from_value(request(client, method, params)?).map_err(|e| format!("unexpected answer from the daemon: {e}"))
}

/// Ask the user in the terminal; scripts must pass `--yes`.
fn confirm(question: &str) -> Result<bool, String> {
    if !std::io::stdin().is_terminal() {
        return Err(format!("{question}\nconfirmation needed: run it in a terminal or add --yes"));
    }
    out!("{question} [y/N] ");
    std::io::stdout().flush().map_err(|e| e.to_string())?;
    let mut answer = String::new();
    std::io::stdin().read_line(&mut answer).map_err(|e| e.to_string())?;
    Ok(matches!(answer.trim().to_lowercase().as_str(), "y" | "yes"))
}

fn describe_started(s: &AppStarted, restarted: bool) -> String {
    let name = s.status.app.display_name();
    let pid = s.status.pid.map_or_else(|| "?".to_owned(), |p| p.to_string());
    let mut out = String::new();
    if s.port_changed {
        out.push_str(&format!("{name} gets port {} (the wanted one was taken or belongs to another app; saved in the settings)\n", s.port));
    }
    if s.attached {
        out.push_str(&format!("{name} is already running with the channel on port {} (pid {pid}); CraftCrew uses it\n", s.port));
    } else {
        let verb = if restarted { "restarted" } else { "started" };
        out.push_str(&format!("{name} {verb} with the channel on port {} (pid {pid})\n", s.port));
    }
    out
}

/// `craftcrew apps stop --started`: one line per app.
fn describe_stopped_started(results: &[StartedStopped]) -> String {
    if results.is_empty() {
        return "No app started by CraftCrew is running.\n".to_owned();
    }
    results
        .iter()
        .map(|r| {
            let name = r.app.display_name();
            let message = r.message.as_deref().unwrap_or("");
            match r.outcome {
                StopOutcome::Stopped => format!("{name} quit (pid {})\n", r.pid),
                StopOutcome::StillRunning => format!("{name} is still open: {message}\n"),
                StopOutcome::Failed => format!("{name} was not quit: {message}\n"),
            }
        })
        .collect()
}

fn describe_stopped(s: &AppStopped) -> String {
    let name = s.app.display_name();
    match s.how {
        None => format!("{name} is not running"),
        Some(QuitHow::Channel) => format!("{name} quit (through the control channel)"),
        Some(QuitHow::Os) => format!("{name} quit (through macOS)"),
        Some(QuitHow::WindowManager) => format!("{name} quit (its windows closed through the window manager)"),
        Some(QuitHow::Signal) => format!("{name} stopped (SIGTERM)"),
    }
}

fn describe_status(s: &AppStatus) -> String {
    let name = s.app.display_name();
    let state = match s.state {
        AppState::NotInstalled => "not installed".to_owned(),
        AppState::NotRunning => "not running".to_owned(),
        AppState::RunningWithoutChannel => {
            format!("running without the control channel (`craftcrew apps restart {}` starts it with the channel)", s.app)
        }
        AppState::RunningWithChannel => "running with the channel".to_owned(),
    };
    let mut out = format!("{name}: {state}\n");
    if let Some(v) = &s.version {
        out.push_str(&format!("  version:  {v}\n"));
    }
    if let Some(p) = &s.path {
        out.push_str(&format!("  path:     {p}\n"));
    }
    if let Some(pid) = s.pid {
        out.push_str(&format!("  pid:      {pid}\n"));
    }
    if let Some(port) = s.control_port {
        out.push_str(&format!("  channel:  {port} ({})\n", channel_text(s.channel)));
    }
    out.push_str(&format!("  {}-cli: {}\n", s.app, s.cli_version.as_deref().unwrap_or("not installed")));
    if let Some(problem) = &s.problem {
        out.push_str(&format!("  ⚠ {problem}\n"));
    }
    out
}

fn channel_text(channel: ChannelState) -> &'static str {
    match channel {
        ChannelState::Responds => "answers",
        ChannelState::NoAnswer => "no answer",
        ChannelState::TokenMissing => "wants a token, and CraftCrew has none",
        ChannelState::TokenRejected => "rejects the token",
    }
}

/// Two lines for an installed app (where, which version; running, channel, cli), one otherwise.
fn describe_app(s: &AppStatus) -> String {
    const INDENT: &str = "             ";
    let name = s.app.display_name();
    let cli = format!("{}-cli: {}", s.app, s.cli_version.as_deref().unwrap_or("not installed"));
    let mut out = if s.installed {
        let by = if s.started_by_craftcrew { ", started by CraftCrew" } else { "" };
        let running = s.pid.map_or_else(|| "no".to_owned(), |pid| format!("yes (pid {pid}{by})"));
        let channel = channel_text(s.channel);
        let port = s.control_port.map_or_else(|| "?".to_owned(), |p| p.to_string());
        format!(
            "{name:<12} {}  {}\n{INDENT}running: {running} · channel {port}: {channel} · {cli}\n",
            s.version.as_deref().unwrap_or("version unknown"),
            s.path.as_deref().unwrap_or("")
        )
    } else if s.cli_version.is_some() {
        format!("{name:<12} not installed · {cli}\n")
    } else {
        format!("{name:<12} not installed\n")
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
    let list: Vec<AppUpdate> = serde_json::from_value(value).map_err(|e| format!("unexpected answer from the daemon: {e}"))?;
    out!("{}{}", describe_updates(&list), describe_whats_new(&list));
    Ok(())
}

/// What recent updates brought, one block per app: the counts, the commands waiting for review,
/// and the documented risky commands that are gone.
fn describe_whats_new(list: &[AppUpdate]) -> String {
    let mut text = String::new();
    for news in list.iter().filter_map(|u| u.whats_new.as_ref()) {
        text.push_str(&format!("{}: {}\n", news.app.display_name(), news.line()));
        for u in &news.unreviewed {
            text.push_str(&format!(
                "  to review: {} ({}, new in {}); `craftcrew app {} review {} --as edit|risky`\n",
                u.id, u.word, u.version, news.app, u.id
            ));
        }
        for w in news.warnings() {
            text.push_str(&format!("  warning: {w}\n"));
        }
    }
    if !text.is_empty() {
        text.insert(0, '\n');
    }
    text
}

/// `craftcrew app <app> unreviewed`.
fn describe_unreviewed(app: CraftApp, news: Option<&WhatsNew>) -> String {
    let name = app.display_name();
    let Some(news) = news else { return format!("{name}: no command list is stored for the installed version yet.\n") };
    if news.unreviewed.is_empty() {
        return format!("{name} {}: no command waits for review.\n", news.version);
    }
    let width = news.unreviewed.iter().map(|u| u.id.chars().count()).max().unwrap_or(0);
    let mut text =
        format!("{name} {}: {} waiting for review (Standard asks before an agent uses them, Auto refuses)\n\n", news.version, news.unreviewed.len());
    for u in &news.unreviewed {
        let label = u.label.as_deref().map(|l| format!(" — {l}")).unwrap_or_default();
        text.push_str(&format!("{:<width$}  new in {}, \"{}\"{label}\n", u.id, u.version, u.word));
    }
    text.push_str(&format!("\nReview: `craftcrew app {app} review <ID> --as edit|risky`.\n"));
    text
}

/// A table of the apps' versions, then what went wrong and how old the answer is.
fn describe_updates(list: &[AppUpdate]) -> String {
    let yes_no = |present: bool| if present { "yes" } else { "no" };
    // On macOS the DMG and the CLI zip; elsewhere the portable package, which holds the CLI too.
    let mac = list.iter().filter_map(|u| u.latest.as_ref()?.platform).all(|p| p.os == craftcrew_proto::ipc::Os::MacOs);
    let (package, cli) = if mac { ("DMG", "CLI zip") } else { ("package", "CLI") };
    let mut rows = vec![["app", "installed", "latest", "released", package, cli, "SHA256SUMS", "state"].map(str::to_owned)];
    for u in list {
        let latest = u.latest.as_ref();
        let has = |f: fn(&craftcrew_proto::ipc::Release) -> bool| latest.map_or("?", |r| yes_no(f(r))).to_owned();
        rows.push([
            u.app.display_name().to_owned(),
            u.installed.clone().unwrap_or_else(|| "—".into()),
            latest.map_or_else(|| "?".into(), |r| r.version.clone()),
            latest.and_then(|r| r.published_at.as_deref()).and_then(|d| d.get(..10)).unwrap_or("?").to_owned(),
            has(|r| r.package().is_some()),
            if mac {
                has(|r| r.cli_zip.is_some())
            } else {
                latest.map_or("?", |r| if r.package().is_some() { "in package" } else { "no" }).to_owned()
            },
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
        if let Some(missing) = u.latest.as_ref().and_then(|r| r.missing_package(u.app)) {
            text.push_str(&format!("{}: {missing}\n", u.app.display_name()));
        }
        if let Some(e) = &u.error {
            let known = match (&u.latest, u.checked_at) {
                (Some(_), Some(at)) => format!("; showing the last known release (checked {})", craftcrew_core::time::utc_minute(at)),
                _ => String::new(),
            };
            text.push_str(&format!("{}: the check failed: {e}{known}\n", u.app.display_name()));
        }
    }
    let oldest = list.iter().filter(|u| u.cached).filter_map(|u| u.checked_at).min();
    match oldest {
        Some(at) => {
            text.push_str(&format!("From the cache, checked {}; `craftcrew updates --refresh` checks now.\n", craftcrew_core::time::utc_minute(at)))
        }
        None if list.iter().all(|u| u.error.is_none()) => text.push_str("Just checked.\n"),
        None => {}
    }
    text
}

const INSTALL_HELP: &str = "Files are first downloaded to ~/.craftcrew/cache/downloads and checked against the release's\n\
                            SHA256SUMS.txt; nothing changes before you confirm. A running app is quit normally (you can\n\
                            save your changes), never by force. The previous version goes to ~/.craftcrew/old-versions\n\
                            (`craftcrew rollback` brings it back). No sudo: without rights to install_dir, it is an error.";

/// Downloads and installs take long; quitting an app waits up to 30 s for the user.
const BUILD_HELP: &str = "\
Clones the app's repository into ~/.craftcrew/src/<app> (apps.<app>.repo, default
https://github.com/storytold/<app>), checks out the tag, runs `cargo build --release --locked -p <app>
-p <app>-cli` and puts both programs into ~/.craftcrew/apps/<app>/<version>-src/. The log is
~/.craftcrew/logs/build/<app>-<version>.log. Needs git and Rust (https://rustup.rs). With
apps.<app>.source = \"git\", `craftcrew install` and `update` build the same way.";

const INSTALL_TIMEOUT: Duration = Duration::from_secs(60 * 60);

/// `craftcrew update --all`: every installed app with a newer release.
fn cmd_update_all(yes: bool) -> Result<(), String> {
    let list: Vec<AppUpdate> = call(&daemon()?, "updates.list", json!({}))?;
    for u in list.iter().filter(|u| u.installed.is_some()) {
        if let Some(e) = &u.error {
            eprintln!("warning: {}: the release check failed: {e}", u.app.display_name());
        }
    }
    let apps: Vec<CraftApp> = list.iter().filter(|u| u.state == UpdateState::UpdateAvailable).map(|u| u.app).collect();
    if apps.is_empty() {
        outln!("All installed apps are on the latest official version.");
        return Ok(());
    }
    cmd_install(&apps, InstallAction::Update, yes)
}

/// Prepare (download and check) every app, show the plans, ask once, then apply them.
/// `craftcrew build`: `updates.prepare|apply` with the action `build` and its tag.
fn cmd_build(app: CraftApp, git_ref: Option<&str>, yes: bool) -> Result<(), String> {
    let client = daemon()?.with_timeout(INSTALL_TIMEOUT);
    outln!("{}: preparing the build…", app.display_name());
    let plan: InstallPlan = call(&client, "updates.prepare", json!({"app": app, "action": InstallAction::Build, "git_ref": git_ref}))?;
    out!("{}", describe_plan(&plan));
    if !yes && !confirm("Continue?")? {
        return Err("cancelled; nothing was changed".into());
    }
    let params = json!({"app": plan.app, "action": plan.action, "from_version": plan.from_version, "to_version": plan.to_version});
    let done: InstallDone = call(&client, "updates.apply", params)?;
    out!("{}", describe_done(&done));
    Ok(())
}

fn cmd_install(apps: &[CraftApp], action: InstallAction, yes: bool) -> Result<(), String> {
    let client = daemon()?.with_timeout(INSTALL_TIMEOUT);
    let mut plans = Vec::new();
    let mut failed = Vec::new();
    for &app in apps {
        if action != InstallAction::Rollback {
            outln!("{}: downloading and checking the release…", app.display_name());
        }
        match call::<InstallPlan>(&client, "updates.prepare", json!({"app": app, "action": action})) {
            Ok(plan) => {
                out!("{}", describe_plan(&plan));
                plans.push(plan);
            }
            Err(e) if apps.len() > 1 => {
                eprintln!("error: {e}");
                failed.push(app);
            }
            Err(e) => return Err(e),
        }
    }
    if plans.is_empty() {
        return Err("nothing was prepared".into());
    }
    if !yes && !confirm("Continue?")? {
        return Err("cancelled; nothing was changed".into());
    }
    for plan in &plans {
        let params = json!({"app": plan.app, "action": plan.action, "from_version": plan.from_version, "to_version": plan.to_version});
        match call::<InstallDone>(&client, "updates.apply", params) {
            Ok(done) => out!("{}", describe_done(&done)),
            Err(e) if plans.len() > 1 => {
                eprintln!("error: {e}");
                failed.push(plan.app);
            }
            Err(e) => return Err(e),
        }
    }
    if failed.is_empty() { Ok(()) } else { Err(format!("failed for: {}", failed.iter().map(|a| a.display_name()).collect::<Vec<_>>().join(", "))) }
}

fn describe_plan(plan: &InstallPlan) -> String {
    let name = plan.app.display_name();
    let from = plan.from_version.as_deref().unwrap_or("?");
    let to = &plan.to_version;
    let what = match plan.action {
        InstallAction::Install => format!("{name}: install {to}"),
        InstallAction::Update => format!("{name}: update {from} → {to}"),
        InstallAction::InstallCli => format!("{name}: {}-cli {to}", plan.app),
        InstallAction::Rollback => format!("{name}: rollback {from} → {to}"),
        InstallAction::Build => format!("{name}: build {to} from source"),
    };
    let mut text = format!("{what}\n");
    if !plan.files.is_empty() {
        text.push_str("  Downloaded and checked against SHA256SUMS.txt:\n");
        for f in &plan.files {
            text.push_str(&format!("    {} ({:.1} MB, sha256 {})\n", f.name, f.size as f64 / 1_000_000.0, f.sha256));
        }
    }
    text.push_str("  Steps:\n");
    for (i, step) in plan.steps.iter().enumerate() {
        text.push_str(&format!("    {}. {step}\n", i + 1));
    }
    for w in &plan.warnings {
        text.push_str(&format!("  warning: {w}\n"));
    }
    text
}

fn describe_done(done: &InstallDone) -> String {
    let name = done.app.display_name();
    let to = &done.to_version;
    let from = done.from_version.as_deref().unwrap_or("?");
    let mut text = match done.action {
        InstallAction::Install => format!("{name} {to} is installed: {}\n", done.app_path.as_deref().unwrap_or("?")),
        InstallAction::Update => format!("{name} is updated: {from} → {to}\n"),
        InstallAction::InstallCli => format!("{}-cli {to} is installed\n", done.app),
        InstallAction::Rollback => format!("{name} is rolled back: {from} → {to}\n"),
        InstallAction::Build => format!("{name} {to} is built from source: {}\n", done.app_path.as_deref().unwrap_or("?")),
    };
    if let Some(old) = &done.old_path {
        text.push_str(&format!("  The previous version is kept in {old}; `craftcrew rollback {}` brings it back.\n", done.app));
    }
    if let Some(cli) = &done.cli_path {
        let says = done.cli_version.as_deref().map(|v| format!(" (\"{v}\")")).unwrap_or_default();
        text.push_str(&format!("  {}-cli: {cli}{says}\n", done.app));
    }
    if done.restarted {
        text.push_str(&format!("  {name} was restarted with the control channel.\n"));
    }
    // A failed check is among the warnings.
    if done.channel_check.as_deref() == Some("ok") {
        text.push_str("  Its control channel answers (ui.inspect).\n");
    }
    for w in &done.warnings {
        text.push_str(&format!("  warning: {w}\n"));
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
    let report: DoctorReport = serde_json::from_value(value).map_err(|e| format!("unexpected answer from the daemon: {e}"))?;
    out!("{}", describe_doctor(&report));
    // Settings that cannot be used stop every task: that is a failure, like an agent that cannot run.
    if report.settings.error.is_some() {
        return Err("the settings cannot be used: fix config.toml (`craftcrew config path` says where it is)".into());
    }
    // An extra agent (Gemini) that cannot run is a warning, not a reason to fail.
    let blocked: Vec<&str> = report.agents.iter().filter(|a| !a.ok() && !a.agent.is_extra()).map(|a| agent_name(a.agent)).collect();
    if blocked.is_empty() { Ok(()) } else { Err(format!("cannot work on the subscription: {}", blocked.join(", "))) }
}

/// What is wrong with `config.toml`, for `doctor`: nothing when it is used as it is written.
fn describe_settings(health: &craftcrew_proto::settings::SettingsHealth) -> String {
    if health.is_ok() {
        return String::new();
    }
    let mut text = String::from("Settings (config.toml)\n");
    for line in health.lines() {
        text.push_str(&format!("  ⚠ {line}\n"));
    }
    text.push('\n');
    text
}

fn agent_name(agent: craftcrew_proto::AgentKind) -> &'static str {
    match agent {
        craftcrew_proto::AgentKind::Claude => "Claude Code",
        craftcrew_proto::AgentKind::Codex => "Codex",
        craftcrew_proto::AgentKind::Gemini => "Gemini",
    }
}

fn describe_agent(a: &AgentStatus) -> String {
    let login = match a.login {
        AgentLogin::Subscription => {
            let method = a.auth_method.as_deref().unwrap_or("subscription");
            match &a.subscription_type {
                Some(plan) => format!("✓ {method} ({plan})"),
                None => format!("✓ {method}"),
            }
        }
        AgentLogin::ApiKey => format!("✗ API key{}", a.auth_method.as_deref().map(|m| format!(" ({m})")).unwrap_or_default()),
        AgentLogin::NotLoggedIn => "✗ not signed in".to_owned(),
        AgentLogin::Unknown if a.path.is_none() => "✗ not found".to_owned(),
        AgentLogin::Unknown => "✗ unknown".to_owned(),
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

/// The narrator's lines of `craftcrew doctor`.
fn describe_narration(n: &craftcrew_proto::ipc::NarrationHealth) -> String {
    let edge = match (n.edge_ok, &n.edge_problem) {
        (Some(true), _) => "✓ worked last time".to_owned(),
        (Some(false), Some(problem)) => format!("✗ {problem}"),
        (Some(false), None) => "✗ failed last time".to_owned(),
        (None, _) => "not used yet".to_owned(),
    };
    let key = if n.elevenlabs_key_set { "✓ key set" } else { "no key (`craftcrew tts key set`)" };
    let afconvert =
        if n.afconvert { "✓ found" } else { "✗ not found: Edge narration becomes a WAV only with FFmpeg (Media tools), otherwise it stays MP3" };
    let afplay = if n.afplay { "✓ found" } else { "✗ not found: voice previews cannot play" };
    format!("\nNarrator\n  Edge TTS:    {edge}\n  ElevenLabs:  {key}\n  afconvert:   {afconvert}\n  afplay:      {afplay}\n")
}

/// Agents, what they can make, apps, the narrator, the media tools, updates and the shell, in that order.
fn describe_doctor(r: &DoctorReport) -> String {
    let mut text = describe_settings(&r.settings);
    text.push_str("Agents (subscription only, no API keys)\n");
    for a in &r.agents {
        text.push_str(&describe_agent(a));
        // The CLI against the versions CraftCrew was tested with.
        if let Some(check) = r.cli_checks.iter().find(|c| c.agent == a.agent && c.version.is_some()) {
            let state = match check.probe.state {
                craftcrew_proto::drift::ProbeState::Ok => "takes CraftCrew's arguments",
                craftcrew_proto::drift::ProbeState::Failed => "does not take CraftCrew's arguments",
                craftcrew_proto::drift::ProbeState::Skipped => "arguments not checked",
            };
            text.push_str(&format!("               · tested with {}; {state}\n", check.range()));
            for warning in check.warnings() {
                text.push_str(&format!("               ⚠ {warning}\n"));
            }
        }
    }
    if !r.gemini_user_mcp_servers.is_empty() {
        text.push_str(&format!(
            "               ⚠ Gemini tasks also load your own agy MCP servers ({}): agy cannot leave out ~/.gemini/config/mcp_config.json.\n",
            r.gemini_user_mcp_servers.join(", ")
        ));
    }
    // The user's own Codex skills, plugins and MCP servers: a note while tasks leave them out, a
    // warning once a setting lets them in.
    let mark = if r.codex_user.loads_something() { "⚠" } else { "·" };
    for line in r.codex_user.lines() {
        text.push_str(&format!("               {mark} {line}\n"));
    }
    if !r.capabilities.is_empty() {
        text.push_str("\nWhat the agents can make (`craftcrew agents capabilities`)\n");
        for c in &r.capabilities {
            text.push_str(&agents_cmd::capability_line(c));
        }
    }
    text.push_str("\nApps\n");
    for s in &r.apps {
        for line in describe_app(s).lines() {
            text.push_str(&format!("  {line}\n"));
        }
    }
    text.push_str(&describe_narration(&r.narration));
    text.push_str(&deps_cmd::doctor_section(&r.deps));
    text.push_str("\nUpdates\n");
    let newer: Vec<&AppUpdate> = r.updates.iter().filter(|u| matches!(u.state, UpdateState::UpdateAvailable | UpdateState::Available)).collect();
    for u in &newer {
        let latest = u.latest.as_ref().map_or("?", |l| l.version.as_str());
        match &u.installed {
            Some(installed) => text.push_str(&format!("  {:<12} {installed} → {latest}  (`craftcrew update {}`)\n", u.app.display_name(), u.app)),
            None => text.push_str(&format!("  {:<12} {latest} available, not installed  (`craftcrew install {}`)\n", u.app.display_name(), u.app)),
        }
    }
    let checked = r.updates.iter().filter_map(|u| u.checked_at).min();
    match checked {
        None => text.push_str("  Releases not checked yet: `craftcrew updates`.\n"),
        Some(at) => {
            if !newer.iter().any(|u| u.state == UpdateState::UpdateAvailable) {
                text.push_str("  The installed apps are on the latest version.\n");
            }
            text.push_str(&format!(
                "  From the cache, checked {}; `craftcrew updates --refresh` checks now.\n",
                craftcrew_core::time::utc_minute(at)
            ));
        }
    }
    for u in r.updates.iter().filter(|u| u.error.is_some()) {
        text.push_str(&format!("  ⚠ {}: the last check failed: {}\n", u.app.display_name(), u.error.as_deref().unwrap_or("")));
    }
    if !r.shell_api_vars.is_empty() {
        text.push_str(&format!(
            "\n⚠ API variables are set in this shell: {}.\n  CraftCrew never passes them to agents, but `claude` or `codex` started by hand from here would bill the API instead of the subscription.\n",
            r.shell_api_vars.join(", ")
        ));
    }
    if !r.daemon_api_vars.is_empty() {
        text.push_str(&format!(
            "\n⚠ The daemon was started with API variables: {}. Agents do not get them (the environment is cleaned before every run).\n",
            r.daemon_api_vars.join(", ")
        ));
    }
    text
}

const TASK_ID_HELP: &str = "A task ID can be cut to a unique prefix (e.g. `craftcrew show ab` for ab12cd).";

fn cmd_tasks(state: Option<String>, app: Option<String>, limit: u32, json: bool) -> Result<(), String> {
    let state = state.map(|s| s.trim().to_ascii_lowercase().parse::<craftcrew_proto::TaskState>().map_err(|e| e.to_string())).transpose()?;
    let app = app.map(|a| parse_app(&a)).transpose()?;
    tasks_cmd::list(&daemon()?, state, app, limit, json)
}

const MCP_HELP: &str = "JSON-RPC 2.0 on stdin/stdout. Add it to Claude Code with:\n  \
                        claude mcp add craftcrew -- craftcrew mcp\n\n\
                        Its tools hand work to CraftCrew and follow it: apps_status, run_task (prompt, apps, folders with the\n\
                        material, agent, permission), task_status, task_result, continue_task, cancel_task, list_tasks,\n\
                        list_recipes, run_recipe, recipe_status, transfer, list_approvals, decide_approval.\n\
                        CraftCrew's agents do the work on your subscription, through the daemon's queue, permissions and approvals.\n\n\
                        With --task <ID>: the hub of that task's agent (app_execute, app_screenshot, …); CraftCrew starts it.";

const RUN_HELP: &str = "Examples:\n  craftcrew run \"Draw a logo and export a PNG\" --apps vectorcraft\n  \
                        craftcrew run \"Prepare a campaign\" --apps vectorcraft,photocraft --mode per_app\n  \
                        craftcrew run -f task.md --all --mode single --agent codex\n  \
                        craftcrew run \"Draw a fox logo\" --apps vectorcraft --agent gemini\n  \
                        craftcrew run \"Simplify the logo\" --apps vectorcraft --agent both --input logo.svg\n  \
                        craftcrew run \"Retouch every photo and lay them out on an A4 page\" --apps photocraft --folder ~/Pictures/Concert\n\n\
                        --folder DIR (repeatable): the material to work from. The agent gets the list of its files and reads\n\
                        them; the apps open files from it; nothing in it is changed, results go to the task folder.\n\n\
                        --image FILE (repeatable): a picture the agent sees with the prompt, not only a path to open. PNG, JPEG\n\
                        or WebP; the first 4 are shown, a large one as a smaller copy (1568 px). A picture attached with\n\
                        --folder FILE is shown the same way. Claude Code and Codex get the picture itself; Gemini (agy) takes\n\
                        none and is told to open the file.\n\n\
                        --agent both: Claude and Codex do the same task at the same time, each in a headless session of the\n\
                        official <app>-cli (no window), on its own copy of the input file. Needs <app>-cli installed.\n\
                        The output is live; approval questions are asked in the terminal (y/n/a). Ctrl+C cancels the batch.\n\
                        Results, screenshots and the summary are in ~/CraftCrew/tasks/<id>/.";

/// `--image` files by their real paths (the daemon checks that each is a picture it can send).
fn real_images(images: &[std::path::PathBuf]) -> Result<Vec<std::path::PathBuf>, String> {
    images.iter().map(|f| std::fs::canonicalize(f).map_err(|e| format!("--image {}: {e}", f.display()))).collect()
}

#[allow(clippy::too_many_arguments)]
fn cmd_run(
    prompt: Option<String>,
    file: Option<std::path::PathBuf>,
    apps: Vec<String>,
    all: bool,
    mode: Option<String>,
    agent: Option<String>,
    input: Option<std::path::PathBuf>,
    folders: Vec<std::path::PathBuf>,
    images: Vec<std::path::PathBuf>,
    permission: &permission_args::PermissionArgs,
    max_turns: Option<u32>,
    model: &[String],
    effort: &[String],
    detach: bool,
) -> Result<(), String> {
    let model = run::parse_choice("model", model)?;
    let effort = run::parse_choice("effort", effort)?;
    let (agent, both) = match agent.as_deref().map(run::parse_agent).transpose()? {
        Some(run::AgentChoice::One(a)) => (Some(a), false),
        Some(run::AgentChoice::Both) => (None, true),
        None => (None, false),
    };
    let input = match input {
        Some(p) => Some(std::fs::canonicalize(&p).map_err(|e| format!("--input {}: {e}", p.display()))?),
        None => None,
    };
    let folders =
        folders.iter().map(|f| std::fs::canonicalize(f).map_err(|e| format!("--folder {}: {e}", f.display()))).collect::<Result<Vec<_>, _>>()?;
    let images = real_images(&images)?;
    let mode =
        mode.map(|m| m.trim().to_ascii_lowercase().replace('-', "_").parse::<craftcrew_proto::RunMode>().map_err(|e| e.to_string())).transpose()?;
    let apps = apps.iter().filter(|a| !a.trim().is_empty()).map(|a| parse_app(a)).collect::<Result<Vec<_>, _>>()?;
    let prompt = run::read_prompt(prompt, file.as_deref())?;
    let req = run::RunRequest {
        prompt,
        apps,
        all,
        mode,
        agent,
        both,
        input,
        folders,
        images,
        permission: permission.explicit(),
        max_turns,
        model,
        effort,
        detach,
    };
    run::run(&daemon()?.with_timeout(APP_REQUEST_TIMEOUT), &req)
}

fn cmd_session(action: SessionCommand) -> Result<(), String> {
    match action {
        SessionCommand::List { json, .. } => session_cmd::list(&daemon()?, json),
        SessionCommand::Mode { id, mode, .. } => session_cmd::set_mode(&daemon()?, &id, &mode),
        SessionCommand::Agents { id, json, .. } => session_cmd::agents(&daemon()?, &id, json),
        SessionCommand::Phases { id, json, .. } => session_cmd::phases(&daemon()?, &id, json),
        SessionCommand::Decide { id, target, decision, comment, wait, .. } => {
            session_cmd::decide(&daemon()?.with_timeout(APP_REQUEST_TIMEOUT), &id, &target, &decision, comment.as_deref(), wait)
        }
        SessionCommand::Next { id, wait, .. } => session_cmd::next(&daemon()?.with_timeout(APP_REQUEST_TIMEOUT), &id, wait),
        SessionCommand::Auto { id, accept, next, .. } => session_cmd::auto(&daemon()?, &id, accept.as_deref(), next.as_deref()),
        SessionCommand::CancelProject { id, .. } => session_cmd::cancel_project(&daemon()?, &id),
        SessionCommand::Narrator { id, provider, voice, language, .. } => session_cmd::set_narrator(&daemon()?, &id, &provider, voice, language),
        SessionCommand::Send {
            id,
            prompt,
            file,
            apps,
            agent,
            model,
            effort,
            folders,
            images,
            skills,
            template,
            no_template,
            permission,
            narrator,
            voice,
            language,
            fresh,
            per_app,
            single,
            plan_first,
            no_plan,
            talk,
            work,
            reply_to,
            auto_accept,
            auto_next,
            wait,
            detach,
            ..
        } => {
            // A template may be made for phases: the daemon then plans first unless told not to.
            if !plan_first && template.is_none() && (auto_accept || auto_next || wait) {
                return Err(
                    "--auto-accept, --auto-next and --wait go with --plan-first: `craftcrew session send --plan-first --auto-accept …`".into()
                );
            }
            let agent = match agent.as_deref().map(run::parse_agent).transpose()? {
                Some(run::AgentChoice::One(a)) => Some(a),
                Some(run::AgentChoice::Both) => return Err("a session talks to one agent: --agent claude, codex or gemini".into()),
                None => None,
            };
            let folders = folders
                .iter()
                .map(|f| std::fs::canonicalize(f).map_err(|e| format!("--folder {}: {e}", f.display())))
                .collect::<Result<Vec<_>, _>>()?;
            let images = real_images(&images)?;
            let apps = apps.iter().filter(|a| !a.trim().is_empty()).map(|a| parse_app(a)).collect::<Result<Vec<_>, _>>()?;
            let prompt = run::read_prompt(prompt, file.as_deref())?;
            // What is left out stays as the session's messages were sent (`null`: the session's).
            let mut params = serde_json::json!({"id": id, "prompt": prompt, "agent": agent, "model": model, "effort": effort,
                "permission": permission.explicit(), "folders": folders, "images": images, "fresh": fresh});
            if !apps.is_empty() {
                params["apps"] = serde_json::json!(apps);
            }
            if no_template {
                params["template"] = serde_json::json!("");
            }
            if let Some(skills) = skills {
                let skills: Vec<String> = skills.into_iter().map(|s| s.trim().to_owned()).filter(|s| !s.is_empty() && s != "none").collect();
                params["skills"] = serde_json::json!(skills);
            }
            if let Some(template) = template {
                params["template"] = serde_json::json!(template);
            }
            if let Some(provider) = narrator {
                params["narrator"] =
                    serde_json::to_value(session_cmd::narrator(&provider, voice, language)?.ok_or("--narrator: edge or elevenlabs")?)
                        .map_err(|e| e.to_string())?;
            }
            if per_app {
                params["mode"] = serde_json::json!(craftcrew_proto::SessionMode::PerApp);
            } else if single {
                params["mode"] = serde_json::json!(craftcrew_proto::SessionMode::Single);
            }
            if plan_first {
                params["plan_first"] = serde_json::json!(true);
            } else if no_plan {
                params["plan_first"] = serde_json::json!(false);
            }
            // Not given: the settings' (`sessions.auto_accept` / `sessions.auto_next`).
            if auto_accept {
                params["auto_accept"] = serde_json::json!(true);
            }
            if auto_next {
                params["auto_next"] = serde_json::json!(true);
            }
            if talk {
                params["talk"] = serde_json::json!(true);
            }
            if work {
                params["talk"] = serde_json::json!(false);
                params["plan_first"] = serde_json::json!(false);
            }
            if let Some(task) = reply_to {
                params["reply_to"] = serde_json::json!(task);
            }
            session_cmd::send(&daemon()?.with_timeout(APP_REQUEST_TIMEOUT), &params, detach, wait)
        }
    }
}

const TRANSFER_HELP: &str = "The file goes to ~/CraftCrew/exchange as <document>-<time>.<format> and never overwrites another.\n\
                             A task (`kind = transfer`) records every step and a screenshot of the target: `craftcrew show <ID>`.\n\
                             If an app cannot do a step without AI (e.g. a format it does not export), an agent does the transfer.\n\n\
                             Examples:\n  craftcrew transfer photocraft vectorcraft --format png --as place\n  \
                             craftcrew transfer vectorcraft photocraft --format png --as open\n  \
                             craftcrew transfer vectorcraft designcraft --format svg --as place --with-agent";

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
    let as_ = as_.trim().to_ascii_lowercase().parse::<craftcrew_proto::TransferAs>().map_err(|e| e.to_string())?;
    let agent = match agent.as_deref().map(run::parse_agent).transpose()? {
        Some(run::AgentChoice::One(a)) => Some(a),
        Some(run::AgentChoice::Both) => return Err("one agent does a transfer: --agent claude, codex or gemini".into()),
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

const PERMISSIONS_HELP: &str = "Order: chosen for the task > recipe step > [apps.<app>].default_permission > default_permission.\n\
                                The \"Dangerously skip permissions\" mode is chosen with --dangerously-skip-permissions (--yolo) or\n\
                                `craftcrew config set default_permission dangerous` / `craftcrew config set apps.<app>.default_permission dangerous`.\n\
                                The CLI does not ask for confirmation; every run in that mode is written to the audit (`craftcrew audit --dangerous`).";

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
    let r: ResolvedPermission = serde_json::from_value(value).map_err(|e| format!("unexpected answer from the daemon: {e}"))?;
    out!("{}", describe_permission(&r, std::io::stdout().is_terminal()));
    Ok(())
}

fn describe_permission(r: &ResolvedPermission, color: bool) -> String {
    let mut text = format!("Mode: {} ({}) — {}\n", r.mode.label(), r.mode, r.source.label());
    text.push_str(&format!("  {}\n", r.mode.description()));
    if !r.apps.is_empty() {
        text.push_str("Apps:\n");
        for a in &r.apps {
            text.push_str(&format!("  {:<12} {} ({})\n", a.app.display_name(), a.mode.label(), a.source.label()));
        }
    }
    if r.mode.is_dangerous() || r.apps.iter().any(|a| a.mode.is_dangerous()) {
        let line = "⚠ Dangerously skip permissions: the agent works in the apps without asking anything; every run is written to the audit.";
        text.push_str(&format!("{}\n", if color { red(line) } else { line.to_owned() }));
    }
    text
}

const AUDIT_HELP: &str = "The audit is only added to. `--verify` follows it from the first record to the last and ends with code 1,\n\
                          naming the record, when one was changed or removed around CraftCrew. Records from before the check\n\
                          existed are covered together by the first record written after them.";

/// `craftcrew audit --verify`: exit code 1 when the chain does not hold. With `--json` the
/// answer is the one document on stdout, whatever it says.
fn cmd_audit_verify(json: bool) -> Result<(), String> {
    let value = request(&daemon()?, "audit.verify", Value::Null)?;
    let check: craftcrew_proto::audit::AuditVerify =
        serde_json::from_value(value.clone()).map_err(|e| format!("unexpected answer from the daemon: {e}"))?;
    if json {
        outln!("{}", serde_json::to_string_pretty(&value).map_err(|e| e.to_string())?);
        return if check.is_whole() { Ok(()) } else { Err(exit::said(exit::Exit::Failure)) };
    }
    let older = check.rows.saturating_sub(check.chained);
    let records = |n: u64| if n == 1 { "1 record".to_owned() } else { format!("{n} records") };
    match &check.broken {
        None if check.rows == 0 => outln!("The audit is empty."),
        None if older == 0 => outln!("The audit is whole: {}, each following the one before it.", records(check.rows)),
        None if check.chained == 0 => {
            outln!("The audit has {} from before records were chained: nothing to check yet. The next record covers them.", records(older))
        }
        None => outln!(
            "The audit is whole: {}, each following the one before it; the first of them covers the {} from before records were chained.",
            records(check.chained),
            records(older)
        ),
        Some(broken) => {
            return Err(format!(
                "the audit was changed around CraftCrew: {}. The records that are there can still be read (`craftcrew audit`)",
                broken.what
            ));
        }
    }
    Ok(())
}

fn cmd_audit(dangerous: bool, limit: u32, json: bool) -> Result<(), String> {
    let action = dangerous.then_some(craftcrew_core::permissions::DANGEROUS_RUN);
    let value = request(&daemon()?, "audit.list", json!({"action": action, "limit": limit}))?;
    if json {
        outln!("{}", serde_json::to_string_pretty(&value).map_err(|e| e.to_string())?);
        return Ok(());
    }
    let records: Vec<AuditRecord> = serde_json::from_value(value).map_err(|e| format!("unexpected answer from the daemon: {e}"))?;
    out!("{}", describe_audit(&records, dangerous, std::io::stdout().is_terminal()));
    Ok(())
}

/// One line per record, newest first: time, action, task, what.
fn describe_audit(records: &[AuditRecord], dangerous_only: bool, color: bool) -> String {
    if records.is_empty() {
        return if dangerous_only { "No runs in Dangerously skip permissions mode.\n".into() } else { "The audit is empty.\n".into() };
    }
    let rows: Vec<[String; 4]> = records
        .iter()
        .map(|r| {
            [
                craftcrew_core::time::utc_minute(r.ts).trim_end_matches(" UTC").to_owned(),
                r.action.clone(),
                r.task_id.clone().unwrap_or_else(|| "—".into()),
                audit_details(r),
            ]
        })
        .collect();
    let header = ["time (UTC)", "action", "task", "what"].map(str::to_owned);
    let widths: Vec<usize> =
        (0..3).map(|i| rows.iter().chain(std::iter::once(&header)).filter_map(|r| r.get(i)).map(|c| c.chars().count()).max().unwrap_or(0)).collect();
    let line = |row: &[String; 4]| {
        let cells: Vec<String> = row.iter().zip(widths.iter().chain(std::iter::once(&0))).map(|(c, w)| format!("{c:<w$}")).collect();
        format!("{}\n", cells.join("  ").trim_end())
    };
    let mut text = line(&header);
    for (row, record) in rows.iter().zip(records) {
        let l = line(row);
        text.push_str(&if color && record.action == craftcrew_core::permissions::DANGEROUS_RUN { format!("{}\n", red(l.trim_end())) } else { l });
    }
    text
}

/// What a record says, in a few words.
fn audit_details(r: &AuditRecord) -> String {
    let d = &r.details;
    let text = |key: &str| d.get(key).and_then(Value::as_str);
    if r.action == craftcrew_core::permissions::DANGEROUS_RUN {
        let apps: Vec<&str> = d.get("apps").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
        let source = text("source").and_then(|s| s.parse::<craftcrew_proto::PermissionSource>().ok()).map_or("?", |s| s.label());
        return format!(
            "{} · {} · {source}",
            text("agent").unwrap_or("no agent"),
            if apps.is_empty() { "no apps".to_owned() } else { apps.join(", ") }
        );
    }
    // Who did it: the program, and the task whose agent started it.
    let by = || match (text("by"), text("by_task")) {
        (Some(by), Some(task)) => format!(" · by {by} (task {task})"),
        (Some(by), None) => format!(" · by {by}"),
        _ => String::new(),
    };
    if r.action == "approval" {
        let always = if d.get("always_command").and_then(Value::as_bool) == Some(true) { ", always for this command" } else { "" };
        return format!(
            "{} {} → {}{always}{}",
            text("app").or(text("tool")).unwrap_or("?"),
            text("action").unwrap_or("?"),
            text("decision").unwrap_or("?"),
            by()
        );
    }
    if r.action == craftcrew_core::hub::APP_RESTART {
        let app = text("app").unwrap_or("?");
        return match text("error") {
            None => format!("{app} was open without the control channel: restarted with it, without asking (dangerous mode)"),
            Some(e) => format!("{app} was open without the control channel and could not be restarted (nothing asked, nothing forced): {e}"),
        };
    }
    if r.action == "permission_setting" {
        let shown = |key: &str| text(key).unwrap_or("not set");
        return format!("{}: {} → {}{}", text("key").unwrap_or("?"), shown("from"), shown("to"), by());
    }
    if let (Some(app), Some(command)) = (text("app"), text("command")) {
        return format!("{app} {command} → {}{}", text("verdict").unwrap_or("review withdrawn"), by());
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
    let list: Vec<ApprovalInfo> = serde_json::from_value(value).map_err(|e| format!("unexpected answer from the daemon: {e}"))?;
    if list.is_empty() {
        outln!("{}", if all { "No approval requests." } else { "No request is waiting for approval." });
        return Ok(());
    }
    for a in &list {
        let when = craftcrew_core::time::utc_minute(a.created_at);
        let state = a.decision.map_or("waiting", approval_prompt::decision_label);
        outln!("#{:<4} {}  {:<8} {:<12} {} — {}", a.id, when, a.task_id, a.subject.label(), a.reason.as_deref().unwrap_or(&a.action), state);
    }
    if list.iter().any(|a| a.decision.is_none()) {
        outln!("\nAnswer: `craftcrew approve <ID>` (allow), `--deny` (deny), `--always` (always for this task).");
    }
    Ok(())
}

fn cmd_approve(id: i64, deny: bool, always: bool, always_command: bool) -> Result<(), String> {
    let decision = if deny {
        craftcrew_proto::ApprovalDecision::Denied
    } else if always {
        craftcrew_proto::ApprovalDecision::Always
    } else {
        craftcrew_proto::ApprovalDecision::Approved
    };
    let done: ApprovalInfo = if always_command {
        daemon()?.call("approvals.decide", &json!({"id": id, "decision": decision, "always_command": true})).map_err(|e| e.to_string())?
    } else {
        approval_prompt::decide(&daemon()?, id, decision)?
    };
    outln!(
        "#{}: {} — {}: {}",
        done.id,
        done.decision.map_or("?", approval_prompt::decision_label),
        done.subject.label(),
        done.reason.as_deref().unwrap_or(&done.action)
    );
    Ok(())
}

fn cmd_tts(action: TtsCommand) -> Result<(), String> {
    let provider = |p: Option<String>| p.as_deref().map(tts_cmd::parse_provider).transpose();
    let client = daemon()?.with_timeout(tts_cmd::TTS_TIMEOUT);
    match action {
        TtsCommand::Status { refresh, json, .. } => tts_cmd::status(&client, refresh, json),
        TtsCommand::Voices { provider: p, language, refresh, json, .. } => tts_cmd::voices(&client, provider(p)?, language.as_deref(), refresh, json),
        TtsCommand::Languages { provider: p, json, .. } => tts_cmd::languages(&client, provider(p)?, json),
        TtsCommand::Models { refresh, json, .. } => tts_cmd::models(&client, refresh, json),
        TtsCommand::Key { action: TtsKeyCommand::Set { .. }, .. } => tts_cmd::key_set(&client),
        TtsCommand::Key { action: TtsKeyCommand::Clear { yes, .. }, .. } => tts_cmd::key_clear(&client, yes),
        TtsCommand::Say { text, provider: p, voice, language, out, name, json, .. } => {
            tts_cmd::say(&client, &text, tts_cmd::SayOptions { provider: provider(p)?, voice, language, out, name }, json)
        }
    }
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
            None => return Err(format!("\"{key}\" is not set")),
        },
        ConfigCommand::Set { key, value, .. } => {
            let reply = request(&client, "config.set", json!({"key": key, "value": value}))?;
            outln!("{key} = {}", reply["value"].as_str().unwrap_or_default());
            // Settings in the file that CraftCrew does not know (a name typed wrong by hand).
            let unknown: Vec<craftcrew_proto::settings::UnknownSetting> = serde_json::from_value(reply["unknown"].clone()).unwrap_or_default();
            for u in &unknown {
                eprintln!("⚠ config.toml: {u}: it changes nothing");
            }
        }
    }
    Ok(())
}

fn cmd_daemon(foreground: bool, stop: bool, status: bool, if_idle: bool, other_build: bool) -> Result<(), String> {
    let paths = Paths::from_env().map_err(|e| e.to_string())?;
    if foreground {
        craftcrew_daemon::init_logging(&paths).map_err(|e| e.to_string())?;
        return craftcrew_daemon::run(paths, craftcrew_daemon::builtin()).map_err(|e| match e {
            DaemonError::AlreadyRunning { .. } => format!("{e}; stop it with `craftcrew daemon --stop`"),
            e => e.to_string(),
        });
    }
    if status {
        return daemon_status(&paths);
    }
    if stop {
        return daemon_stop(&paths, if_idle, other_build);
    }
    let (_, hello, started) = daemon_client::connect_or_start(&paths).map_err(|e| exit::with(exit::Exit::NoDaemon, e))?;
    if started {
        outln!("daemon started (pid {})", hello.pid);
    } else {
        outln!("daemon is already running (pid {})", hello.pid);
    }
    Ok(())
}

fn daemon_status(paths: &Paths) -> Result<(), String> {
    let client = match daemon_client::find(paths)? {
        Some(daemon_client::Found::Ours(client, _)) => client,
        // Another version: `status` still answers, read by its fields that never change.
        Some(daemon_client::Found::Other { client, daemon }) => {
            let s = request(&client, "status", Value::Null)?;
            outln!("daemon is running, but it is another version of CraftCrew");
            outln!("  pid:         {}", s["pid"]);
            outln!(
                "  version:     {} (protocol {daemon}; this program speaks {})",
                s["version"].as_str().unwrap_or("?"),
                craftcrew_proto::ipc::PROTOCOL_VERSION
            );
            outln!("  stop it with `craftcrew daemon --stop`; the next command starts this version's daemon");
            return Ok(());
        }
        None => {
            let why = match lock_state(paths) {
                LockState::Held { pid } => format!("daemon{} does not answer", pid.map(|p| format!(" (pid {p})")).unwrap_or_default()),
                LockState::Free => "daemon is not running".to_owned(),
            };
            return Err(exit::with(exit::Exit::NoDaemon, why));
        }
    };
    let s: DaemonStatus = client.call("status", &json!({})).map_err(|e| e.to_string())?;
    let uptime = s.uptime_ms / 1000;
    outln!("daemon is running");
    outln!("  pid:         {}", s.pid);
    outln!("  version:     {} (protocol {})", s.version, s.protocol);
    if !s.build.is_empty() {
        outln!("  build:       {}", s.build);
    }
    outln!("  uptime:      {} min {} s", uptime / 60, uptime % 60);
    outln!("  socket:      {}", s.socket);
    outln!("  data:        {}", s.home);
    outln!("  connections: {}", s.connections);
    Ok(())
}

/// `craftcrew daemon --stop [--if-idle] [--other-build]`. `other_build`: a daemon of this
/// program's build stays (the window's way in: it replaces only a daemon it cannot rely on).
/// `if_idle`: a daemon with work going on stays, and the work is listed (the window's way out).
fn daemon_stop(paths: &Paths, if_idle: bool, other_build: bool) -> Result<(), String> {
    // `shutdown` is answered whatever version the daemon is.
    let (client, pid, ours) = match daemon_client::find(paths)? {
        Some(daemon_client::Found::Ours(client, hello)) => {
            if other_build && hello.build == craftcrew_daemon::build_id() {
                outln!("daemon is this build (pid {}): left running", hello.pid);
                return Ok(());
            }
            (client, Some(hello.pid), true)
        }
        Some(daemon_client::Found::Other { client, .. }) => {
            let pid = request(&client, "status", Value::Null).ok().and_then(|s| s["pid"].as_u64());
            (client, pid.and_then(|p| u32::try_from(p).ok()), false)
        }
        None => {
            if let LockState::Held { pid } = lock_state(paths) {
                let which = pid.map(|p| format!(" (pid {p})")).unwrap_or_default();
                let by_hand = match pid {
                    Some(p) if cfg!(windows) => format!("end it with `taskkill /PID {p}`"),
                    Some(p) => format!("end it with `kill {p}`"),
                    None => "end its process".to_owned(),
                };
                let why = format!("daemon{which} holds its lock but does not answer on {}; {by_hand}", paths.socket().display());
                return Err(exit::with(exit::Exit::NoDaemon, why));
            }
            outln!("daemon is not running");
            return Ok(());
        }
    };
    let which = pid.map(|p| format!(" (pid {p})")).unwrap_or_default();
    // A daemon of another version is asked the way every version understands (it stops).
    let params = if if_idle && ours { json!({"if_idle": true}) } else { Value::Null };
    let reply: craftcrew_proto::ipc::ShutdownReply =
        serde_json::from_value(request(&client, "shutdown", params)?).map_err(|e| format!("unexpected answer from the daemon: {e}"))?;
    drop(client);
    if !reply.stopping {
        outln!("daemon left running{which}, still working: {}", reply.working());
        outln!(
            "  `craftcrew cancel --all` stops them; `craftcrew daemon --stop` stops the daemon now (a session's work goes on when it starts again, other tasks can be resumed)"
        );
        return Ok(());
    }
    // Done when it has let go of the lock (after removing its socket). It first quits the apps it
    // started (`[apps_lifecycle]`), each given at most `STOP_TIMEOUT` to ask about unsaved work.
    let wait = daemon_client::HELLO_TIMEOUT + craftcrew_daemon::APPS_QUIT_TIMEOUT;
    let deadline = Instant::now() + wait;
    while lock_state(paths) != LockState::Free {
        if Instant::now() > deadline {
            return Err(format!("daemon{which} did not stop within {} s", wait.as_secs()));
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    outln!("daemon stopped{which}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bridge_waits_for_the_approval_and_the_app() {
        // 5 minutes for the user and 11 for the app.
        assert_eq!(bridge_timeout(300, APP_REQUEST_TIMEOUT), Duration::from_secs(16 * 60));
        // An approval timeout above the old fixed wait (660 s) no longer ends the call first.
        assert!(bridge_timeout(3600, APP_REQUEST_TIMEOUT) > Duration::from_secs(3600) + Duration::from_secs(600));
        assert!(bridge_timeout(u64::MAX, APP_REQUEST_TIMEOUT) >= Duration::from_secs(u64::MAX));
        // A long job the daemon follows (an hour by default) is waited for too.
        assert_eq!(bridge_timeout(300, Duration::from_secs(62 * 60)), Duration::from_secs(67 * 60));
    }
}

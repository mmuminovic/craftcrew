//! `fake-agent`: a stand-in `claude` / `codex` / `agy` CLI for tests. It never spends a
//! subscription.
//!
//! It is `claude`, `codex` or `agy` (the `gemini` agent) by the name it was called with (a symlink
//! made by [`crate::fake_bin_dir`]); called as `fake-agent`, by `FAKE_AGENT_AS`. It answers like
//! the real CLIs (Claude Code 2.1, codex-cli 0.162; `agy` as its docs describe it):
//!
//! - `--version`: `<v> (Claude Code)` / `codex-cli <v>` (`FAKE_AGENT_VERSION`, or
//!   `FAKE_AGENT_VERSION_CODEX`, … for one agent; default
//!   [`CLAUDE_VERSION`] / [`CODEX_VERSION`]).
//! - `claude auth status [--json]`: JSON on stdout. `FAKE_AUTH=subscription` →
//!   `loggedIn: true, authMethod: "claude.ai"`; `api` → `authMethod: "api_key"`; `none` →
//!   `loggedIn: false`, exit 1. Like the real one, an `ANTHROPIC_API_KEY` in its environment
//!   makes it report `api_key`.
//! - `codex [-c k=v]… login status`: on stderr. `subscription` → "Logged in using ChatGPT";
//!   `api` → "Logged in using an API key - sk-fake-***12345", but "Not logged in" (exit 1) with
//!   `-c forced_login_method="chatgpt"`, as the real one; `none` → "Not logged in", exit 1.
//! - What models and efforts it offers, from `fixtures/models/`: `codex debug models` (JSON),
//!   `claude --help`, `agy models` ("Fetching available models..." on stderr) and `agy --help` (on
//!   stderr, as the real one).
//!   `FAKE_MODELS` (a file; `FAKE_MODELS_CODEX`, … for one agent) replaces the answer of `codex
//!   debug models` / `claude --help` / `agy models`, and `fail` makes it fail (exit 1).
//! - `codex features list`: [`CODEX_FEATURES`], with the image tool on (`image_generation stable
//!   true`). `FAKE_FEATURES` (`FAKE_FEATURES_CODEX`): `off` turns that feature off, `fail` makes the
//!   command fail (exit 1), anything else is a file whose text is the answer.
//! - `agy --version`: `agy <v>` ([`GEMINI_VERSION`]). `agy usage [--json]` is its sign-in question:
//!   the quota JSON of `fixtures/models/agy-usage.json` on stdout, and with `none` [`GEMINI_USAGE_SIGNED_OUT`] on stderr and exit 1, as agy
//!   1.5.25. With `none` a run ends as the real one does after its minute of waiting for a
//!   sign-in (the fake does not wait): the `result` line of `fixtures/gemini/signed-out.jsonl` on
//!   stdout, [`GEMINI_AUTH_REQUIRED`] on stderr, exit 1.
//!
//! `claude -p …`, `codex exec …` and `agy --input-format stream-json …` (or `agy -p …`) run a task instead: see [`crate::fake_agent_run`] (fixtures,
//! the arguments it got, real MCP calls).
//!
//! The state comes from `FAKE_AUTH_CLAUDE` / `FAKE_AUTH_CODEX` / `FAKE_AUTH_GEMINI`, then
//! `FAKE_AUTH`, then `FAKE_AGENT_STATE` (`gemini=none`, several split by commas), then the file
//! `FAKE_AUTH_FILE` (for a daemon that is already running: a line `<state>` for all, or
//! `claude=<state>` / `codex=<state>` / `gemini=<state>`), and is `subscription` otherwise. With `FAKE_AGENT_LOG`, every call is appended to that file as one
//! JSON line: `{"agent", "args", "api_vars"}` (`api_vars`: names of API variables it saw).

use std::io::Write as _;
use std::process::ExitCode;

use serde_json::json;

// Each within the versions CraftCrew was tested with (`craftcrew_agents::drift::tested`), so
// `doctor` has nothing to say about them; `FAKE_AGENT_VERSION` gives another.
pub const CLAUDE_VERSION: &str = "2.1.300";
pub const CODEX_VERSION: &str = "0.163.0";
pub const GEMINI_VERSION: &str = "1.4.3";

/// `codex debug models` of codex-cli 0.163.0, cut down.
pub const CODEX_MODELS: &str = include_str!("../fixtures/models/codex-debug-models.json");
/// The relevant lines of `claude --help` (2.1.305).
pub const CLAUDE_HELP: &str = include_str!("../fixtures/models/claude-help.txt");
/// `agy models` (agy 1.4.3).
pub const AGY_MODELS: &str = include_str!("../fixtures/models/agy-models.txt");
/// The relevant lines of `agy --help` (agy 1.4.3; the subcommands as agy 1.5.25 lists them).
pub const AGY_HELP: &str = include_str!("../fixtures/models/agy-help.txt");

/// The lines around the image tool in `codex features list` (codex-cli 0.171.0).
pub const CODEX_FEATURES: &str = include_str!("../fixtures/features/codex-features-list.txt");

/// What a signed-out `agy` run prints on stderr (agy 1.5.25, the sign-in address cut down).
pub const GEMINI_AUTH_REQUIRED: &str = "Authentication required. Please visit the URL to log in:\n  https://accounts.google.com/o/oauth2/auth?access_type=offline&response_type=code\n\nWaiting for authentication (timeout 60s)...\nOr, paste the authorization code here and press Enter:\nError: authentication timed out.\nerror: authentication failed or timed out";

/// What a signed-out `agy` run prints on stdout (recorded on agy 1.5.25).
pub const GEMINI_SIGNED_OUT_RESULT: &str = include_str!("../fixtures/gemini/signed-out.jsonl");

/// `agy usage` without a sign-in (agy 1.5.25), on stderr with exit 1.
pub const GEMINI_USAGE_SIGNED_OUT: &str = "Error: Please sign in to view account usage. Launch the CLI without arguments to sign in.";

/// `agy usage --json` signed in (recorded on agy 1.5.25): `status: "SUCCESS"` and the quota groups.
pub const GEMINI_USAGE: &str = include_str!("../fixtures/models/agy-usage.json");

/// The variables that would make a real CLI bill an API (what `fake-agent` reports in its log).
const API_VARS: &[&str] = &[
    "ANTHROPIC_API_KEY",
    "ANTHROPIC_AUTH_TOKEN",
    "ANTHROPIC_BASE_URL",
    "CLAUDE_CODE_USE_BEDROCK",
    "CLAUDE_CODE_USE_VERTEX",
    "OPENAI_API_KEY",
    "OPENAI_BASE_URL",
    "CODEX_API_KEY",
    "GEMINI_API_KEY",
    "GOOGLE_API_KEY",
    "GOOGLE_APPLICATION_CREDENTIALS",
    "GOOGLE_GENAI_USE_VERTEXAI",
    "GOOGLE_CLOUD_PROJECT",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Auth {
    Subscription,
    Api,
    None,
}

impl Auth {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Subscription => "subscription",
            Self::Api => "api",
            Self::None => "none",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value {
            "subscription" => Some(Self::Subscription),
            "api" => Some(Self::Api),
            "none" => Some(Self::None),
            _ => None,
        }
    }
}

/// What the fake prints and how it exits.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Reply {
    pub stdout: String,
    pub stderr: String,
    pub code: u8,
}

impl Reply {
    fn out(text: String, code: u8) -> Self {
        Self { stdout: text, code, ..Self::default() }
    }

    fn err(text: String, code: u8) -> Self {
        Self { stderr: text, code, ..Self::default() }
    }
}

/// Everything the fake looks at, so [`reply`] is a pure function.
#[derive(Debug, Clone)]
pub struct Call {
    /// `claude` or `codex`.
    pub agent: String,
    pub args: Vec<String>,
    pub auth: Auth,
    pub version: Option<String>,
    /// `ANTHROPIC_API_KEY` is set (and not empty).
    pub anthropic_key: bool,
    /// `FAKE_MODELS`: the text of the model list instead of the fixture, or `fail`.
    pub models: Option<String>,
    /// `FAKE_FEATURES`: the text of `codex features list` instead of the fixture, `off` or `fail`.
    pub features: Option<String>,
}

/// `codex features list`: the fixture, what `FAKE_FEATURES` gave, or a failure.
fn feature_list(call: &Call) -> Reply {
    match call.features.as_deref() {
        Some("fail") => Reply::err("error: unrecognized subcommand 'features'\n".into(), 1),
        Some("off") => Reply::out(
            CODEX_FEATURES.replace(
                "image_generation                         stable             true",
                "image_generation                         stable             false",
            ),
            0,
        ),
        Some(text) => Reply::out(text.to_owned(), 0),
        None => Reply::out(CODEX_FEATURES.to_owned(), 0),
    }
}

/// The model list (`fixture`, or what `FAKE_MODELS` gave), or a failure.
fn model_list(call: &Call, fixture: &str) -> Reply {
    match call.models.as_deref() {
        Some("fail") => Reply::err("fake-agent: could not list the models\n".into(), 1),
        Some(text) => Reply::out(text.to_owned(), 0),
        None => Reply::out(fixture.to_owned(), 0),
    }
}

pub fn reply(call: &Call) -> Reply {
    let args: Vec<&str> = call.args.iter().map(String::as_str).collect();
    match call.agent.as_str() {
        "claude" => claude(call, &args),
        "codex" => codex(call, &args),
        "gemini" => gemini(call, &args),
        other => Reply::err(format!("fake-agent: I do not know who \"{other}\" is (call me as claude, codex or agy, or set FAKE_AGENT_AS)\n"), 2),
    }
}

fn claude(call: &Call, args: &[&str]) -> Reply {
    match args {
        ["--version" | "-v"] => Reply::out(format!("{} (Claude Code)\n", call.version.as_deref().unwrap_or(CLAUDE_VERSION)), 0),
        ["--help" | "-h"] => model_list(call, CLAUDE_HELP),
        ["auth", "status", rest @ ..] if rest.iter().all(|a| *a == "--json" || *a == "--text") => {
            let auth = if call.anthropic_key { Auth::Api } else { call.auth };
            let (status, code) = match auth {
                Auth::Subscription => {
                    (json!({"loggedIn": true, "authMethod": "claude.ai", "apiProvider": "firstParty", "subscriptionType": "max"}), 0)
                }
                Auth::Api => {
                    (json!({"loggedIn": true, "authMethod": "api_key", "apiProvider": "firstParty", "apiKeySource": "ANTHROPIC_API_KEY"}), 0)
                }
                Auth::None => (json!({"loggedIn": false, "authMethod": "none", "apiProvider": "firstParty"}), 1),
            };
            Reply::out(format!("{}\n", serde_json::to_string_pretty(&status).unwrap_or_default()), code)
        }
        _ => unknown(call),
    }
}

fn codex(call: &Call, args: &[&str]) -> Reply {
    // Global `-c key=value` options come first.
    let mut rest = args;
    let mut forced_chatgpt = false;
    while let [flag, value, tail @ ..] = rest
        && (*flag == "-c" || *flag == "--config")
    {
        if let Some(method) = value.strip_prefix("forced_login_method=") {
            forced_chatgpt = method.trim_matches('"') == "chatgpt";
        }
        rest = tail;
    }
    match rest {
        ["--version" | "-V"] => Reply::out(format!("codex-cli {}\n", call.version.as_deref().unwrap_or(CODEX_VERSION)), 0),
        ["debug", "models"] => model_list(call, CODEX_MODELS),
        ["features", "list"] => feature_list(call),
        ["login", "status"] => match call.auth {
            Auth::Subscription => Reply::err("Logged in using ChatGPT\n".into(), 0),
            Auth::Api if !forced_chatgpt => Reply::err("Logged in using an API key - sk-fake-***12345\n".into(), 0),
            Auth::Api | Auth::None => Reply::err("Not logged in\n".into(), 1),
        },
        _ => unknown(call),
    }
}

fn gemini(call: &Call, args: &[&str]) -> Reply {
    match args {
        ["--version" | "-v"] => Reply::out(format!("agy {}\n", call.version.as_deref().unwrap_or(GEMINI_VERSION)), 0),
        ["models"] => {
            let mut r = model_list(call, AGY_MODELS);
            r.stderr.insert_str(0, "Fetching available models...\n");
            r
        }
        // Like the real one (Go's flag package): on stderr.
        ["--help" | "-h"] => Reply::err(AGY_HELP.to_owned(), 0),
        // agy 1.5.25: what the empty-prompt check deletes again, by id.
        ["conversations", "clean", "--yes", ids @ ..] => Reply::out(format!("Deleted {} conversation(s), reclaimed 0 B.\n", ids.len()), 0),
        ["usage", rest @ ..] if rest.iter().all(|a| *a == "--json") => match call.auth {
            Auth::None => Reply::err(format!("{GEMINI_USAGE_SIGNED_OUT}\n"), 1),
            Auth::Subscription | Auth::Api => Reply::out(GEMINI_USAGE.to_owned(), 0),
        },
        _ => unknown(call),
    }
}

fn unknown(call: &Call) -> Reply {
    Reply::err(format!("fake-agent ({}): unknown command: {}\n", call.agent, call.args.join(" ")), 2)
}

/// The state for `agent` in a `FAKE_AUTH_FILE`: its own `agent=<state>` line, else a bare
/// `<state>` line.
pub fn state_in_file(text: &str, agent: &str) -> Option<String> {
    let lines: Vec<&str> = text.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    let own = lines.iter().find_map(|l| l.split_once('=').filter(|(a, _)| a.trim() == agent).map(|(_, v)| v.trim().to_owned()));
    own.or_else(|| lines.iter().find(|l| !l.contains('=')).map(|l| (*l).to_owned()))
}

/// The `fake-agent` binary.
pub fn main() -> ExitCode {
    let mut argv = std::env::args_os();
    let called_as = argv.next().and_then(|a| std::path::Path::new(&a).file_name().map(|n| n.to_string_lossy().into_owned())).unwrap_or_default();
    let env = |name: &str| std::env::var(name).ok().filter(|v| !v.is_empty());
    let agent = if called_as == "fake-agent" { env("FAKE_AGENT_AS").unwrap_or_default() } else { called_as };
    // `agy` is the Gemini agent: its `FAKE_*_GEMINI` variables and `gemini=` lines.
    let agent = if agent == "agy" { "gemini".to_owned() } else { agent };
    let args: Vec<String> = argv.map(|a| a.to_string_lossy().into_owned()).collect();
    let state = env(&format!("FAKE_AUTH_{}", agent.to_ascii_uppercase()))
        .or_else(|| env("FAKE_AUTH"))
        .or_else(|| env("FAKE_AGENT_STATE").and_then(|text| state_in_file(&text.replace(',', "\n"), &agent)))
        .or_else(|| env("FAKE_AUTH_FILE").and_then(|f| std::fs::read_to_string(f).ok()).and_then(|text| state_in_file(&text, &agent)));
    let auth = match state.as_deref().map(Auth::parse) {
        None => Auth::Subscription,
        Some(Some(auth)) => auth,
        Some(None) => {
            eprintln!("fake-agent: FAKE_AUTH must be subscription, api or none");
            return ExitCode::from(2);
        }
    };
    if let Some(log) = env("FAKE_AGENT_LOG") {
        let api_vars: Vec<&str> = API_VARS.iter().copied().filter(|v| std::env::var_os(v).is_some()).collect();
        let line = json!({"agent": agent, "args": args, "api_vars": api_vars});
        if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(log) {
            // One write per line: the agents may be asked at the same time.
            let _ = file.write_all(format!("{line}\n").as_bytes());
        }
    }
    if agent == "gemini" && auth == Auth::None && crate::fake_agent_run::is_run(&agent, &args) {
        let _ = std::io::stdout().write_all(GEMINI_SIGNED_OUT_RESULT.as_bytes());
        eprintln!("{GEMINI_AUTH_REQUIRED}");
        return ExitCode::from(1);
    }
    if crate::fake_agent_run::is_run(&agent, &args) {
        return crate::fake_agent_run::main(&agent, &args);
    }
    let version = env(&format!("FAKE_AGENT_VERSION_{}", agent.to_ascii_uppercase())).or_else(|| env("FAKE_AGENT_VERSION"));
    let models = env(&format!("FAKE_MODELS_{}", agent.to_ascii_uppercase()))
        .or_else(|| env("FAKE_MODELS"))
        .map(|v| if v == "fail" { v } else { std::fs::read_to_string(&v).unwrap_or_default() });
    let features = env(&format!("FAKE_FEATURES_{}", agent.to_ascii_uppercase()))
        .or_else(|| env("FAKE_FEATURES"))
        .map(|v| if v == "fail" || v == "off" { v } else { std::fs::read_to_string(&v).unwrap_or_default() });
    let call = Call { agent, args, auth, version, anthropic_key: env("ANTHROPIC_API_KEY").is_some(), models, features };
    let r = reply(&call);
    let _ = std::io::stdout().write_all(r.stdout.as_bytes());
    let _ = std::io::stderr().write_all(r.stderr.as_bytes());
    ExitCode::from(r.code)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call(agent: &str, args: &[&str], auth: Auth) -> Reply {
        reply(&Call {
            agent: agent.into(),
            args: args.iter().map(|a| (*a).to_owned()).collect(),
            auth,
            version: None,
            anthropic_key: false,
            models: None,
            features: None,
        })
    }

    #[test]
    fn claude_states() {
        let sub = call("claude", &["auth", "status", "--json"], Auth::Subscription);
        assert_eq!(sub.code, 0);
        assert!(sub.stdout.contains(r#""authMethod": "claude.ai""#), "{}", sub.stdout);
        assert!(call("claude", &["auth", "status", "--json"], Auth::Api).stdout.contains(r#""authMethod": "api_key""#));
        let none = call("claude", &["auth", "status", "--json"], Auth::None);
        assert_eq!(none.code, 1);
        assert!(none.stdout.contains(r#""loggedIn": false"#));
        assert_eq!(call("claude", &["--version"], Auth::None).stdout, "2.1.300 (Claude Code)\n");
        assert_eq!(call("claude", &["-p", "hello"], Auth::Subscription).code, 2);
    }

    #[test]
    fn the_model_catalogs() {
        let codex = call("codex", &["-c", "forced_login_method=\"chatgpt\"", "debug", "models"], Auth::Subscription);
        assert_eq!((codex.code, codex.stdout.as_str()), (0, CODEX_MODELS));
        assert_eq!(call("claude", &["--help"], Auth::Subscription).stdout, CLAUDE_HELP);
        let agy = call("gemini", &["models"], Auth::Subscription);
        assert_eq!((agy.stdout.as_str(), agy.stderr.as_str()), (AGY_MODELS, "Fetching available models...\n"));
        assert_eq!(call("gemini", &["--help"], Auth::Subscription).stderr, AGY_HELP);
        let failing = reply(&Call {
            agent: "codex".into(),
            args: vec!["debug".into(), "models".into()],
            auth: Auth::Subscription,
            version: None,
            anthropic_key: false,
            models: Some("fail".into()),
            features: None,
        });
        assert_eq!(failing.code, 1);
    }

    #[test]
    fn the_feature_list() {
        let ask = |features: Option<&str>| {
            reply(&Call {
                agent: "codex".into(),
                args: ["-c", "forced_login_method=\"chatgpt\"", "features", "list"].iter().map(|a| (*a).to_owned()).collect(),
                auth: Auth::Subscription,
                version: None,
                anthropic_key: false,
                models: None,
                features: features.map(str::to_owned),
            })
        };
        assert_eq!((ask(None).code, ask(None).stdout.as_str()), (0, CODEX_FEATURES));
        assert!(CODEX_FEATURES.lines().any(|l| l.split_whitespace().collect::<Vec<_>>() == ["image_generation", "stable", "true"]));
        assert!(ask(Some("off")).stdout.lines().any(|l| l.split_whitespace().collect::<Vec<_>>() == ["image_generation", "stable", "false"]));
        assert_eq!(ask(Some("fail")).code, 1);
        assert_eq!(ask(Some("???")).stdout, "???");
        assert_eq!(call("claude", &["features", "list"], Auth::Subscription).code, 2);
    }

    #[test]
    fn gemini_versions() {
        assert_eq!(call("gemini", &["--version"], Auth::None).stdout, "agy 1.4.3\n");
        assert_eq!(call("gemini", &["status"], Auth::Subscription).code, 2);
    }

    #[test]
    fn agy_usage_is_the_sign_in_question() {
        let signed_in = call("gemini", &["usage", "--json"], Auth::Subscription);
        assert_eq!((signed_in.code, signed_in.stdout.as_str(), signed_in.stderr.as_str()), (0, GEMINI_USAGE, ""));
        let signed_out = call("gemini", &["usage", "--json"], Auth::None);
        assert_eq!((signed_out.code, signed_out.stdout.as_str()), (1, ""));
        assert_eq!(signed_out.stderr, format!("{GEMINI_USAGE_SIGNED_OUT}\n"));
        assert_eq!(call("gemini", &["usage"], Auth::None).code, 1);
        assert!(call("gemini", &["--help"], Auth::None).stderr.lines().any(|l| l.trim_start().starts_with("usage ")), "the help names it");
    }

    #[test]
    fn states_in_a_file() {
        assert_eq!(state_in_file("api\n", "claude").as_deref(), Some("api"));
        assert_eq!(state_in_file("claude=none\ncodex = api\n", "codex").as_deref(), Some("api"));
        assert_eq!(state_in_file("codex=api\nsubscription", "claude").as_deref(), Some("subscription"));
        assert_eq!(state_in_file("codex=api", "claude"), None);
    }

    #[test]
    fn codex_states() {
        let forced = ["-c", "forced_login_method=\"chatgpt\"", "login", "status"];
        assert_eq!(call("codex", &forced, Auth::Subscription), Reply::err("Logged in using ChatGPT\n".into(), 0));
        assert_eq!(call("codex", &forced, Auth::Api), Reply::err("Not logged in\n".into(), 1));
        assert_eq!(call("codex", &["login", "status"], Auth::Api).stderr, "Logged in using an API key - sk-fake-***12345\n");
        assert_eq!(call("codex", &forced, Auth::None).code, 1);
        assert_eq!(call("codex", &["-c", "x=1", "--version"], Auth::None).stdout, "codex-cli 0.163.0\n");
        assert_eq!(call("cursor", &["--version"], Auth::None).code, 2);
    }
}

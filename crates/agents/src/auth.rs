//! Is each agent CLI signed in through the subscription? (docs/ARCHITECTURE.md › hard rules,
//! rule 2)
//!
//! - Claude Code: `claude auth status --json` must say `loggedIn: true` and
//!   `authMethod: "claude.ai"`. With `ANTHROPIC_API_KEY` set it says `authMethod: "api_key"`;
//!   signed out it says `loggedIn: false`, `authMethod: "none"` and exits with 1.
//! - Codex: `codex login status` must say "Logged in using ChatGPT" (on stderr). An API key login
//!   says "Logged in using an API key - sk-…"; signed out, "Not logged in" (exit 1). Codex always
//!   gets `forced_login_method="chatgpt"` ([`crate::spawn`]), and with it an API key login reads
//!   as "Not logged in" too.
//! - Gemini (`agy`, Antigravity CLI): `agy usage --json` (agy 1.5: "Show account quota usage") is the
//!   question, because it answers in seconds and never opens a sign-in. Signed in it prints
//!   `{"status": "SUCCESS", "response": "Gemini Models\tWeekly Limit Remaining\t100%\t…", "command":
//!   {"name": "usage", "data": {"groups": […]}}, …}` and exits with 0; signed out it exits with 1
//!   and "Error: Please sign in to view account usage. Launch the CLI without arguments to sign
//!   in." on stderr (both recorded on agy 1.5.25, the second in an empty home). The Google account's tokens are in the system keyring (Keychain,
//!   Secret Service, Credential Manager), which CraftCrew never reads, and the folder
//!   `~/.gemini/antigravity-cli/` says nothing: a signed-out `agy` makes it too. Before the
//!   question, `~/.gemini/antigravity-cli/settings.json` with `"modelProvider": "gemini"` (or an
//!   `auth.type` of `gemini-api-key` / `agent-platform`) is an API key, and no folder at all is "not
//!   signed in" (`agy` never ran). An `agy` whose `--help` names no `usage` subcommand is not
//!   asked (an older one could take the word for a prompt): [`GEMINI_CANNOT_BE_ASKED`]. A run that
//!   starts signed out all the same waits a minute in a sign-in of its own and ends with
//!   "authentication failed or timed out" ([`is_gemini_auth_error`]), which the parser and the
//!   runner turn into [`GEMINI_NOT_LOGGED_IN`].
//!
//! All three are asked through [`spawn_agent_process`], with the same cleaned environment an agent
//! gets, so the answer is the one that holds when the agent runs. No question spends the
//! subscription. [`assert_subscription`] is the check before an agent starts: a passed check is
//! trusted for [`ASSERT_TTL`].

use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use craftcrew_proto::AgentKind;
use craftcrew_proto::ipc::{AgentLogin, AgentStatus};
use serde_json::Value;

use crate::spawn::{SpawnOptions, spawn_agent_process};

pub const CLAUDE_NOT_SUBSCRIPTION: &str =
    "Claude Code is not signed in through a subscription. Run `claude auth login` and choose a Claude.ai account (Pro/Max).";
pub const CODEX_API_KEY: &str = "Codex uses an API key. Run `codex logout`, then `codex login`, and choose ChatGPT.";
pub const CODEX_NOT_LOGGED_IN: &str = "Codex is not signed in with a ChatGPT account (signing in with an API key does not count). Run `codex logout`, then `codex login`, and choose ChatGPT.";
pub const GEMINI_NOT_LOGGED_IN: &str = "Gemini (Antigravity CLI) is not signed in with a Google account: sign in by running `agy` once in a terminal and choosing your Google AI Pro/Ultra account (a Gemini API key does not count).";
pub const GEMINI_API_KEY: &str = "Gemini (Antigravity CLI) is set to use a Gemini API key (`modelProvider` or `auth.type` in ~/.gemini/antigravity-cli/settings.json). Remove that setting and sign in with your Google account by running `agy` in a terminal.";

/// An `agy` without `agy usage`: nothing safe to ask it.
pub const GEMINI_CANNOT_BE_ASKED: &str =
    "This Gemini (Antigravity CLI) cannot say whether it is signed in (it has no `agy usage`). Update it with `agy update`, then try again.";

/// `agy` is optional: what to do to have it.
pub const GEMINI_NOT_INSTALLED: &str = "Gemini (Antigravity CLI) (`agy`) was not found on PATH or in the usual folders. To use it: `curl -fsSL https://antigravity.google/cli/install.sh | bash`, then run `agy` once in a terminal and sign in with your Google AI Pro/Ultra account.";

/// `agy`'s own folder under the home folder, where its settings are.
pub const GEMINI_CLI_DIR: &str = ".gemini/antigravity-cli";

/// How long a passed [`assert_subscription`] is trusted.
pub const ASSERT_TTL: Duration = Duration::from_secs(5 * 60);

/// How long one `claude …` / `codex …` question may take.
const QUESTION_TIMEOUT: Duration = Duration::from_secs(20);

/// Where agent CLIs are often installed but a daemon started outside a shell has no `PATH` to:
/// relative to the home folder, then absolute.
const HOME_BIN_DIRS: &[&str] = &[".local/bin", ".claude/local", ".npm-global/bin", ".bun/bin"];
const SYSTEM_BIN_DIRS: &[&str] = &["/opt/homebrew/bin", "/usr/local/bin"];

pub fn bin_name(agent: AgentKind) -> &'static str {
    match agent {
        AgentKind::Claude => "claude",
        AgentKind::Codex => "codex",
        AgentKind::Gemini => "agy",
    }
}

fn display_name(agent: AgentKind) -> &'static str {
    match agent {
        AgentKind::Claude => "Claude Code",
        AgentKind::Codex => "Codex",
        AgentKind::Gemini => "Gemini (Antigravity CLI)",
    }
}

/// How `agy` says it has no sign-in, in lowercase: a headless run's result ("authentication failed
/// or timed out") and its stderr ("Authentication required. Please visit the URL to log in:"), a
/// subcommand ("Error: authentication required. Run 'agy' to log in."), `agy usage` ("Please sign
/// in to view account usage.") and its log ("You are not logged into Antigravity."). All but the
/// last recorded on agy 1.5.25; the texts are in its binary.
const GEMINI_AUTH_ERRORS: &[&str] =
    &["authentication required", "authentication failed or timed out", "please sign in", "not logged into antigravity"];

/// Whether `text` is `agy` saying it is not signed in ([`GEMINI_AUTH_ERRORS`]). A proxy asking for
/// its own password ("proxy authentication required") is not that.
pub fn is_gemini_auth_error(text: &str) -> bool {
    text.lines().map(str::to_lowercase).any(|line| !line.contains("proxy authentication") && GEMINI_AUTH_ERRORS.iter().any(|e| line.contains(e)))
}

/// Where Node version managers put the commands of their packages (`npm install -g
/// @openai/codex`), relative to the home folder; nvm's are listed apart ([`nvm_bin_dirs`]).
const NODE_MANAGER_DIRS: &[&str] = &[
    ".volta/bin",
    ".local/share/fnm/aliases/default/bin",
    "Library/Application Support/fnm/aliases/default/bin",
    ".asdf/shims",
    ".local/share/mise/shims",
    "Library/pnpm",
];

/// The agent's CLI: the first executable `claude` / `codex` / `agy` on `PATH`, then in the usual
/// install folders — a window opened from the Dock or Finder has none of the shell's `PATH`.
pub fn locate(agent: AgentKind) -> Option<PathBuf> {
    let mut path: Vec<PathBuf> = std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).collect();
    // The Windows installers' folders under `%LOCALAPPDATA%` (`~/.local/bin` elsewhere).
    if cfg!(windows) {
        path.extend(windows_install_dirs(agent, std::env::var_os("LOCALAPPDATA").filter(|v| !v.is_empty()).map(PathBuf::from).as_deref()));
    }
    let path = std::env::join_paths(path).unwrap_or_default();
    let home = std::env::home_dir();
    let nvm = std::env::var_os("NVM_DIR").filter(|v| !v.is_empty()).map(PathBuf::from);
    locate_in(agent, &path, home.as_deref(), nvm.as_deref())
}

/// Where `agent`'s Windows installer puts it, under `%LOCALAPPDATA%`: `agy\bin` for Gemini,
/// `Programs\OpenAI\Codex\bin` for Codex (Claude's `%USERPROFILE%\.local\bin` is a home folder).
pub fn windows_install_dirs(agent: AgentKind, local_app_data: Option<&Path>) -> Vec<PathBuf> {
    match (agent, local_app_data) {
        (AgentKind::Gemini, Some(dir)) => vec![dir.join("agy").join("bin")],
        (AgentKind::Codex, Some(dir)) => vec![dir.join("Programs").join("OpenAI").join("Codex").join("bin")],
        _ => Vec::new(),
    }
}

/// [`locate`] with `PATH`, the home folder and `NVM_DIR` given.
pub fn locate_in(agent: AgentKind, path: &std::ffi::OsStr, home: Option<&Path>, nvm_dir: Option<&Path>) -> Option<PathBuf> {
    locate_program_in(bin_name(agent), path, home, nvm_dir)
}

/// Another program the agents' work may need (`node`): the first executable `name` on `PATH`,
/// then in the folders [`locate`] looks in.
pub fn locate_program(name: &str) -> Option<PathBuf> {
    let nvm = std::env::var_os("NVM_DIR").filter(|v| !v.is_empty()).map(PathBuf::from);
    locate_program_in(name, &std::env::var_os("PATH").unwrap_or_default(), std::env::home_dir().as_deref(), nvm.as_deref())
}

/// [`locate_program`] with `PATH`, the home folder and `NVM_DIR` given.
pub fn locate_program_in(name: &str, path: &std::ffi::OsStr, home: Option<&Path>, nvm_dir: Option<&Path>) -> Option<PathBuf> {
    let mut dirs: Vec<PathBuf> = std::env::split_paths(path).collect();
    if let Some(home) = home {
        dirs.extend(HOME_BIN_DIRS.iter().map(|d| home.join(d)));
        let nvm = nvm_dir.map_or_else(|| home.join(".nvm"), Path::to_path_buf);
        dirs.extend(nvm_bin_dirs(&nvm));
        dirs.extend(NODE_MANAGER_DIRS.iter().map(|d| home.join(d)));
    }
    dirs.extend(SYSTEM_BIN_DIRS.iter().map(PathBuf::from));
    let pathext = if cfg!(windows) { Some(std::env::var("PATHEXT").unwrap_or_else(|_| DEFAULT_PATHEXT.to_owned())) } else { None };
    let names = program_names(name, pathext.as_deref());
    dirs.into_iter().flat_map(|dir| names.iter().map(move |name| dir.join(name))).find(|p| is_executable(p))
}

/// Windows' `PATHEXT` when the variable is missing.
const DEFAULT_PATHEXT: &str = ".COM;.EXE;.BAT;.CMD";

/// The file names `name` may have on `PATH`: just `name` without `pathext` (Unix); on Windows
/// `name` with each extension of `PATHEXT` in its order (`claude.exe`, `codex.cmd`, …), then bare.
pub fn program_names(name: &str, pathext: Option<&str>) -> Vec<String> {
    let mut names: Vec<String> = pathext
        .unwrap_or_default()
        .split(';')
        .map(str::trim)
        .filter(|ext| ext.starts_with('.') && ext.len() > 1)
        .map(|ext| format!("{name}{}", ext.to_ascii_lowercase()))
        .collect();
    names.push(name.to_owned());
    names
}

/// `<nvm>/versions/node/<version>/bin`, the newest version first.
fn nvm_bin_dirs(nvm: &Path) -> Vec<PathBuf> {
    let Ok(read) = std::fs::read_dir(nvm.join("versions/node")) else { return Vec::new() };
    let version = |name: &str| -> Vec<u64> { name.trim_start_matches('v').split('.').map(|n| n.parse().unwrap_or(0)).collect() };
    let mut found: Vec<(Vec<u64>, PathBuf)> =
        read.filter_map(Result::ok).map(|e| (version(&e.file_name().to_string_lossy()), e.path().join("bin"))).collect();
    found.sort_by(|a, b| b.0.cmp(&a.0));
    found.into_iter().map(|(_, dir)| dir).collect()
}

fn is_executable(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    }
    // No execute bit: a file found by its `PATHEXT` name is a program.
    #[cfg(windows)]
    {
        std::fs::metadata(path).is_ok_and(|m| m.is_file())
    }
}

/// What one question to the CLI produced.
pub(crate) struct Answer {
    pub(crate) success: bool,
    pub(crate) stdout: String,
    pub(crate) stderr: String,
}

/// Runs `bin args` through [`spawn_agent_process`] and waits up to [`QUESTION_TIMEOUT`].
pub(crate) fn ask(bin: &Path, args: &[&str], extra: &[(String, String)]) -> Result<Answer, String> {
    let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
    let mut extra_env: Vec<(String, String)> = crate::spawn::path_with_bin_dir(bin).into_iter().collect();
    extra_env.extend_from_slice(extra);
    ask_with(bin, &args, SpawnOptions { extra_env, ..Default::default() }, QUESTION_TIMEOUT)
}

/// Runs `bin args` through [`spawn_agent_process`] with `options` (folder, stdin, environment)
/// and waits up to `timeout`; a process that has not ended by then is killed with its group.
pub(crate) fn ask_with(bin: &Path, args: &[String], options: SpawnOptions, timeout: Duration) -> Result<Answer, String> {
    // A task's arguments are long: the start of the command says which it was.
    let mut shown: String = format!("{} {}", bin.display(), args.join(" ")).chars().take(160).collect();
    if shown.chars().count() == 160 {
        shown.push('…');
    }
    let mut process = spawn_agent_process(bin, args, options).map_err(|e| e.to_string())?;
    let stdout = read_all(process.child.stdout.take());
    let stderr = read_all(process.child.stderr.take());
    let started = Instant::now();
    let status = loop {
        match process.child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if started.elapsed() < timeout => std::thread::sleep(Duration::from_millis(20)),
            Ok(None) => {
                let _ = process.signal_group(crate::spawn::GroupSignal::Kill);
                let _ = process.child.wait();
                return Err(format!("`{shown}` did not answer within {} s", timeout.as_secs()));
            }
            Err(e) => return Err(format!("`{shown}`: {e}")),
        }
    };
    let text = |t: std::thread::JoinHandle<String>| t.join().unwrap_or_default();
    Ok(Answer { success: status.success(), stdout: text(stdout), stderr: text(stderr) })
}

/// Reads `pipe` to the end on its own thread (both pipes at once, so neither fills up).
fn read_all<R: std::io::Read + Send + 'static>(pipe: Option<R>) -> std::thread::JoinHandle<String> {
    std::thread::spawn(move || {
        let mut text = Vec::new();
        if let Some(mut pipe) = pipe {
            let _ = pipe.read_to_end(&mut text);
        }
        String::from_utf8_lossy(&text).into_owned()
    })
}

/// The version in `--version` output: the first word that starts with a digit
/// (`2.1.296 (Claude Code)`, `codex-cli 0.162.1`).
pub fn parse_version(text: &str) -> Option<String> {
    text.split_whitespace().find(|w| w.starts_with(|c: char| c.is_ascii_digit())).map(|w| w.trim_end_matches([',', ';', ')']).to_owned())
}

/// What `claude auth status --json` printed, judged. Only `loggedIn: true` with
/// `authMethod: "claude.ai"` is the subscription.
pub fn claude_login(stdout: &str) -> (AgentLogin, Option<String>, Option<String>) {
    let Ok(json) = serde_json::from_str::<Value>(stdout.trim()) else {
        return (AgentLogin::Unknown, None, None);
    };
    let text = |key: &str| json.get(key).and_then(Value::as_str).map(str::to_owned);
    let method = text("authMethod");
    let login = match (json.get("loggedIn").and_then(Value::as_bool), method.as_deref()) {
        (Some(true), Some("claude.ai")) => AgentLogin::Subscription,
        (Some(true), Some("api_key")) => AgentLogin::ApiKey,
        (Some(true), _) if json.get("apiKeySource").is_some() => AgentLogin::ApiKey,
        (Some(false), _) => AgentLogin::NotLoggedIn,
        _ => AgentLogin::Unknown,
    };
    (login, method, text("subscriptionType"))
}

/// What `codex login status` printed (stdout and stderr), judged. Only "Logged in using
/// ChatGPT" is the subscription.
pub fn codex_login(output: &str) -> (AgentLogin, Option<String>) {
    for line in output.lines().map(str::trim) {
        if line == "Logged in using ChatGPT" {
            return (AgentLogin::Subscription, Some("ChatGPT".to_owned()));
        }
        if line.starts_with("Logged in using an API key") {
            return (AgentLogin::ApiKey, Some("API key".to_owned()));
        }
        if line == "Not logged in" {
            return (AgentLogin::NotLoggedIn, None);
        }
    }
    (AgentLogin::Unknown, None)
}

/// `claude auth status --json` (and `--version`) with the `claude` found by [`locate`].
pub fn check_claude_auth() -> AgentStatus {
    check_at(AgentKind::Claude, locate(AgentKind::Claude).as_deref(), &[])
}

/// `codex login status` (and `--version`) with the `codex` found by [`locate`].
pub fn check_codex_auth() -> AgentStatus {
    check_at(AgentKind::Codex, locate(AgentKind::Codex).as_deref(), &[])
}

/// The `agy` sign-in (`agy usage --json`, see the module) and `--version`, with the `agy` found by
/// [`locate`].
pub fn check_gemini_auth() -> AgentStatus {
    check_at(AgentKind::Gemini, locate(AgentKind::Gemini).as_deref(), &[])
}

pub fn check(agent: AgentKind) -> AgentStatus {
    match agent {
        AgentKind::Claude => check_claude_auth(),
        AgentKind::Codex => check_codex_auth(),
        AgentKind::Gemini => check_gemini_auth(),
    }
}

/// The API key `agy`'s `settings.json` chooses, if it does (`settings`: the file's text, `None`:
/// not there): `modelProvider: "gemini"` or an `auth.type` of `gemini-api-key` / `agent-platform`.
/// Nothing secret is read: the tokens are in the keyring.
pub fn gemini_api_key(settings: Option<&str>) -> Option<String> {
    let json = settings.and_then(|s| serde_json::from_str::<Value>(s).ok())?;
    let text = |v: Option<&Value>| v.and_then(Value::as_str).map(str::to_owned);
    let provider = text(json.get("modelProvider"));
    let auth_type = text(json.get("auth").and_then(|a| a.get("type")));
    let by_key = provider.as_deref() == Some("gemini") || matches!(auth_type.as_deref(), Some("gemini-api-key" | "agent-platform"));
    by_key.then(|| auth_type.unwrap_or_else(|| "gemini-api-key".to_owned()))
}

/// What `agy usage --json` answered, judged: its "please sign in" (any [`is_gemini_auth_error`])
/// is not signed in; exit 0 with `status: "SUCCESS"` (or with no `status` to read, should the
/// answer's shape change) is the Google account; a failure that says something else (no network,
/// a flag it does not know) is unknown — never the subscription.
pub fn gemini_usage_login(success: bool, stdout: &str, stderr: &str) -> AgentLogin {
    if is_gemini_auth_error(stdout) || is_gemini_auth_error(stderr) {
        return AgentLogin::NotLoggedIn;
    }
    let status = serde_json::from_str::<Value>(stdout).ok().and_then(|v| v.get("status").and_then(Value::as_str).map(str::to_owned));
    if success && status.as_deref().is_none_or(|s| s == "SUCCESS") { AgentLogin::Subscription } else { AgentLogin::Unknown }
}

/// Whether `agy --help` (`help`: its stdout and stderr) names the `usage` subcommand.
pub fn agy_has_usage(help: &str) -> bool {
    help.lines().any(|line| line.split_whitespace().next() == Some("usage"))
}

/// The `agy` sign-in for the home folder `home`, asking the CLI at `bin` (see the module): the
/// login, the CLI's name for it and what is wrong.
fn gemini_check(bin: &Path, home: Option<&Path>, extra_env: &[(String, String)]) -> (AgentLogin, Option<String>, Option<String>) {
    let Some(dir) = home.map(|h| h.join(GEMINI_CLI_DIR)) else { return (AgentLogin::Unknown, None, Some(GEMINI_NOT_LOGGED_IN.to_owned())) };
    if let Some(method) = gemini_api_key(std::fs::read_to_string(dir.join("settings.json")).ok().as_deref()) {
        return (AgentLogin::ApiKey, Some(method), Some(GEMINI_API_KEY.to_owned()));
    }
    // `agy` never ran here, so nobody signed in with it; asking would only make the folder.
    if !dir.is_dir() {
        return (AgentLogin::NotLoggedIn, None, Some(GEMINI_NOT_LOGGED_IN.to_owned()));
    }
    // Only an `agy` that knows `usage` is asked: an older one might take the word for a prompt.
    let knows_usage = ask(bin, &["--help"], extra_env).is_ok_and(|a| agy_has_usage(&format!("{}\n{}", a.stdout, a.stderr)));
    if !knows_usage {
        return (AgentLogin::Unknown, None, Some(GEMINI_CANNOT_BE_ASKED.to_owned()));
    }
    let answer = match ask(bin, GEMINI_USAGE_QUESTION, extra_env) {
        Ok(answer) => answer,
        Err(e) => return (AgentLogin::Unknown, None, Some(format!("{}: the sign-in check failed: {e}", display_name(AgentKind::Gemini)))),
    };
    match gemini_usage_login(answer.success, &answer.stdout, &answer.stderr) {
        AgentLogin::Subscription => (AgentLogin::Subscription, Some("Google account".to_owned()), None),
        AgentLogin::Unknown => {
            let said = format!("{} {}", answer.stdout.trim(), answer.stderr.trim());
            let said: String = said.trim().chars().take(300).collect();
            let problem = format!("Unexpected answer to `agy {}`: \"{said}\". {GEMINI_NOT_LOGGED_IN}", GEMINI_USAGE_QUESTION.join(" "));
            (AgentLogin::Unknown, None, Some(problem))
        }
        login => (login, None, Some(GEMINI_NOT_LOGGED_IN.to_owned())),
    }
}

/// What `agy` is asked to learn whether it is signed in.
pub const GEMINI_USAGE_QUESTION: &[&str] = &["usage", "--json"];

/// The check with the CLI at `bin` (`None`: not found); `extra_env` is laid over the cleaned
/// environment as for an agent (tests pass `FAKE_AUTH` this way).
pub fn check_at(agent: AgentKind, bin: Option<&Path>, extra_env: &[(String, String)]) -> AgentStatus {
    let mut status =
        AgentStatus { agent, path: None, version: None, login: AgentLogin::Unknown, auth_method: None, subscription_type: None, problem: None };
    let Some(bin) = bin else {
        status.problem = Some(match agent {
            AgentKind::Gemini => GEMINI_NOT_INSTALLED.to_owned(),
            _ => format!(
                "{} (`{}`) was not found on PATH or in the usual folders. Install it and sign in through your subscription.",
                display_name(agent),
                bin_name(agent)
            ),
        });
        return status;
    };
    status.path = Some(bin.display().to_string());
    status.version = ask(bin, &["--version"], extra_env).ok().filter(|a| a.success).and_then(|a| parse_version(&a.stdout));
    let question: &[&str] = match agent {
        AgentKind::Claude => &["auth", "status", "--json"],
        AgentKind::Codex => &["login", "status"],
        AgentKind::Gemini => {
            // The home folder the agent gets (`HOME` laid over, as in tests).
            let home = extra_env.iter().rev().find(|(k, _)| k == "HOME").map(|(_, v)| PathBuf::from(v)).or_else(std::env::home_dir);
            let (login, method, problem) = gemini_check(bin, home.as_deref(), extra_env);
            status.login = login;
            status.auth_method = method;
            status.problem = problem;
            return status;
        }
    };
    let answer = match ask(bin, question, extra_env) {
        Ok(answer) => answer,
        Err(e) => {
            status.problem = Some(format!("{}: the sign-in check failed: {e}", display_name(agent)));
            return status;
        }
    };
    let (login, method, plan) = match agent {
        AgentKind::Claude => claude_login(&answer.stdout),
        AgentKind::Codex | AgentKind::Gemini => {
            let (login, method) = codex_login(&format!("{}\n{}", answer.stdout, answer.stderr));
            (login, method, None)
        }
    };
    status.login = login;
    status.auth_method = method;
    status.subscription_type = plan;
    status.problem = match (agent, login) {
        (_, AgentLogin::Subscription) => None,
        (AgentKind::Claude, AgentLogin::ApiKey | AgentLogin::NotLoggedIn) => Some(CLAUDE_NOT_SUBSCRIPTION.to_owned()),
        (AgentKind::Codex, AgentLogin::ApiKey) => Some(CODEX_API_KEY.to_owned()),
        (AgentKind::Codex, AgentLogin::NotLoggedIn) => Some(CODEX_NOT_LOGGED_IN.to_owned()),
        (AgentKind::Gemini, AgentLogin::ApiKey) => Some(GEMINI_API_KEY.to_owned()),
        (AgentKind::Gemini, AgentLogin::NotLoggedIn) => Some(GEMINI_NOT_LOGGED_IN.to_owned()),
        (_, AgentLogin::Unknown) => {
            let said = format!("{} {}", answer.stdout.trim(), answer.stderr.trim());
            let said: String = said.trim().chars().take(300).collect();
            let what_to_do = match agent {
                AgentKind::Claude => CLAUDE_NOT_SUBSCRIPTION,
                AgentKind::Codex => CODEX_NOT_LOGGED_IN,
                AgentKind::Gemini => GEMINI_NOT_LOGGED_IN,
            };
            Some(format!("Unexpected answer to `{} {}`: \"{said}\". {what_to_do}", bin_name(agent), question.join(" ")))
        }
    };
    status
}

/// Remembers when each agent last passed its check.
#[derive(Debug, Default)]
pub struct AuthCache {
    /// One slot per agent, in the order of [`AgentKind::ALL`].
    passed: Mutex<[Option<Instant>; AGENTS]>,
}

const AGENTS: usize = AgentKind::ALL.len();

impl AuthCache {
    pub const fn new() -> Self {
        Self { passed: Mutex::new([None; AGENTS]) }
    }

    /// `Ok` when `agent` passed within `ttl` before `now`, otherwise runs `check` and keeps a
    /// pass. A failed check is not kept: signing in takes effect on the next call.
    pub fn assert_with(&self, agent: AgentKind, now: Instant, ttl: Duration, check: impl FnOnce() -> AgentStatus) -> Result<(), String> {
        let slot = AgentKind::ALL.iter().position(|a| *a == agent).unwrap_or_default();
        let fresh = |passed: &[Option<Instant>; AGENTS]| passed.get(slot).copied().flatten().is_some_and(|t| now.saturating_duration_since(t) < ttl);
        if fresh(&self.passed.lock().unwrap_or_else(PoisonError::into_inner)) {
            return Ok(());
        }
        let status = check();
        let mut passed = self.passed.lock().unwrap_or_else(PoisonError::into_inner);
        if status.ok() {
            if let Some(entry) = passed.get_mut(slot) {
                *entry = Some(now);
            }
            Ok(())
        } else {
            if let Some(entry) = passed.get_mut(slot) {
                *entry = None;
            }
            Err(status.problem.unwrap_or_else(|| format!("{} is not signed in through a subscription", display_name(agent))))
        }
    }

    /// Drops `agent`'s pass, so the next [`AuthCache::assert_with`] asks again.
    pub fn forget(&self, agent: AgentKind) {
        let slot = AgentKind::ALL.iter().position(|a| *a == agent).unwrap_or_default();
        if let Some(entry) = self.passed.lock().unwrap_or_else(PoisonError::into_inner).get_mut(slot) {
            *entry = None;
        }
    }
}

static CACHE: AuthCache = AuthCache::new();

/// A run of `agent` ended for want of a sign-in: the pass [`assert_subscription`] remembers no
/// longer holds, and the next task is checked again rather than started.
pub fn forget_pass(agent: AgentKind) {
    CACHE.forget(agent);
}

/// Before an agent starts: `Ok` only when it is signed in through the subscription (checked at
/// most every [`ASSERT_TTL`] while it stays so); otherwise what the user must do.
pub fn assert_subscription(agent: AgentKind) -> Result<(), String> {
    CACHE.assert_with(agent, Instant::now(), ASSERT_TTL, || check(agent))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn program_names_follow_pathext() {
        assert_eq!(program_names("claude", None), ["claude"], "Unix: the name as it is");
        assert_eq!(program_names("codex", Some(".COM;.EXE;.BAT;.CMD")), ["codex.com", "codex.exe", "codex.bat", "codex.cmd", "codex"]);
        assert_eq!(program_names("claude", Some(" .Exe ; ;exe;.CMD;")), ["claude.exe", "claude.cmd", "claude"], "blanks and bad entries skipped");
        assert_eq!(program_names("claude", Some("")), ["claude"]);
    }

    fn executable(path: &Path) {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, "#!/bin/sh\n").unwrap();
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    /// A window opened from the Dock has `PATH=/usr/bin:/bin`: a Codex installed with nvm (or
    /// another Node version manager) is found in its folder anyway, the newest Node first.
    #[test]
    fn found_where_node_version_managers_put_it() {
        let home = tempfile::tempdir().unwrap();
        let h = home.path();
        let bare = std::ffi::OsStr::new("/usr/bin:/bin");
        assert_eq!(locate_in(AgentKind::Codex, bare, Some(h), None), None);
        executable(&h.join(".nvm/versions/node/v20.11.0/bin/codex"));
        executable(&h.join(".nvm/versions/node/v24.21.0/bin/codex"));
        executable(&h.join(".nvm/versions/node/v9.0.0/bin/codex"));
        assert_eq!(locate_in(AgentKind::Codex, bare, Some(h), None), Some(h.join(".nvm/versions/node/v24.21.0/bin/codex")));
        // `NVM_DIR` elsewhere.
        let other = tempfile::tempdir().unwrap();
        executable(&other.path().join("versions/node/v22.0.0/bin/codex"));
        assert_eq!(locate_in(AgentKind::Codex, bare, Some(h), Some(other.path())), Some(other.path().join("versions/node/v22.0.0/bin/codex")));
        // Volta, and `PATH` before all of them; Claude's own folder.
        let volta = tempfile::tempdir().unwrap();
        executable(&volta.path().join(".volta/bin/codex"));
        assert_eq!(locate_in(AgentKind::Codex, bare, Some(volta.path()), None), Some(volta.path().join(".volta/bin/codex")));
        let on_path = tempfile::tempdir().unwrap();
        executable(&on_path.path().join("codex"));
        let path = std::env::join_paths([on_path.path(), Path::new("/usr/bin")]).unwrap();
        assert_eq!(locate_in(AgentKind::Codex, &path, Some(h), None), Some(on_path.path().join("codex")));
        executable(&h.join(".local/bin/claude"));
        assert_eq!(locate_in(AgentKind::Claude, bare, Some(h), None), Some(h.join(".local/bin/claude")));
    }

    #[test]
    fn agy_is_found_where_its_installer_puts_it() {
        let home = tempfile::tempdir().unwrap();
        let bare = std::ffi::OsStr::new("/usr/bin:/bin");
        assert_eq!(locate_in(AgentKind::Gemini, bare, Some(home.path()), None), None);
        executable(&home.path().join(".local/bin/agy"));
        assert_eq!(locate_in(AgentKind::Gemini, bare, Some(home.path()), None), Some(home.path().join(".local/bin/agy")));
        // Windows: `%LOCALAPPDATA%\agy\bin`, added to the folders looked in.
        let local = Path::new("/c/Users/ana/AppData/Local");
        assert_eq!(windows_install_dirs(AgentKind::Gemini, Some(local)), [local.join("agy").join("bin")]);
        assert!(windows_install_dirs(AgentKind::Claude, Some(local)).is_empty());
        assert_eq!(windows_install_dirs(AgentKind::Codex, Some(local)), [local.join("Programs").join("OpenAI").join("Codex").join("bin")]);
        assert!(windows_install_dirs(AgentKind::Gemini, None).is_empty());
        let appdata = tempfile::tempdir().unwrap();
        executable(&appdata.path().join("agy/bin/agy"));
        let path = std::env::join_paths(windows_install_dirs(AgentKind::Gemini, Some(appdata.path()))).unwrap();
        assert_eq!(locate_in(AgentKind::Gemini, &path, None, None), Some(appdata.path().join("agy/bin/agy")));
    }

    #[test]
    fn gemini_answers() {
        // An API key in the settings is never the subscription.
        assert_eq!(gemini_api_key(None), None);
        assert_eq!(gemini_api_key(Some(r#"{"agentMode": "plan"}"#)), None);
        assert_eq!(gemini_api_key(Some(r#"{"auth": {"type": "oauth-personal"}}"#)), None);
        assert_eq!(gemini_api_key(Some(r#"{"trustedWorkspaces": ["/Users/ana/work"]}"#)), None);
        assert_eq!(gemini_api_key(Some(r#"{"modelProvider": "gemini"}"#)).as_deref(), Some("gemini-api-key"));
        assert_eq!(gemini_api_key(Some(r#"{"auth": {"type": "gemini-api-key"}}"#)).as_deref(), Some("gemini-api-key"));
        assert_eq!(gemini_api_key(Some(r#"{"auth": {"type": "agent-platform"}}"#)).as_deref(), Some("agent-platform"));
        assert_eq!(gemini_api_key(Some("not json")), None, "settings that do not parse name no key");
        // `agy usage --json`: what agy 1.5.25 says signed out, an answer, and neither.
        let signed_out = "Error: Please sign in to view account usage. Launch the CLI without arguments to sign in.\n";
        assert_eq!(gemini_usage_login(false, "", signed_out), AgentLogin::NotLoggedIn);
        let signed_in = r#"{"conversation_id":"","status":"SUCCESS","response":"Gemini Models\tWeekly Limit Remaining\t100%\t2026-12-15T00:24:18Z\n","command":{"name":"usage","data":{"groups":[]}}}"#;
        assert_eq!(gemini_usage_login(true, signed_in, ""), AgentLogin::Subscription);
        assert_eq!(gemini_usage_login(true, r#"{"status":"ERROR","error":"could not load the quota"}"#, ""), AgentLogin::Unknown);
        assert_eq!(gemini_usage_login(true, "Gemini Models  Weekly Limit Remaining  100%", ""), AgentLogin::Subscription, "another shape, exit 0");
        assert_eq!(gemini_usage_login(false, "", ""), AgentLogin::Unknown, "a failure is not a sign-in");
        assert_eq!(gemini_usage_login(false, "", "flags provided but not defined: -json"), AgentLogin::Unknown);
        assert_eq!(gemini_usage_login(true, r#"{"error": "authentication required"}"#, ""), AgentLogin::NotLoggedIn);
        assert!(agy_has_usage("Available subcommands:\n  models          List available models\n  usage           Show account quota usage\n"));
        assert!(!agy_has_usage("Usage of agy:\n  --model   Model for the current CLI session\n  models    List available models\n"));
    }

    /// Every way `agy` says it has no sign-in, and what is not that.
    #[test]
    fn gemini_auth_errors() {
        for said in [
            "Error: Authentication required. Run `agy` to sign in.",
            "Error: authentication required. Run 'agy' to log in, then retry.",
            "authentication failed or timed out",
            "Authentication required. Please visit the URL to log in:\n  https://accounts.google.com/o/oauth2/auth?access_type=offline",
            "Error: Please sign in to view account usage. Launch the CLI without arguments to sign in.",
            "error getting token source: You are not logged into Antigravity.",
        ] {
            assert!(is_gemini_auth_error(said), "{said}");
        }
        for said in ["quota exhausted", "407 Proxy Authentication Required", "OAuth setup failed for the MCP server figma", ""] {
            assert!(!is_gemini_auth_error(said), "{said}");
        }
    }

    #[test]
    fn versions() {
        assert_eq!(parse_version("2.1.296 (Claude Code)\n").as_deref(), Some("2.1.296"));
        assert_eq!(parse_version("codex-cli 0.162.1\n").as_deref(), Some("0.162.1"));
        assert_eq!(parse_version("agy 1.2.4\n").as_deref(), Some("1.2.4"));
        assert_eq!(parse_version("no version"), None);
    }

    #[test]
    fn claude_answers() {
        let sub = r#"{"loggedIn": true, "authMethod": "claude.ai", "apiProvider": "firstParty", "subscriptionType": "max"}"#;
        assert_eq!(claude_login(sub), (AgentLogin::Subscription, Some("claude.ai".into()), Some("max".into())));
        let key = r#"{"loggedIn": true, "authMethod": "api_key", "apiKeySource": "ANTHROPIC_API_KEY"}"#;
        assert_eq!(claude_login(key).0, AgentLogin::ApiKey);
        assert_eq!(claude_login(r#"{"loggedIn": true, "authMethod": "oauth_token", "apiKeySource": "apiKeyHelper"}"#).0, AgentLogin::ApiKey);
        assert_eq!(claude_login(r#"{"loggedIn": false, "authMethod": "none"}"#).0, AgentLogin::NotLoggedIn);
        // Only claude.ai is the subscription.
        assert_eq!(claude_login(r#"{"loggedIn": true, "authMethod": "bedrock"}"#).0, AgentLogin::Unknown);
        assert_eq!(claude_login(r#"{"loggedIn": "true", "authMethod": "claude.ai"}"#).0, AgentLogin::Unknown);
        assert_eq!(claude_login("Logged in").0, AgentLogin::Unknown);
    }

    #[test]
    fn codex_answers() {
        assert_eq!(codex_login("Logged in using ChatGPT\n"), (AgentLogin::Subscription, Some("ChatGPT".into())));
        assert_eq!(codex_login("\nLogged in using an API key - sk-fake-***56789\n").0, AgentLogin::ApiKey);
        assert_eq!(codex_login("Not logged in\n").0, AgentLogin::NotLoggedIn);
        assert_eq!(codex_login("Logged in using ChatGPT account of someone else").0, AgentLogin::Unknown);
        assert_eq!(codex_login("").0, AgentLogin::Unknown);
    }

    #[test]
    fn a_missing_cli_is_reported() {
        let s = check_at(AgentKind::Codex, None, &[]);
        assert!(!s.ok());
        assert_eq!(s.path, None);
        assert!(s.problem.unwrap().contains("`codex`"));
    }

    fn status(login: AgentLogin) -> AgentStatus {
        AgentStatus {
            agent: AgentKind::Claude,
            path: None,
            version: None,
            login,
            auth_method: None,
            subscription_type: None,
            problem: (login != AgentLogin::Subscription).then(|| CLAUDE_NOT_SUBSCRIPTION.to_owned()),
        }
    }

    #[test]
    fn a_pass_is_trusted_for_the_ttl_and_a_failure_never() {
        let cache = AuthCache::new();
        let ttl = Duration::from_secs(300);
        let t0 = Instant::now();
        let calls = std::cell::Cell::new(0);
        let checked = |login| {
            calls.set(calls.get() + 1);
            status(login)
        };
        assert_eq!(cache.assert_with(AgentKind::Claude, t0, ttl, || checked(AgentLogin::NotLoggedIn)), Err(CLAUDE_NOT_SUBSCRIPTION.into()));
        assert!(cache.assert_with(AgentKind::Claude, t0, ttl, || checked(AgentLogin::Subscription)).is_ok());
        assert_eq!(calls.get(), 2, "a failure is asked again");
        assert!(cache.assert_with(AgentKind::Claude, t0 + Duration::from_secs(299), ttl, || checked(AgentLogin::NotLoggedIn)).is_ok());
        assert_eq!(calls.get(), 2, "within 5 minutes the pass holds");
        assert!(cache.assert_with(AgentKind::Codex, t0, ttl, || checked(AgentLogin::ApiKey)).is_err(), "each agent on its own");
        assert!(cache.assert_with(AgentKind::Claude, t0 + ttl, ttl, || checked(AgentLogin::ApiKey)).is_err());
        assert_eq!(calls.get(), 4, "after 5 minutes it is asked again");
        // A run that ended signed out drops the pass at once.
        assert!(cache.assert_with(AgentKind::Gemini, t0, ttl, || checked(AgentLogin::Subscription)).is_ok());
        cache.forget(AgentKind::Gemini);
        assert!(cache.assert_with(AgentKind::Gemini, t0, ttl, || checked(AgentLogin::NotLoggedIn)).is_err());
        assert_eq!(calls.get(), 6, "a forgotten pass is asked again");
    }
}

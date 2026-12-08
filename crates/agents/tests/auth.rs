//! The subscription check against `fake-agent` as `claude`, `codex` and `agy`, in every login state.

use craftcrew_agents::auth::{CLAUDE_NOT_SUBSCRIPTION, CODEX_NOT_LOGGED_IN, GEMINI_API_KEY, GEMINI_CANNOT_BE_ASKED, GEMINI_NOT_LOGGED_IN, check_at};
use craftcrew_proto::AgentKind;
use craftcrew_proto::ipc::AgentLogin;
use serde_json::Value;

fn env(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect()
}

#[test]
fn claude_on_the_subscription_api_key_and_signed_out() {
    let dir = craftcrew_testkit::fake_bin_dir().unwrap();
    let claude = dir.path().join("claude");

    let s = check_at(AgentKind::Claude, Some(&claude), &env(&[("FAKE_AUTH", "subscription")]));
    assert!(s.ok(), "{s:?}");
    assert_eq!(s.auth_method.as_deref(), Some("claude.ai"));
    assert_eq!(s.subscription_type.as_deref(), Some("max"));
    assert_eq!(s.version.as_deref(), Some(craftcrew_testkit::fake_agent::CLAUDE_VERSION));
    assert_eq!(s.path.as_deref(), claude.to_str());
    assert_eq!(s.problem, None);

    let s = check_at(AgentKind::Claude, Some(&claude), &env(&[("FAKE_AUTH", "api")]));
    assert_eq!((s.login, s.auth_method.as_deref()), (AgentLogin::ApiKey, Some("api_key")));
    assert_eq!(s.problem.as_deref(), Some(CLAUDE_NOT_SUBSCRIPTION));

    let s = check_at(AgentKind::Claude, Some(&claude), &env(&[("FAKE_AUTH", "none")]));
    assert_eq!(s.login, AgentLogin::NotLoggedIn);
    assert_eq!(s.problem.as_deref(), Some(CLAUDE_NOT_SUBSCRIPTION));
}

#[test]
fn an_api_key_never_reaches_the_check() {
    // The real `claude` reports `api_key` whenever ANTHROPIC_API_KEY is set; the check runs with
    // the agent's cleaned environment, so it sees the subscription.
    let dir = craftcrew_testkit::fake_bin_dir().unwrap();
    let log = dir.path().join("calls.jsonl");
    let extra = env(&[("FAKE_AUTH", "subscription"), ("ANTHROPIC_API_KEY", "sk-ant-x"), ("FAKE_AGENT_LOG", log.to_str().unwrap())]);
    assert!(check_at(AgentKind::Claude, Some(&dir.path().join("claude")), &extra).ok());
    let calls: Vec<Value> = std::fs::read_to_string(&log).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    assert_eq!(calls.len(), 2, "--version and auth status");
    assert!(calls.iter().all(|c| c["api_vars"] == serde_json::json!([])), "{calls:?}");
}

#[test]
fn codex_on_the_subscription_api_key_and_signed_out() {
    let dir = craftcrew_testkit::fake_bin_dir().unwrap();
    let codex = dir.path().join("codex");
    let log = dir.path().join("calls.jsonl");

    let s = check_at(AgentKind::Codex, Some(&codex), &env(&[("FAKE_AUTH", "subscription"), ("FAKE_AGENT_LOG", log.to_str().unwrap())]));
    assert!(s.ok(), "{s:?}");
    assert_eq!(s.auth_method.as_deref(), Some("ChatGPT"));
    assert_eq!(s.version.as_deref(), Some(craftcrew_testkit::fake_agent::CODEX_VERSION));
    let status_call = std::fs::read_to_string(&log).unwrap().lines().map(|l| serde_json::from_str::<Value>(l).unwrap()).next_back().unwrap();
    assert_eq!(status_call["args"], serde_json::json!(["-c", "forced_login_method=\"chatgpt\"", "login", "status"]));

    // An API key login: with forced_login_method="chatgpt" Codex calls it "Not logged in".
    let s = check_at(AgentKind::Codex, Some(&codex), &env(&[("FAKE_AUTH", "api")]));
    assert!(!s.ok());
    assert_eq!(s.login, AgentLogin::NotLoggedIn);
    assert_eq!(s.problem.as_deref(), Some(CODEX_NOT_LOGGED_IN));

    let s = check_at(AgentKind::Codex, Some(&codex), &env(&[("FAKE_AUTH", "none")]));
    assert_eq!(s.login, AgentLogin::NotLoggedIn);
    assert_eq!(s.problem.as_deref(), Some(CODEX_NOT_LOGGED_IN));
}

#[test]
fn each_agent_has_its_own_state() {
    let dir = craftcrew_testkit::fake_bin_dir().unwrap();
    let extra = env(&[("FAKE_AUTH", "subscription"), ("FAKE_AUTH_CODEX", "none")]);
    assert!(check_at(AgentKind::Claude, Some(&dir.path().join("claude")), &extra).ok());
    assert!(!check_at(AgentKind::Codex, Some(&dir.path().join("codex")), &extra).ok());
}

/// `agy` is asked `--version`, `--help` and `agy usage --json`, never a prompt: the home folder it
/// gets (here a temporary one) says only whether it ever ran and whether an API key is chosen.
#[test]
fn gemini_signed_in_signed_out_with_an_api_key_and_not_installed() {
    let dir = craftcrew_testkit::fake_bin_dir().unwrap();
    let agy = dir.path().join("agy");
    let home = tempfile::tempdir().unwrap();
    let log = dir.path().join("calls.jsonl");
    let extra = env(&[("HOME", home.path().to_str().unwrap()), ("FAKE_AGENT_LOG", log.to_str().unwrap())]);
    let calls = || -> Vec<Value> {
        let all = std::fs::read_to_string(&log).unwrap_or_default().lines().map(|l| serde_json::from_str::<Value>(l).unwrap()).collect::<Vec<_>>();
        let _ = std::fs::remove_file(&log);
        all.into_iter().map(|c| c["args"].clone()).collect()
    };

    // `agy` never ran in this home: not signed in, and it is not even asked.
    let s = check_at(AgentKind::Gemini, Some(&agy), &extra);
    assert_eq!((s.login, s.problem.as_deref()), (AgentLogin::NotLoggedIn, Some(GEMINI_NOT_LOGGED_IN)));
    assert_eq!(s.version.as_deref(), Some(craftcrew_testkit::fake_agent::GEMINI_VERSION));
    assert!(GEMINI_NOT_LOGGED_IN.contains("sign in by running `agy` once in a terminal"));
    assert_eq!(calls(), [serde_json::json!(["--version"])]);

    // The folder is there and `agy usage --json` answers: signed in.
    let cli_dir = home.path().join(".gemini/antigravity-cli");
    std::fs::create_dir_all(&cli_dir).unwrap();
    let s = check_at(AgentKind::Gemini, Some(&agy), &extra);
    assert!(s.ok(), "{s:?}");
    assert_eq!(s.auth_method.as_deref(), Some("Google account"));
    assert_eq!(calls(), [serde_json::json!(["--version"]), serde_json::json!(["--help"]), serde_json::json!(["usage", "--json"])]);

    // The folder is there but nobody is signed in (a signed-out `agy` makes the folder too).
    let signed_out = env(&[("HOME", home.path().to_str().unwrap()), ("FAKE_AGENT_LOG", log.to_str().unwrap()), ("FAKE_AUTH_GEMINI", "none")]);
    let s = check_at(AgentKind::Gemini, Some(&agy), &signed_out);
    assert_eq!((s.login, s.problem.as_deref()), (AgentLogin::NotLoggedIn, Some(GEMINI_NOT_LOGGED_IN)), "{s:?}");
    assert_eq!(s.auth_method, None);
    let asked = calls();
    assert_eq!(asked.last(), Some(&serde_json::json!(["usage", "--json"])));
    assert!(!asked.iter().any(|a| a.as_array().unwrap().iter().any(|w| w == "--input-format" || w == "-p")), "never a run: {asked:?}");

    // An API key in the settings: said before anything is asked.
    std::fs::write(cli_dir.join("settings.json"), r#"{"modelProvider": "gemini", "agentMode": "accept-edits"}"#).unwrap();
    let s = check_at(AgentKind::Gemini, Some(&agy), &extra);
    assert_eq!((s.login, s.problem.as_deref()), (AgentLogin::ApiKey, Some(GEMINI_API_KEY)));
    assert_eq!(calls(), [serde_json::json!(["--version"])]);

    let s = check_at(AgentKind::Gemini, None, &extra);
    assert!(!s.ok() && s.path.is_none());
    assert!(s.problem.unwrap().contains("Gemini (Antigravity CLI) (`agy`) was not found"));
}

/// An `agy` whose help names no `usage` (before 1.5) is not asked it: the word could be taken for
/// a prompt. And an answer that is neither "signed in" nor "sign in" is never the subscription.
#[test]
fn an_agy_that_cannot_be_asked_and_an_answer_that_says_nothing() {
    use std::os::unix::fs::PermissionsExt as _;
    let dir = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(home.path().join(".gemini/antigravity-cli")).unwrap();
    let log = dir.path().join("calls.txt");
    let agy = dir.path().join("agy");
    let script = |usage_line: &str, usage_reply: &str| {
        let text = format!(
            "#!/bin/sh\necho \"$*\" >> '{}'\ncase \"$1\" in\n  --version) echo 'agy 1.4.4';;\n  --help) echo 'Usage of agy:' >&2; echo '  --model   Model for the current CLI session' >&2; echo '{usage_line}' >&2;;\n  usage) {usage_reply};;\n  *) echo 'a prompt was run' >&2; exit 9;;\nesac\n",
            log.display()
        );
        std::fs::write(&agy, text).unwrap();
        std::fs::set_permissions(&agy, std::fs::Permissions::from_mode(0o755)).unwrap();
        let _ = std::fs::remove_file(&log);
    };
    let extra = env(&[("HOME", home.path().to_str().unwrap())]);

    script("  models          List available models", "exit 9");
    let s = check_at(AgentKind::Gemini, Some(&agy), &extra);
    assert_eq!((s.login, s.problem.as_deref()), (AgentLogin::Unknown, Some(GEMINI_CANNOT_BE_ASKED)), "{s:?}");
    assert_eq!(s.version.as_deref(), Some("1.4.4"));
    assert_eq!(std::fs::read_to_string(&log).unwrap(), "--version\n--help\n", "`usage` was never sent");

    script("  usage           Show account quota usage", "echo 'Error: could not reach the server' >&2; exit 1");
    let s = check_at(AgentKind::Gemini, Some(&agy), &extra);
    assert_eq!(s.login, AgentLogin::Unknown, "{s:?}");
    let problem = s.problem.unwrap();
    assert!(problem.contains("could not reach the server") && problem.ends_with(GEMINI_NOT_LOGGED_IN), "{problem}");

    script(
        "  usage           Show account quota usage",
        "echo 'Error: Please sign in to view account usage. Launch the CLI without arguments to sign in.' >&2; exit 1",
    );
    let s = check_at(AgentKind::Gemini, Some(&agy), &extra);
    assert_eq!((s.login, s.problem.as_deref()), (AgentLogin::NotLoggedIn, Some(GEMINI_NOT_LOGGED_IN)));
}

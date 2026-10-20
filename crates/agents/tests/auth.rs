//! The subscription check against `fake-agent` as `claude`, `codex` and `agy`, in every login state.

use craftcrew_agents::auth::{CLAUDE_NOT_SUBSCRIPTION, CODEX_NOT_LOGGED_IN, GEMINI_API_KEY, GEMINI_NOT_LOGGED_IN, check_at};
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

/// `agy` is asked only `--version`; whether it signed in is read from its folder in the home folder
/// it gets (here a temporary one), never from the keyring and never by running a prompt.
#[test]
fn gemini_signed_in_signed_out_with_an_api_key_and_not_installed() {
    let dir = craftcrew_testkit::fake_bin_dir().unwrap();
    let agy = dir.path().join("agy");
    let home = tempfile::tempdir().unwrap();
    let log = dir.path().join("calls.jsonl");
    let extra = env(&[("HOME", home.path().to_str().unwrap()), ("FAKE_AGENT_LOG", log.to_str().unwrap())]);

    let s = check_at(AgentKind::Gemini, Some(&agy), &extra);
    assert_eq!((s.login, s.problem.as_deref()), (AgentLogin::NotLoggedIn, Some(GEMINI_NOT_LOGGED_IN)));
    assert_eq!(s.version.as_deref(), Some(craftcrew_testkit::fake_agent::GEMINI_VERSION));
    assert!(GEMINI_NOT_LOGGED_IN.contains("sign in by running `agy` once in a terminal"));

    let cli_dir = home.path().join(".gemini/antigravity-cli");
    std::fs::create_dir_all(&cli_dir).unwrap();
    let s = check_at(AgentKind::Gemini, Some(&agy), &extra);
    assert!(s.ok(), "{s:?}");
    assert_eq!(s.auth_method.as_deref(), Some("Google account"));

    std::fs::write(cli_dir.join("settings.json"), r#"{"modelProvider": "gemini", "agentMode": "accept-edits"}"#).unwrap();
    let s = check_at(AgentKind::Gemini, Some(&agy), &extra);
    assert_eq!((s.login, s.problem.as_deref()), (AgentLogin::ApiKey, Some(GEMINI_API_KEY)));

    let calls: Vec<Value> = std::fs::read_to_string(&log).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    assert!(calls.iter().all(|c| c["args"] == serde_json::json!(["--version"])), "only --version: {calls:?}");

    let s = check_at(AgentKind::Gemini, None, &extra);
    assert!(!s.ok() && s.path.is_none());
    assert!(s.problem.unwrap().contains("Gemini (Antigravity CLI) (`agy`) was not found"));
}

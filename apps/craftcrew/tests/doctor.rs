// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use common::{Sandbox, sandbox_with_apps};
use craftcrew_proto::ipc::{AgentLogin, DoctorReport, UpdateState};
use craftcrew_proto::{AgentKind, CraftApp};
use craftcrew_testkit::fake_agent::{CLAUDE_VERSION, CODEX_VERSION};
use craftcrew_testkit::{make_fake_app_bundle, release_fixture, write_releases};

/// VectorCraft 0.9.0 and PhotoCraft 0.7.0 installed, releases from the fixtures, the fake
/// agents on the subscription.
fn sandbox_like_this_mac() -> Sandbox {
    let (s, apps, _) = sandbox_with_apps();
    make_fake_app_bundle(&apps, CraftApp::VectorCraft, "0.9.0").unwrap();
    make_fake_app_bundle(&apps, CraftApp::PhotoCraft, "0.7.0").unwrap();
    let url = write_releases(&s.tmp.path().join("releases"), release_fixture).unwrap();
    s.ok(&["config", "set", "updates.release_url", &url]);
    s
}

#[test]
fn everything_on_the_subscription() {
    let s = sandbox_like_this_mac();
    let out = s.ok(&["doctor"]);
    let agents = format!(
        "Agents (subscription only, no API keys)\n  Claude Code: {CLAUDE_VERSION:<10} ✓ claude.ai (max)  {bin}/claude\n               · tested with 2.1.296–2.1.339; takes CraftCrew's arguments\n  Codex:       {CODEX_VERSION:<10} ✓ ChatGPT          {bin}/codex\n               · tested with 0.162.1–0.171.0; takes CraftCrew's arguments\n",
        bin = s.tmp.path().join("agents-bin").display()
    );
    assert!(out.starts_with(&agents), "{out}");
    assert!(out.contains("\nApps\n  VectorCraft  0.9.0  "), "{out}");
    assert!(out.contains("running: no · channel "), "{out}");
    assert!(out.contains("  FilmCraft    not installed\n"), "{out}");
    // Nothing is asked for the updates: before `craftcrew updates` the cache is empty.
    assert!(out.ends_with("Updates\n  Releases not checked yet: `craftcrew updates`.\n"), "{out}");
    assert_eq!(s.curl_log(), "");

    s.ok(&["updates"]);
    let out = s.ok(&["doctor"]);
    assert!(out.contains("\nUpdates\n  LightCraft   0.6.0 available, not installed  (`craftcrew install lightcraft`)\n"), "{out}");
    assert!(out.contains("  The installed apps are on the latest version.\n  From the cache, checked "), "{out}");
    assert_eq!(s.curl_log().lines().count(), CraftApp::ALL.len(), "doctor reads the cache only");

    // The agents were asked their version and login, Codex always with the ChatGPT login.
    let calls = s.agent_calls();
    let codex_status = calls.iter().find(|c| c["agent"] == "codex" && c["args"].as_array().unwrap().ends_with(&["login".into(), "status".into()]));
    assert_eq!(codex_status.unwrap()["args"], serde_json::json!(["-c", "forced_login_method=\"chatgpt\"", "login", "status"]));
    assert!(calls.iter().any(|c| c["agent"] == "claude" && c["args"] == serde_json::json!(["auth", "status", "--json"])));
}

#[test]
fn json_for_the_desktop_app() {
    let s = sandbox_like_this_mac();
    s.ok(&["updates"]);
    let report: DoctorReport = serde_json::from_str(&s.ok(&["doctor", "--json"])).unwrap();
    assert_eq!(
        report.agents.iter().map(|a| (a.agent, a.login)).collect::<Vec<_>>(),
        [(AgentKind::Claude, AgentLogin::Subscription), (AgentKind::Codex, AgentLogin::Subscription), (AgentKind::Gemini, AgentLogin::NotLoggedIn)]
    );
    // `agy` is there (`fake-agent`), but this home has no `~/.gemini/antigravity-cli`.
    assert_eq!(report.agents[2].version.as_deref(), Some(craftcrew_testkit::fake_agent::GEMINI_VERSION));
    assert!(report.agents[2].path.as_deref().is_some_and(|p| p.ends_with("/agy")));
    assert_eq!(report.agents[0].auth_method.as_deref(), Some("claude.ai"));
    assert_eq!(report.agents[1].auth_method.as_deref(), Some("ChatGPT"));
    assert_eq!(report.agents[1].version.as_deref(), Some(CODEX_VERSION));
    assert_eq!(report.apps.len(), CraftApp::ALL.len());
    assert!(report.apps[0].installed && !report.apps[2].installed);
    assert_eq!(report.updates.len(), CraftApp::ALL.len());
    assert_eq!(report.updates[2].state, UpdateState::Available);
    assert!(report.shell_api_vars.is_empty() && report.daemon_api_vars.is_empty());
}

#[test]
fn api_key_and_signed_out_are_refused_with_what_to_do() {
    let s = sandbox_like_this_mac();
    s.ok(&["doctor"]);
    // The daemon already runs; the fakes read their state from the file.
    s.set_fake_auth("claude=api\ncodex=none");
    let out = s.craftcrew(&["doctor"]);
    assert!(!out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("✗ API key (api_key)"), "{text}");
    assert!(
        text.contains("⚠ Claude Code is not signed in through a subscription. Run `claude auth login` and choose a Claude.ai account (Pro/Max).\n"),
        "{text}"
    );
    assert!(text.contains("✗ not signed in"), "{text}");
    assert!(text.contains("Run `codex logout`, then `codex login`, and choose ChatGPT."), "{text}");
    assert_eq!(String::from_utf8(out.stderr).unwrap(), "error: cannot work on the subscription: Claude Code, Codex\n");

    s.set_fake_auth("claude=none\ncodex=api");
    let report: DoctorReport = serde_json::from_str(&s.ok(&["doctor", "--json"])).unwrap();
    assert_eq!(report.agents[0].login, AgentLogin::NotLoggedIn);
    // Codex always runs with forced_login_method="chatgpt": an API key login is not a login.
    assert_eq!(report.agents[1].login, AgentLogin::NotLoggedIn);
    assert!(report.agents.iter().all(|a| a.problem.is_some()));

    s.set_fake_auth("subscription");
    assert!(s.craftcrew(&["doctor"]).status.success(), "a Gemini that is not signed in fails nothing");
}

#[test]
fn api_variables_in_the_shell_are_named_but_never_passed_on() {
    let s = sandbox_like_this_mac();
    s.ok(&["doctor"]);
    let out = s
        .command(&["doctor"])
        .env("ANTHROPIC_API_KEY", "sk-ant-secret")
        .env("OPENAI_BASE_URL", "http://x")
        .env("ANTHROPIC_MODEL", "opus")
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("\n⚠ API variables are set in this shell: ANTHROPIC_API_KEY, OPENAI_BASE_URL.\n"), "{text}");
    assert!(!text.contains("secret"));

    // A daemon started with a key: named, and the agents still never see it.
    let s = Sandbox::new();
    let out = s.command(&["doctor", "--json"]).env("CODEX_API_KEY", "sk-x").output().unwrap();
    let report: DoctorReport = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(report.daemon_api_vars, ["CODEX_API_KEY"]);
    assert_eq!(report.shell_api_vars, ["CODEX_API_KEY"]);
    // Gemini: `agy` is the fake, but this home has no sign-in.
    assert!(report.agents.iter().filter(|a| !a.agent.is_extra()).all(|a| a.login == AgentLogin::Subscription));
    assert!(s.agent_calls().iter().all(|c| c["api_vars"] == serde_json::json!([])));
}

//! The empty-prompt check of an agent CLI (`craftcrew_agents::drift::probe`): with `fake-agent`
//! as each CLI, and with the installed `claude` and `codex` when they are on PATH (`agy`'s is in
//! `gemini.rs`). No prompt is sent, so nothing is asked of a model.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::PathBuf;

use craftcrew_agents::drift::{check, probe, standing, tested};
use craftcrew_proto::drift::{CliStanding, ProbeState};
use craftcrew_proto::ipc::{AgentLogin, AgentStatus};
use craftcrew_proto::{AgentKind, PermissionMode};
use serde_json::Value;

fn env(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect()
}

fn bin_name(agent: AgentKind) -> &'static str {
    craftcrew_agents::auth::bin_name(agent)
}

#[test]
fn every_fake_cli_takes_a_tasks_arguments_in_every_mode() {
    let bins = craftcrew_testkit::fake_bin_dir().unwrap();
    let work = tempfile::tempdir().unwrap();
    let log = work.path().join("calls.jsonl");
    for agent in AgentKind::ALL {
        let bin = bins.path().join(bin_name(*agent));
        let scratch = work.path().join(agent.to_string());
        let got = probe(*agent, &bin, true, &scratch, &env(&[("FAKE_AGENT_LOG", log.to_str().unwrap())]));
        assert_eq!((got.state, got.detail.as_deref(), got.notes.len()), (ProbeState::Ok, None, 0), "{agent}");
    }
    // One start per permission mode, each with what a task gets; and `agy`'s empty
    // conversations are deleted again by their ids.
    let calls: Vec<Value> = std::fs::read_to_string(&log).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    let args = |agent: &str| -> Vec<String> { calls.iter().filter(|c| c["agent"] == agent).map(|c| c["args"].to_string()).collect() };
    assert_eq!(args("claude").len(), PermissionMode::ALL.len());
    assert!(args("claude").iter().all(|a| a.contains("--mcp-config") && a.contains("--append-system-prompt-file")), "{:?}", args("claude"));
    assert_eq!(args("claude").iter().filter(|a| a.contains("--dangerously-skip-permissions")).count(), 1);
    assert_eq!(args("codex").len(), PermissionMode::ALL.len());
    assert!(args("codex").iter().all(|a| a.contains("mcp_servers.craftcrew")), "{:?}", args("codex"));
    let agy = args("gemini");
    assert_eq!(agy.len(), PermissionMode::ALL.len() + 1, "{agy:?}");
    let clean: Vec<&String> = agy.iter().filter(|a| a.starts_with(r#"["conversations","clean","--yes","#)).collect();
    assert_eq!(clean.len(), 1, "{agy:?}");
    assert_eq!(clean[0].matches(craftcrew_testkit::fake_agent_run::FAKE_SESSION_ID).count(), PermissionMode::ALL.len());
}

#[test]
fn a_refused_argument_a_warning_and_a_cli_that_is_not_signed_in() {
    let bins = craftcrew_testkit::fake_bin_dir().unwrap();
    let work = tempfile::tempdir().unwrap();
    let codex = bins.path().join("codex");
    let refused = probe(AgentKind::Codex, &codex, true, work.path(), &env(&[("FAKE_EMPTY_PROMPT", "error: unexpected argument '--json' found")]));
    assert_eq!(refused.state, ProbeState::Failed);
    assert_eq!(refused.detail.as_deref(), Some("in the \"Read only\" mode it said: error: unexpected argument '--json' found"));

    let agy = bins.path().join("agy");
    let log = work.path().join("calls.jsonl");
    let warned = probe(AgentKind::Gemini, &agy, true, work.path(), &env(&[("FAKE_EMPTY_PROMPT", "auto-unavailable")]));
    assert_eq!(warned.state, ProbeState::Ok);
    assert_eq!(warned.notes, ["in the \"Auto\" mode: --mode auto is not available for this account; continuing in the default mode."]);
    // Not signed in: `agy` is not started at all (it would open its sign-in).
    let skipped = probe(AgentKind::Gemini, &agy, false, work.path(), &env(&[("FAKE_AGENT_LOG", log.to_str().unwrap())]));
    assert_eq!(
        (skipped.state, skipped.detail.as_deref()),
        (ProbeState::Skipped, Some("agy is not signed in, and asking it would start its sign-in"))
    );
    assert!(!log.exists());
    // A CLI that is not there: nothing to start, nothing to say.
    let gone = probe(AgentKind::Claude, &work.path().join("no-claude"), true, work.path(), &[]);
    assert_eq!(gone.state, ProbeState::Skipped, "{gone:?}");

    // With the version: outside the range is a warning.
    let status = AgentStatus {
        agent: AgentKind::Codex,
        path: Some(codex.display().to_string()),
        version: Some("0.200.0".into()),
        login: AgentLogin::Subscription,
        auth_method: None,
        subscription_type: None,
        problem: None,
    };
    let checked = check(&status, work.path(), &[]);
    assert_eq!((checked.standing, checked.probe.state), (CliStanding::Newer, ProbeState::Ok));
    assert_eq!(
        checked.warnings(),
        [
            "Codex 0.200.0 is newer than the versions CraftCrew was tested with (0.162.1–0.171.0); it still takes the arguments CraftCrew starts it with. If its tasks misbehave, update CraftCrew."
        ]
    );
}

/// The architecture document names the same tested versions as the code.
#[test]
fn the_document_names_the_tested_versions() {
    let doc = std::fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/ARCHITECTURE.md")).unwrap();
    for agent in AgentKind::ALL {
        let range = tested(*agent);
        let row = format!("| `{}` | {} | {} |", bin_name(*agent), range.from, range.to);
        assert!(doc.contains(&row), "docs/ARCHITECTURE.md › CLI versions has no row {row}");
    }
}

fn on_path(name: &str) -> Option<PathBuf> {
    std::env::split_paths(&std::env::var_os("PATH")?).map(|d| d.join(name)).find(|p| p.is_file())
}

/// The installed `claude` and `codex` answer an empty prompt as the tested versions do, with
/// everything a task gets, in every permission mode. A newer version than the tested ones is
/// said, not failed: the check is what tells whether it still fits.
#[test]
fn the_installed_claude_and_codex_take_a_tasks_arguments() {
    for agent in [AgentKind::Claude, AgentKind::Codex] {
        let Some(bin) = on_path(bin_name(agent)) else {
            eprintln!("{} is not on PATH: not checked", bin_name(agent));
            continue;
        };
        let work = tempfile::tempdir().unwrap();
        let got = probe(agent, &bin, true, work.path(), &[]);
        assert_eq!(got.state, ProbeState::Ok, "{agent}: {got:?}");
        let version = craftcrew_agents::models::version_at(&bin, &[]);
        eprintln!("{agent} {version:?}: {:?} against {:?}; notes: {:?}", standing(agent, version.as_deref()), tested(agent), got.notes);
    }
}

//! `craftcrew doctor` holds each agent CLI against the versions CraftCrew was tested with: the
//! version against the range, and whether the CLI still takes a task's arguments (asked with an
//! empty prompt, which is no run). The daemon runs `fake-agent`, told to be another version, to
//! refuse an argument, or to warn as `agy` does for an account without the Auto mode.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use common::{Sandbox, sandbox_with_apps};
use craftcrew_proto::AgentKind;
use craftcrew_proto::drift::{CliStanding, ProbeState};
use craftcrew_proto::ipc::DoctorReport;
use serde_json::Value;

/// A sandbox whose daemon was started with `env`; `agy` is signed in when `gemini`.
fn lab(env: &[(&str, &str)], gemini: bool) -> Sandbox {
    let (s, _, _) = sandbox_with_apps();
    if gemini {
        std::fs::create_dir_all(s.tmp.path().join(".gemini/antigravity-cli")).unwrap();
    }
    s.craftcrew(&["daemon", "--stop"]);
    let args = s.tmp.path().join("args.jsonl").display().to_string();
    let out = s.command(&["daemon"]).env("FAKE_ARGS_OUT", &args).envs(env.iter().copied()).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    s
}

/// The starts of `agent` for a task (not `--version` and the like) so far.
fn starts(s: &Sandbox, agent: &str) -> Vec<Value> {
    let run = |c: &Value| {
        let args: Vec<&str> = c["args"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
        args.contains(&"-p") || args.contains(&"exec") || args.contains(&"--input-format")
    };
    s.agent_calls().into_iter().filter(|c| c["agent"] == agent && run(c)).collect()
}

#[test]
fn a_version_outside_the_tested_range_is_a_warning() {
    let s = lab(
        &[("FAKE_AGENT_VERSION_CODEX", "0.180.0"), ("FAKE_AGENT_VERSION_GEMINI", "1.2.4"), ("FAKE_EMPTY_PROMPT_GEMINI", "auto-unavailable")],
        true,
    );
    let out = s.ok(&["doctor"]);
    // Claude Code: a tested version that takes the arguments — the range, and nothing else.
    assert!(out.contains("/claude\n               · tested with 2.1.296–2.1.339; takes CraftCrew's arguments\n  Codex:"), "{out}");
    // Codex updated itself past the range.
    assert!(
        out.contains(
            "/codex\n               · tested with 0.162.1–0.171.0; takes CraftCrew's arguments\n               ⚠ Codex 0.180.0 is newer than the versions CraftCrew was tested with (0.162.1–0.171.0); it still takes the arguments CraftCrew starts it with. If its tasks misbehave, update CraftCrew.\n"
        ),
        "{out}"
    );
    // An old agy, and what it said about the account's modes.
    assert!(
        out.contains(
            "               ⚠ agy 1.2.4 is older than the versions CraftCrew was tested with (1.4.3–1.5.25); it still takes the arguments CraftCrew starts it with. Update it.\n               ⚠ agy 1.2.4: in the \"Auto\" mode: --mode auto is not available for this account; continuing in the default mode.\n"
        ),
        "{out}"
    );

    let report: DoctorReport = serde_json::from_str(&s.ok(&["doctor", "--json"])).unwrap();
    let standings: Vec<(AgentKind, CliStanding, ProbeState)> = report.cli_checks.iter().map(|c| (c.agent, c.standing, c.probe.state)).collect();
    assert_eq!(
        standings,
        [
            (AgentKind::Claude, CliStanding::Tested, ProbeState::Ok),
            (AgentKind::Codex, CliStanding::Newer, ProbeState::Ok),
            (AgentKind::Gemini, CliStanding::Older, ProbeState::Ok),
        ]
    );
    assert_eq!((report.cli_checks[1].tested_from.as_str(), report.cli_checks[1].tested_to.as_str()), ("0.162.1", "0.171.0"));

    // Each CLI was started once per permission mode with a task's arguments, and only for the
    // first `doctor`: the check is kept for the same CLI and version.
    for agent in ["claude", "codex", "gemini"] {
        assert_eq!(starts(&s, agent).len(), 4, "{agent}");
    }
    let codex = &starts(&s, "codex")[0]["args"];
    assert!(codex.as_array().unwrap().iter().any(|a| a == "--json") && codex.to_string().contains("mcp_servers.craftcrew"), "{codex}");
    // No prompt was sent, so none of it was a run.
    assert!(!s.tmp.path().join("args.jsonl").exists());
    assert!(!s.home().join("cache/agents/probe-codex").exists(), "the scratch folder is removed");
}

#[test]
fn a_cli_that_refuses_an_argument_and_one_that_is_not_signed_in() {
    let s = lab(&[("FAKE_EMPTY_PROMPT_CODEX", "error: unexpected argument '--skip-git-repo-check' found")], false);
    let out = s.ok(&["doctor"]);
    assert!(
        out.contains(
            "               · tested with 0.162.1–0.171.0; does not take CraftCrew's arguments\n               ⚠ Codex 0.163.0 does not answer CraftCrew's arguments as the tested versions (0.162.1–0.171.0) do: in the \"Read only\" mode it said: error: unexpected argument '--skip-git-repo-check' found. Its tasks may fail until CraftCrew is updated for it.\n"
        ),
        "{out}"
    );
    // `agy` is not signed in: asking would start its sign-in, so it is not asked.
    assert!(out.contains("               · tested with 1.4.3–1.5.25; arguments not checked\n"), "{out}");
    assert!(starts(&s, "gemini").is_empty());
    let report: DoctorReport = serde_json::from_str(&s.ok(&["doctor", "--json"])).unwrap();
    let agy = &report.cli_checks[2];
    assert_eq!((agy.probe.state, agy.standing), (ProbeState::Skipped, CliStanding::Tested));
    assert_eq!(agy.probe.detail.as_deref(), Some("agy is not signed in, and asking it would start its sign-in"));
    assert!(agy.warnings().is_empty(), "a tested version that was not asked is no warning");
    assert!(report.cli_checks[1].broken());
}

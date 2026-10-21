//! `craftcrew agents models` and the daemon's `agents.models` against `fake-agent` as `claude`,
//! `codex` and `agy`: the catalogs from the fixtures, kept a day and per CLI version, `--refresh`,
//! and a CLI that is missing or fails.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use common::Sandbox;
use craftcrew_proto::AgentKind;
use craftcrew_proto::ipc::{AgentModels, CatalogSource};
use serde_json::Value;

/// The daemon started anew with `env`.
fn lab(env: &[(&str, String)]) -> Sandbox {
    let s = Sandbox::new();
    s.craftcrew(&["daemon", "--stop"]);
    let out = s.command(&["daemon"]).envs(env.iter().map(|(k, v)| (*k, v.as_str()))).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    s
}

fn catalogs(s: &Sandbox, args: &[&str]) -> Vec<AgentModels> {
    let mut all = vec!["agents", "models", "--json"];
    all.extend_from_slice(args);
    serde_json::from_str(&s.ok(&all)).unwrap()
}

fn ids(c: &AgentModels) -> Vec<&str> {
    c.models.iter().map(|m| m.id.as_str()).collect()
}

/// How many times the fake agents were asked for a model list.
fn list_calls(s: &Sandbox) -> usize {
    let asked = |c: &Value, args: &[&str]| c["args"].as_array().is_some_and(|a| a.iter().rev().take(args.len()).rev().eq(args.iter()));
    s.agent_calls()
        .iter()
        .filter(|c| asked(c, &["debug", "models"]) || asked(c, &["models"]) || (c["agent"] == "claude" && asked(c, &["--help"])))
        .count()
}

#[test]
fn every_agent_from_its_cli() {
    let s = lab(&[]);
    let all = catalogs(&s, &[]);
    assert_eq!(all.iter().map(|c| c.agent).collect::<Vec<_>>(), AgentKind::ALL);
    for c in &all {
        assert_eq!((c.source, c.error.as_deref()), (CatalogSource::Cli, None), "{c:?}");
    }
    let (claude, codex, gemini) = (&all[0], &all[1], &all[2]);
    assert_eq!(ids(claude), ["fable", "opus", "sonnet", "haiku"]);
    assert_eq!(claude.efforts, ["low", "medium", "high", "xhigh", "max"]);
    assert_eq!(claude.cli_version.as_deref(), Some(craftcrew_testkit::fake_agent::CLAUDE_VERSION));
    assert_eq!(ids(codex), ["gpt-6.1-sol", "gpt-6-sol", "gpt-5.6-luna"]);
    assert_eq!(codex.models[0].default_effort.as_deref(), Some("low"));
    assert_eq!(codex.cli_version.as_deref(), Some(craftcrew_testkit::fake_agent::CODEX_VERSION));
    assert_eq!(ids(gemini).first(), Some(&"gemini-3.8-flash-high"));
    assert_eq!(gemini.efforts, ["low", "medium", "high", "xhigh", "max"], "from agy --help");
    for agent in ["claude", "codex", "gemini"] {
        assert!(s.home().join(format!("cache/agents/{agent}-models.json")).is_file(), "{agent}");
    }

    // The table: the default effort marked.
    let text = s.ok(&["agents", "models", "codex"]);
    assert!(text.starts_with(&format!("Codex (codex {}, from the CLI)\n", craftcrew_testkit::fake_agent::CODEX_VERSION)), "{text}");
    let sol = text.lines().find(|l| l.trim_start().starts_with("gpt-6.1-sol")).unwrap();
    assert!(sol.contains("GPT-6.1-Sol") && sol.ends_with("low* medium high xhigh max ultra"), "{sol}");
    let text = s.ok(&["agents", "models", "claude"]);
    assert!(text.contains("fable opus sonnet haiku") && text.contains("(or a full model name)"), "{text}");
    assert!(!s.craftcrew(&["agents", "models", "gpt"]).status.success(), "an unknown agent");
}

#[test]
fn kept_a_day_and_per_version_and_refreshed_on_demand() {
    let list = tempfile::NamedTempFile::new().unwrap();
    let models = |slug: &str| {
        format!(
            r#"{{"models": [{{"slug": "{slug}", "display_name": "{slug}", "visibility": "list", "priority": 1, "default_reasoning_level": "medium", "supported_reasoning_levels": [{{"effort": "medium"}}]}}]}}"#
        )
    };
    std::fs::write(list.path(), models("first")).unwrap();
    let s = lab(&[("FAKE_MODELS_CODEX", list.path().display().to_string())]);
    assert_eq!(ids(&catalogs(&s, &["codex"])[0]), ["first"]);
    let asked = list_calls(&s);

    // Kept: the CLI's new list is not read again…
    std::fs::write(list.path(), models("second")).unwrap();
    assert_eq!(ids(&catalogs(&s, &["codex"])[0]), ["first"]);
    assert_eq!(list_calls(&s), asked, "only --version was asked");
    // …until --refresh.
    assert_eq!(ids(&catalogs(&s, &["codex", "--refresh"])[0]), ["second"]);

    // Kept for another version of the CLI: read again.
    let file = s.home().join("cache/agents/codex-models.json");
    let mut kept: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    kept["catalog"]["cli_version"] = "0.1.0".into();
    std::fs::write(&file, serde_json::to_vec(&kept).unwrap()).unwrap();
    std::fs::write(list.path(), models("third")).unwrap();
    assert_eq!(ids(&catalogs(&s, &["codex"])[0]), ["third"]);

    // Older than a day: read again.
    let mut kept: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    kept["fetched_at"] = (kept["fetched_at"].as_i64().unwrap() - 25 * 3_600_000).into();
    std::fs::write(&file, serde_json::to_vec(&kept).unwrap()).unwrap();
    std::fs::write(list.path(), models("fourth")).unwrap();
    assert_eq!(ids(&catalogs(&s, &["codex"])[0]), ["fourth"]);
}

#[test]
fn a_missing_or_failing_cli_is_an_error_not_a_crash() {
    let s = lab(&[("FAKE_MODELS_CODEX", "fail".into())]);
    std::fs::remove_file(s.tmp.path().join("agents-bin/agy")).unwrap();
    let all = catalogs(&s, &[]);
    let gemini = all.iter().find(|c| c.agent == AgentKind::Gemini).unwrap();
    assert_eq!((gemini.source, gemini.error.as_deref()), (CatalogSource::Builtin, Some("agy is not installed")));
    assert_eq!(gemini.efforts, ["low", "medium", "high"], "built in");
    let codex = all.iter().find(|c| c.agent == AgentKind::Codex).unwrap();
    assert_eq!(codex.source, CatalogSource::Builtin);
    assert!(codex.error.as_deref().unwrap().starts_with("`codex debug models` failed"), "{codex:?}");
    // Not kept: installing it (or a working CLI) shows on the next call.
    assert!(!s.home().join("cache/agents/gemini-models.json").exists());
    assert!(!s.home().join("cache/agents/codex-models.json").exists());
    let text = s.ok(&["agents", "models", "gemini"]);
    assert!(text.starts_with("Gemini (agy is not installed)\n"), "{text}");
}

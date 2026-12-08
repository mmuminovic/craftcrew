//! `craftcrew agents capabilities` and the daemon's `agents.capabilities` against `fake-agent` as
//! `claude`, `codex` and `agy`: Codex's image tool on, off, unreadable and with no CLI at all, the
//! feature list kept a day and per CLI version, the lines in `doctor`, and the browser found for
//! pictures from code. Nothing here asks an agent to make anything.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use common::Sandbox;
use craftcrew_proto::AgentKind;
use craftcrew_proto::capabilities::{AgentCapabilities, Capabilities, Capability, CapabilitySource};
use craftcrew_proto::ipc::DoctorReport;
use craftcrew_testkit::fake_agent::CODEX_VERSION;
use serde_json::Value;

/// The daemon started anew with `env`.
fn lab(env: &[(&str, String)]) -> Sandbox {
    let s = Sandbox::new();
    s.craftcrew(&["daemon", "--stop"]);
    let out = s.command(&["daemon"]).envs(env.iter().map(|(k, v)| (*k, v.as_str()))).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    s
}

fn capabilities(s: &Sandbox, args: &[&str]) -> Capabilities {
    let mut all = vec!["agents", "capabilities", "--json"];
    all.extend_from_slice(args);
    serde_json::from_str(&s.ok(&all)).unwrap()
}

fn codex(s: &Sandbox, args: &[&str]) -> AgentCapabilities {
    let mut all = vec!["codex"];
    all.extend_from_slice(args);
    capabilities(s, &all).agents.remove(0)
}

/// How many times the fake `codex` was asked `features list`.
fn feature_calls(s: &Sandbox) -> usize {
    s.agent_calls()
        .iter()
        .filter(|c| c["agent"] == "codex" && c["args"].as_array().is_some_and(|a| a.ends_with(&["features".into(), "list".into()])))
        .count()
}

#[test]
fn three_agents_with_the_image_tool_on() {
    let s = lab(&[]);
    let all = capabilities(&s, &[]);
    assert_eq!(all.agents.iter().map(|c| c.agent).collect::<Vec<_>>(), AgentKind::ALL);
    let (claude, codex, gemini) = (&all.agents[0], &all.agents[1], &all.agents[2]);

    assert_eq!((claude.image, claude.video, claude.checked), (Capability::No, Capability::No, CapabilitySource::Known));
    assert!(claude.reason.as_deref().unwrap().contains("render_html"), "{claude:?}");

    assert_eq!((codex.image, codex.video, codex.checked), (Capability::Yes, Capability::No, CapabilitySource::Cli));
    assert!(codex.how.as_deref().unwrap().contains("image_gen"), "{codex:?}");
    assert_eq!((codex.reason.as_deref(), codex.cli_version.as_deref()), (None, Some(CODEX_VERSION)));

    // `agy` is on PATH, but this home has no `~/.gemini/antigravity-cli`: not signed in.
    assert_eq!((gemini.image, gemini.video), (Capability::No, Capability::No));
    assert!(gemini.reason.as_deref().unwrap().contains("not signed in"), "{gemini:?}");
    assert_eq!(all.image_maker(), Some(AgentKind::Codex));
    assert_eq!(all.render.iter().map(|t| t.name.as_str()).collect::<Vec<_>>(), ["chromium", "node", "ffmpeg"]);

    // Signed in: assumed, since `agy` has nothing to ask.
    std::fs::create_dir_all(s.tmp.path().join(".gemini/antigravity-cli")).unwrap();
    let gemini = capabilities(&s, &["gemini"]).agents.remove(0);
    assert_eq!((gemini.image, gemini.video, gemini.checked), (Capability::Yes, Capability::No, CapabilitySource::Assumed));
    assert!(gemini.how.as_deref().unwrap().contains("generate_image"), "{gemini:?}");

    // The feature list is the only thing Codex was asked besides its version and sign-in, with the
    // ChatGPT login forced; nobody was given a prompt.
    let calls = s.agent_calls();
    let asked = calls.iter().find(|c| c["agent"] == "codex" && c["args"].as_array().unwrap().ends_with(&["features".into(), "list".into()])).unwrap();
    assert_eq!(asked["args"], serde_json::json!(["-c", "forced_login_method=\"chatgpt\"", "features", "list"]));
    assert_eq!(asked["api_vars"], serde_json::json!([]));
    let run = |c: &Value| c["args"].as_array().unwrap().iter().any(|a| a == "exec" || a == "-p" || a == "--print");
    assert!(!calls.iter().any(run), "{calls:?}");

    // For people.
    let text = s.ok(&["agents", "capabilities"]);
    assert!(
        text.starts_with("What each agent can make from a prompt (subscription only, no API keys)\n  Claude Code: images ✗  video ✗  "),
        "{text}"
    );
    assert!(text.contains("\n  Codex:       images ✓  video ✗  Codex's built-in image_gen tool"), "{text}");
    assert!(text.contains("\nPictures and clips from code\n  chromium:    "), "{text}");
    assert!(text.contains("\nPictures are made by Codex; "), "{text}");
    assert!(!s.craftcrew(&["agents", "capabilities", "gpt"]).status.success(), "an unknown agent");
}

#[test]
fn the_image_tool_turned_off_or_not_listed() {
    let s = lab(&[("FAKE_FEATURES_CODEX", "off".into())]);
    // Off in the user's Codex settings: the tool is there, and the run that makes a picture
    // turns it on itself, so Codex still counts.
    let c = codex(&s, &[]);
    assert_eq!((c.image, c.checked, c.reason.as_deref()), (Capability::Yes, CapabilitySource::Cli, None));
    assert!(c.how.as_deref().unwrap().contains("off in your Codex settings"), "{c:?}");
    assert_eq!(capabilities(&s, &[]).image_maker(), Some(AgentKind::Codex));
    let text = s.ok(&["agents", "capabilities"]);
    assert!(
        text.contains("\n  Codex:       images ✓  video ✗  Codex's built-in image_gen tool (image_generation: stable; off in your Codex settings"),
        "{text}"
    );

    // An older Codex: features, but not this one.
    let list = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(list.path(), "hooks  stable  true\nshell_tool  under development  false\n").unwrap();
    let s = lab(&[("FAKE_FEATURES_CODEX", list.path().display().to_string())]);
    let c = codex(&s, &[]);
    assert_eq!(c.image, Capability::No);
    assert!(c.reason.as_deref().unwrap().contains("codex update"), "{c:?}");
}

#[test]
fn a_missing_cli_is_an_answer_not_a_crash() {
    // `NVM_DIR` of the shell that runs the tests would lead the daemon to a real `codex`.
    let no_nvm = tempfile::tempdir().unwrap();
    let s = lab(&[("NVM_DIR", no_nvm.path().display().to_string())]);
    std::fs::remove_file(s.tmp.path().join("agents-bin/codex")).unwrap();
    std::fs::remove_file(s.tmp.path().join("agents-bin/agy")).unwrap();
    let all = capabilities(&s, &[]);
    assert_eq!(all.agents.len(), 3);
    let (codex, gemini) = (&all.agents[1], &all.agents[2]);
    if codex.cli_version.is_some() {
        // A real `codex` in a system folder (/opt/homebrew/bin, /usr/local/bin): not this test's case.
        return;
    }
    assert_eq!(codex.image, Capability::No);
    assert!(codex.reason.as_deref().unwrap().starts_with("Codex is not installed"), "{codex:?}");
    assert_eq!(gemini.image, Capability::No);
    assert!(gemini.reason.as_deref().unwrap().contains("`agy`) is not installed"), "{gemini:?}");
    assert_eq!(feature_calls(&s), 0);
    assert!(!s.home().join("cache/agents/codex-features.json").exists());
}

#[test]
fn an_answer_that_cannot_be_read_is_unknown_and_not_kept() {
    let list = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(list.path(), "{\"features\": {\"image_generation\": true}}\n").unwrap();
    let s = lab(&[("FAKE_FEATURES_CODEX", list.path().display().to_string())]);
    let c = codex(&s, &[]);
    assert_eq!((c.image, c.video, c.checked), (Capability::Unknown, Capability::No, CapabilitySource::Cli));
    assert!(c.reason.as_deref().unwrap().contains("printed nothing CraftCrew recognizes"), "{c:?}");
    assert!(!s.home().join("cache/agents/codex-features.json").exists());
    let text = s.ok(&["agents", "capabilities", "codex"]);
    assert!(text.contains("\n  Codex:       images ?  video ✗  `codex features list` printed nothing"), "{text}");
    // Asked again each time, so a fixed CLI shows on the next call.
    std::fs::write(list.path(), "image_generation  stable  true\n").unwrap();
    assert_eq!(codex(&s, &[]).image, Capability::Yes);

    // The command itself fails (a Codex from before `features`).
    let s = lab(&[("FAKE_FEATURES_CODEX", "fail".into())]);
    let c = codex(&s, &[]);
    assert_eq!(c.image, Capability::Unknown);
    assert!(c.reason.as_deref().unwrap().starts_with("`codex features list` failed"), "{c:?}");
    assert!(!s.home().join("cache/agents/codex-features.json").exists());
}

#[test]
fn the_feature_list_is_kept_a_day_and_per_version_but_the_sign_in_is_not() {
    let list = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(list.path(), "image_generation  stable  true\n").unwrap();
    let s = lab(&[("FAKE_FEATURES_CODEX", list.path().display().to_string())]);
    assert_eq!(codex(&s, &[]).image, Capability::Yes);
    assert_eq!(feature_calls(&s), 1);
    let file = s.home().join("cache/agents/codex-features.json");
    assert!(file.is_file());

    // Kept: the CLI's new answer (a list without the feature, as an older Codex gives) is not read…
    std::fs::write(list.path(), "hooks  stable  true\n").unwrap();
    assert_eq!(codex(&s, &[]).image, Capability::Yes);
    assert_eq!(feature_calls(&s), 1);
    // …until --refresh.
    assert_eq!(codex(&s, &["--refresh"]).image, Capability::No);
    assert_eq!(feature_calls(&s), 2);

    // Kept for another version of the CLI: asked again.
    std::fs::write(list.path(), "image_generation  stable  true\n").unwrap();
    let mut kept: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    kept["cli_version"] = "0.1.0".into();
    std::fs::write(&file, serde_json::to_vec(&kept).unwrap()).unwrap();
    assert_eq!(codex(&s, &[]).image, Capability::Yes);
    assert_eq!(feature_calls(&s), 3);

    // Older than a day: asked again.
    std::fs::write(list.path(), "hooks  stable  true\n").unwrap();
    let mut kept: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    kept["fetched_at"] = (kept["fetched_at"].as_i64().unwrap() - 25 * 3_600_000).into();
    std::fs::write(&file, serde_json::to_vec(&kept).unwrap()).unwrap();
    assert_eq!(codex(&s, &[]).image, Capability::No);
    assert_eq!(feature_calls(&s), 4);

    // Signing out shows at once, whatever is kept, and nothing more is asked of the feature list.
    std::fs::write(list.path(), "image_generation  stable  true\n").unwrap();
    assert_eq!(codex(&s, &["--refresh"]).image, Capability::Yes);
    s.set_fake_auth("none");
    let c = codex(&s, &[]);
    assert_eq!(c.image, Capability::No);
    assert!(c.reason.as_deref().unwrap().contains("codex login"), "{c:?}");
    assert_eq!(feature_calls(&s), 5);
}

#[test]
fn doctor_has_a_line_per_agent() {
    let s = lab(&[]);
    let text = s.ok(&["doctor"]);
    let block = text.split("\nWhat the agents can make (`craftcrew agents capabilities`)\n").nth(1).unwrap_or_else(|| panic!("{text}"));
    let lines: Vec<&str> = block.lines().take_while(|l| !l.is_empty()).collect();
    assert_eq!(lines.len(), 3, "{text}");
    assert!(lines[0].starts_with("  Claude Code: images ✗  video ✗  Claude Code has no image or video tool."), "{text}");
    assert!(lines[1].starts_with("  Codex:       images ✓  video ✗  Codex's built-in image_gen tool"), "{text}");
    assert!(lines[2].starts_with("  Gemini:      images ✗  video ✗  "), "{text}");
    assert!(block.contains("\n\nApps\n"), "{text}");

    let report: DoctorReport = serde_json::from_str(&s.ok(&["doctor", "--json"])).unwrap();
    assert_eq!(
        report.capabilities.iter().map(|c| (c.agent, c.image)).collect::<Vec<_>>(),
        [(AgentKind::Claude, Capability::No), (AgentKind::Codex, Capability::Yes), (AgentKind::Gemini, Capability::No)]
    );
    // Two doctors, one question to Codex: the second reads what was kept.
    assert_eq!(feature_calls(&s), 1);
}

#[test]
fn the_browser_named_by_the_variable_is_the_one_reported() {
    let dir = tempfile::tempdir().unwrap();
    let browser = dir.path().join("my-browser");
    std::fs::write(&browser, "").unwrap();
    let s = lab(&[("CRAFTCREW_BROWSER", browser.display().to_string())]);
    let all = capabilities(&s, &["claude"]);
    assert_eq!(all.agents.len(), 1);
    let chromium = all.render.iter().find(|t| t.name == "chromium").unwrap();
    assert_eq!(chromium.path.as_deref(), browser.to_str());
    assert!(chromium.note.contains("render_html"), "{chromium:?}");

    // Named but not there: no browser, whatever is installed on this computer.
    let s = lab(&[("CRAFTCREW_BROWSER", dir.path().join("gone").display().to_string())]);
    let all = capabilities(&s, &["claude"]);
    let chromium = all.render.iter().find(|t| t.name == "chromium").unwrap();
    assert_eq!(chromium.path, None);
    assert!(chromium.note.starts_with("No Chromium browser was found"), "{chromium:?}");
    let text = s.ok(&["agents", "capabilities"]);
    assert!(text.contains("\n  chromium:    ✗ not found\n"), "{text}");
}

/// FFmpeg in the list is the dependency registry's (`craftcrew deps`), found or not.
#[test]
fn ffmpeg_is_the_one_of_the_dependency_registry() {
    use craftcrew_testkit::fake_deps::{FfmpegBuild, fake_ffmpeg};
    // The sandbox looks nowhere for media programs: none.
    let s = lab(&[]);
    let all = capabilities(&s, &["claude"]);
    let ffmpeg = all.render.iter().find(|t| t.name == "ffmpeg").unwrap();
    assert_eq!(ffmpeg.path, None);
    assert!(ffmpeg.note.contains("`craftcrew deps` shows how to get it"), "{ffmpeg:?}");
    assert!(s.ok(&["agents", "capabilities"]).contains("\n  ffmpeg:      ✗ not found\n"));

    // The one the registry is pointed at: its path and version, as `craftcrew deps` has them.
    let dir = tempfile::tempdir().unwrap();
    let program = fake_ffmpeg(dir.path(), "9.1", FfmpegBuild::Full).unwrap();
    let s = lab(&[("CRAFTCREW_FFMPEG", program.display().to_string())]);
    let all = capabilities(&s, &["claude"]);
    let ffmpeg = all.render.iter().find(|t| t.name == "ffmpeg").unwrap();
    assert_eq!(ffmpeg.path.as_deref(), program.to_str());
    assert!(ffmpeg.note.starts_with("FFmpeg 9.1: ") && ffmpeg.note.contains("media_run"), "{ffmpeg:?}");
    let deps: Vec<craftcrew_proto::deps::DepStatus> = serde_json::from_str(&s.ok(&["deps", "check", "ffmpeg", "--json"])).unwrap();
    assert_eq!(deps[0].path.as_deref(), program.to_str());
}

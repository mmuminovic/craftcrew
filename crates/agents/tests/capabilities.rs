//! What each agent can make, against `fake-agent` as `codex` and `agy`: the image tool on, off,
//! with no CLI and with an answer that cannot be read. Only `--version`, the sign-in and
//! `features list` are asked.

use craftcrew_agents::capabilities::{CODEX_IMAGES_OFF_IN_SETTINGS, CODEX_NO_IMAGE_FEATURE, CODEX_NOT_INSTALLED, read_at};
use craftcrew_proto::AgentKind;
use craftcrew_proto::capabilities::{Capability, CapabilitySource};
use serde_json::Value;

fn env(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect()
}

#[test]
fn codex_with_the_image_tool_on() {
    let dir = craftcrew_testkit::fake_bin_dir().unwrap();
    let log = dir.path().join("calls.jsonl");
    let extra = env(&[("FAKE_AUTH", "subscription"), ("OPENAI_API_KEY", "sk-x"), ("FAKE_AGENT_LOG", log.to_str().unwrap())]);
    let c = read_at(AgentKind::Codex, Some(&dir.path().join("codex")), &extra);
    assert_eq!((c.image, c.video, c.checked), (Capability::Yes, Capability::No, CapabilitySource::Cli));
    assert!(c.how.as_deref().unwrap().contains("image_gen"), "{c:?}");
    assert_eq!(c.cli_version.as_deref(), Some(craftcrew_testkit::fake_agent::CODEX_VERSION));

    let calls: Vec<Value> = std::fs::read_to_string(&log).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    let asked: Vec<&Value> = calls.iter().map(|c| &c["args"]).collect();
    assert_eq!(asked.len(), 3, "--version, login status and features list: {asked:?}");
    assert_eq!(*asked[2], serde_json::json!(["-c", "forced_login_method=\"chatgpt\"", "features", "list"]));
    // No API key reaches the question.
    assert!(calls.iter().all(|c| c["api_vars"] == serde_json::json!([])), "{calls:?}");
}

#[test]
fn codex_with_the_image_tool_off_or_not_listed() {
    let dir = craftcrew_testkit::fake_bin_dir().unwrap();
    let codex = dir.path().join("codex");
    let c = read_at(AgentKind::Codex, Some(&codex), &env(&[("FAKE_AUTH", "subscription"), ("FAKE_FEATURES", "off")]));
    // Off in the settings: the tool is there, and the picture's run turns it on.
    assert_eq!((c.image, c.reason.as_deref(), c.checked), (Capability::Yes, None, CapabilitySource::Cli));
    assert!(c.how.as_deref().unwrap().contains(CODEX_IMAGES_OFF_IN_SETTINGS), "{c:?}");

    let list = dir.path().join("features.txt");
    std::fs::write(&list, "hooks  stable  true\n").unwrap();
    let c = read_at(AgentKind::Codex, Some(&codex), &env(&[("FAKE_AUTH", "subscription"), ("FAKE_FEATURES_CODEX", list.to_str().unwrap())]));
    assert_eq!((c.image, c.reason.as_deref()), (Capability::No, Some(CODEX_NO_IMAGE_FEATURE)));
}

#[test]
fn no_cli_and_no_sign_in() {
    let c = read_at(AgentKind::Codex, None, &[]);
    assert_eq!((c.image, c.video, c.reason.as_deref(), c.cli_version), (Capability::No, Capability::No, Some(CODEX_NOT_INSTALLED), None));
    let c = read_at(AgentKind::Gemini, None, &[]);
    assert_eq!(c.image, Capability::No);

    // Signed out (or on an API key, which Codex reports the same way): the feature is not asked.
    let dir = craftcrew_testkit::fake_bin_dir().unwrap();
    let log = dir.path().join("calls.jsonl");
    for auth in ["none", "api"] {
        let c = read_at(AgentKind::Codex, Some(&dir.path().join("codex")), &env(&[("FAKE_AUTH", auth), ("FAKE_AGENT_LOG", log.to_str().unwrap())]));
        assert_eq!(c.image, Capability::No, "{auth}");
        assert!(c.reason.as_deref().unwrap().contains("codex login"), "{c:?}");
    }
    assert!(!std::fs::read_to_string(&log).unwrap().contains("features"));
}

#[test]
fn an_answer_that_cannot_be_read_is_unknown() {
    let dir = craftcrew_testkit::fake_bin_dir().unwrap();
    let codex = dir.path().join("codex");
    let list = dir.path().join("features.txt");
    std::fs::write(&list, "{\"image_generation\": true}\n").unwrap();
    let c = read_at(AgentKind::Codex, Some(&codex), &env(&[("FAKE_AUTH", "subscription"), ("FAKE_FEATURES", list.to_str().unwrap())]));
    assert_eq!((c.image, c.video, c.how.as_deref()), (Capability::Unknown, Capability::No, None));
    assert!(c.reason.as_deref().unwrap().contains("printed nothing CraftCrew recognizes"), "{c:?}");

    let c = read_at(AgentKind::Codex, Some(&codex), &env(&[("FAKE_AUTH", "subscription"), ("FAKE_FEATURES", "fail")]));
    assert_eq!(c.image, Capability::Unknown);
    assert!(c.reason.as_deref().unwrap().starts_with("`codex features list` failed: error: unrecognized subcommand"), "{c:?}");
}

#[test]
fn gemini_is_assumed_from_its_sign_in_and_claude_has_none() {
    let dir = craftcrew_testkit::fake_bin_dir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let at = env(&[("HOME", home.path().to_str().unwrap())]);
    let c = read_at(AgentKind::Gemini, Some(&dir.path().join("agy")), &at);
    assert_eq!(c.image, Capability::No, "not signed in: {c:?}");
    std::fs::create_dir_all(home.path().join(".gemini/antigravity-cli")).unwrap();
    let c = read_at(AgentKind::Gemini, Some(&dir.path().join("agy")), &at);
    assert_eq!((c.image, c.video, c.checked), (Capability::Yes, Capability::No, CapabilitySource::Assumed));

    let c = read_at(AgentKind::Claude, Some(&dir.path().join("claude")), &env(&[("FAKE_AUTH", "subscription")]));
    assert_eq!((c.image, c.video, c.checked), (Capability::No, Capability::No, CapabilitySource::Known));
}

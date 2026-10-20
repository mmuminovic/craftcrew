//! Every agent output in `craftcrew-testkit/fixtures/limits` against its expected result.
// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use craftcrew_agents::limits::{LimitTracker, UNKNOWN_RESET_WAIT_MS, detect_limit_at};
use craftcrew_proto::{AgentEvent, AgentKind};
use jiff::tz::TimeZone;
use serde_json::Value;

struct Case {
    file: String,
    agent: AgentKind,
    limited: bool,
    resets_at_ms: Option<i64>,
    text: String,
}

fn cases() -> (i64, TimeZone, Vec<Case>) {
    let dir = craftcrew_testkit::limit_fixtures_dir();
    let manifest: Value = serde_json::from_str(&std::fs::read_to_string(dir.join("cases.json")).unwrap()).unwrap();
    let cases = manifest["cases"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            let file = c["file"].as_str().unwrap().to_owned();
            Case {
                text: std::fs::read_to_string(dir.join(&file)).unwrap(),
                file,
                agent: c["agent"].as_str().unwrap().parse().unwrap(),
                limited: c["limited"].as_bool().unwrap(),
                resets_at_ms: c["resets_at_ms"].as_i64(),
            }
        })
        .collect();
    (manifest["now_ms"].as_i64().unwrap(), TimeZone::get(manifest["local_tz"].as_str().unwrap()).unwrap(), cases)
}

#[test]
fn every_fixture_gives_its_expected_result() {
    let (now, tz, cases) = cases();
    // Every file in the folder is listed.
    let mut files: Vec<String> = std::fs::read_dir(craftcrew_testkit::limit_fixtures_dir())
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|f| f != "cases.json")
        .collect();
    files.sort();
    let mut listed: Vec<String> = cases.iter().map(|c| c.file.clone()).collect();
    listed.sort();
    assert_eq!(files, listed);

    for c in &cases {
        let found = detect_limit_at(c.agent, &c.text, now, &tz);
        assert_eq!(found.is_some(), c.limited, "{}: {found:?}", c.file);
        if let Some(limit) = found {
            assert_eq!(limit.agent, c.agent);
            assert_eq!(limit.resets_at_ms, c.resets_at_ms, "{} ({})", c.file, limit.pattern);
            assert_eq!(limit.event(), AgentEvent::LimitReached { resets_at_ms: c.resets_at_ms, raw: limit.raw.clone() });
            assert!(!limit.raw.is_empty() && c.text.contains(&limit.raw), "{}: raw is a line of the output", c.file);
        }
    }
}

#[test]
fn claude_with_a_known_reset_time() {
    let (now, tz, cases) = cases();
    let c = cases.iter().find(|c| c.file == "claude-epoch.jsonl").unwrap();
    let limit = detect_limit_at(AgentKind::Claude, &c.text, now, &tz).unwrap();
    // `Claude AI usage limit reached|1791817200`: 2026-10-12 15:00 UTC.
    assert_eq!(limit.event(), AgentEvent::LimitReached { resets_at_ms: Some(1_791_817_200_000), raw: c.text.lines().nth(1).unwrap().to_owned() });
}

#[test]
fn a_limited_agent_waits_and_the_other_goes_on() {
    let (now, tz, cases) = cases();
    for c in cases.iter().filter(|c| c.limited) {
        let tracker = LimitTracker::new();
        let limit = detect_limit_at(c.agent, &c.text, now, &tz).unwrap();
        let until = tracker.record_at(&limit, now);
        assert_eq!(until, c.resets_at_ms.unwrap_or(now + UNKNOWN_RESET_WAIT_MS), "{}", c.file);
        assert!(tracker.is_limited_at(c.agent, now) && tracker.is_limited_at(c.agent, until - 1), "{}", c.file);
        assert!(!tracker.is_limited_at(c.agent, until), "{}", c.file);
        let other = if c.agent == AgentKind::Claude { AgentKind::Codex } else { AgentKind::Claude };
        assert!(!tracker.is_limited_at(other, now), "{}", c.file);
        assert!(AgentKind::ALL.iter().filter(|a| **a != c.agent).all(|a| !tracker.is_limited_at(*a, now)), "{}", c.file);
    }
}

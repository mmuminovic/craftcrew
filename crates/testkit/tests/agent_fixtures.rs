//! The hand-written agent fixtures against what the real CLIs printed
//! (`fixtures/real/`, `cargo xtask record-fixtures`): every line of a kind the real output has
//! may only use fields the real one has, at the top and inside `message`, `item` and `usage`.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use craftcrew_proto::AgentKind;
use craftcrew_testkit::agent_fixture;
use serde_json::Value;

const NAMES: &[(AgentKind, &[&str])] = &[
    (AgentKind::Claude, &["success", "big-context", "mcp-tools", "max-turns", "limit", "write-file", "denied"]),
    (AgentKind::Codex, &["success", "mcp-tools", "error", "limit", "command", "file-change", "web-search"]),
    (AgentKind::Gemini, &["ok", "mcp-tools", "error", "limit", "signed-out", "write-file", "denied"]),
];

/// The fields of each `agy` stream-json event, from its headless docs; `finished_reason` is in the
/// one real output recorded (`signed-out`, agy 1.5.25), `denied_actions` is named by that
/// version's changelog (its items are not documented: `denied` follows the binary's own type).
const GEMINI_FIELDS: &[(&str, &[&str])] = &[
    ("event", &["event", "conversation_id", "init", "step_update", "result"]),
    ("init", &["cwd", "tools", "permission_mode", "model", "agent", "json_schema"]),
    (
        "step_update",
        &[
            "conversation_id",
            "step_index",
            "state",
            "step_type",
            "tool_name",
            "text_delta",
            "duration_seconds",
            "usage",
            "tool_info",
            "subagent_info",
        ],
    ),
    ("tool_info", &["name", "parameters", "output", "error"]),
    (
        "result",
        &[
            "conversation_id",
            "status",
            "response",
            "error",
            "duration_seconds",
            "num_turns",
            "usage",
            "structured_output",
            "json_schema",
            "finished_reason",
            "denied_actions",
        ],
    ),
    ("usage", &["input_tokens", "output_tokens", "thinking_tokens", "cache_read_tokens", "total_tokens"]),
];

fn lines(path: &PathBuf) -> Vec<Value> {
    std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .lines()
        .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("{}: {e}: {l}", path.display())))
        .collect()
}

/// What makes two lines the same kind: `type`, `subtype`, the item's type, the content's type.
fn kind(v: &Value) -> String {
    let s = |v: &Value| v.as_str().unwrap_or("").to_owned();
    format!("{}/{}/{}/{}", s(&v["type"]), s(&v["subtype"]), s(&v["item"]["type"]), s(&v["message"]["content"][0]["type"]))
}

fn keys(v: &Value) -> BTreeSet<String> {
    v.as_object().map(|m| m.keys().cloned().collect()).unwrap_or_default()
}

/// Fields of `hand` (at the top and in the nested objects) the real line `real` does not have.
fn invented(hand: &Value, real: &Value) -> Vec<String> {
    let mut out: Vec<String> = keys(hand).difference(&keys(real)).map(|k| k.to_owned()).collect();
    for nested in ["message", "item", "usage"] {
        let (h, r) = (&hand[nested], &real[nested]);
        if h.is_object() && r.is_object() {
            out.extend(keys(h).difference(&keys(r)).map(|k| format!("{nested}.{k}")));
        }
    }
    out
}

#[test]
fn every_fixture_is_there_and_is_jsonl() {
    for (agent, names) in NAMES {
        for name in *names {
            let all = lines(&agent_fixture(*agent, name));
            assert!(!all.is_empty(), "{agent}/{name}");
        }
    }
}

#[test]
fn the_fixtures_cover_the_events_the_adapters_read() {
    let kinds = |agent: AgentKind| -> BTreeSet<String> {
        NAMES
            .iter()
            .filter(|(a, _)| *a == agent)
            .flat_map(|(_, n)| n.iter())
            .flat_map(|n| lines(&agent_fixture(agent, n)))
            .map(|v| kind(&v))
            .collect()
    };
    let claude = kinds(AgentKind::Claude);
    for k in ["system/init//", "assistant///text", "assistant///tool_use", "user///tool_result", "result/success//", "result/error_max_turns//"] {
        assert!(claude.contains(k), "claude: {k} ({claude:?})");
    }
    let codex = kinds(AgentKind::Codex);
    for k in [
        "thread.started///",
        "turn.started///",
        "item.started//mcp_tool_call/",
        "item.completed//mcp_tool_call/",
        "item.completed//agent_message/",
        "item.completed//reasoning/",
        "item.started//command_execution/",
        "item.completed//command_execution/",
        "item.completed//file_change/",
        "item.completed//web_search/",
        "turn.completed///",
        "turn.failed///",
        "error///",
    ] {
        assert!(codex.contains(k), "codex: {k} ({codex:?})");
    }
}

/// The Gemini fixtures use only the fields and values `agy`'s docs list.
#[test]
fn gemini_fixtures_follow_the_documented_schema() {
    let allowed = |what: &str| GEMINI_FIELDS.iter().find(|(w, _)| *w == what).map(|(_, f)| *f).unwrap();
    let check = |v: &Value, what: &str, file: &str| {
        for k in keys(v) {
            assert!(allowed(what).contains(&k.as_str()), "gemini/{file}: {what}.{k} is not in the docs");
        }
    };
    let mut events = BTreeSet::new();
    for name in NAMES.iter().find(|(a, _)| *a == AgentKind::Gemini).unwrap().1 {
        for line in lines(&agent_fixture(AgentKind::Gemini, name)) {
            check(&line, "event", name);
            let event = line["event"].as_str().unwrap().to_owned();
            assert!(["init", "step_update", "result"].contains(&event.as_str()), "gemini/{name}: {event}");
            let body = &line[event.as_str()];
            check(body, &event, name);
            if event == "step_update" {
                assert!(["ACTIVE", "DONE"].contains(&body["state"].as_str().unwrap()), "gemini/{name}: {body}");
                let step_type = body["step_type"].as_str().unwrap();
                assert!(["user_input", "agent_response", "tool", "checkpoint"].contains(&step_type), "gemini/{name}: {step_type}");
                events.insert(format!("step_update/{step_type}/{}", body["state"].as_str().unwrap()));
                if body["tool_info"].is_object() {
                    check(&body["tool_info"], "tool_info", name);
                }
            } else {
                events.insert(event.clone());
            }
            if event == "result" {
                let status = body["status"].as_str().unwrap();
                assert!(
                    ["SUCCESS", "ERROR", "CANCELED", "INTERRUPTED", "INVALID", "WAITING", "RUNNING"].contains(&status),
                    "gemini/{name}: {status}"
                );
            }
            if body["usage"].is_object() {
                check(&body["usage"], "usage", name);
            }
        }
    }
    for k in
        ["init", "result", "step_update/agent_response/ACTIVE", "step_update/agent_response/DONE", "step_update/tool/ACTIVE", "step_update/tool/DONE"]
    {
        assert!(events.contains(k), "gemini: {k} ({events:?})");
    }
}

#[test]
fn fixtures_use_only_fields_the_real_output_has() {
    let real_dir = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/real"));
    // `agy` has no recorded output yet: its fixtures follow its docs (above).
    for (agent, names) in NAMES.iter().filter(|(a, _)| *a != AgentKind::Gemini) {
        let real: BTreeMap<String, Value> = lines(&real_dir.join(format!("{agent}.jsonl"))).into_iter().map(|v| (kind(&v), v)).collect();
        let mut compared = 0;
        for name in *names {
            for line in lines(&agent_fixture(*agent, name)) {
                let Some(real_line) = real.get(&kind(&line)) else { continue };
                compared += 1;
                let extra = invented(&line, real_line);
                assert!(extra.is_empty(), "{agent}/{name}: {} has fields the real output does not: {extra:?}", kind(&line));
            }
        }
        assert!(compared >= 4, "{agent}: only {compared} lines compared");
    }
}

#[test]
fn an_invented_field_is_caught() {
    let real = serde_json::json!({"type": "result", "usage": {"input_tokens": 1}, "message": {"id": "m"}});
    let hand = serde_json::json!({"type": "result", "cost": 1, "usage": {"input_tokens": 1, "tokens": 2}, "message": {"id": "m"}});
    assert_eq!(invented(&hand, &real), ["cost", "usage.tokens"]);
}

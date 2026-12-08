//! Codex and the user's own skills, plugins and MCP servers (`isolate_skills`, `isolate_mcp`): a
//! task turns them off by name for a new and for a continued run, sends none of it with the
//! settings off, and `doctor` says what stays out or is loaded. The daemon runs `fake-agent` as
//! `codex`; the "user's own" are files in the sandbox's home folder.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use common::{Sandbox, sandbox_with_apps};
use craftcrew_core::db::Db;
use craftcrew_core::repo::{TaskFilter, list_tasks};
use craftcrew_proto::CraftApp;
use craftcrew_testkit::make_fake_app_bundle;
use serde_json::Value;

/// VectorCraft installed; in the home folder two skills of the user's (one in each place Codex
/// looks), one of the CLI's own, and a `config.toml` with two MCP servers, the hub's name and
/// two plugins (one off). The daemon is started anew and records what each `codex` got.
fn lab() -> Sandbox {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    let home = s.tmp.path();
    for rel in [".agents/skills/ffmpeg-skill", ".codex/skills/my-notes", ".codex/skills/.system/imagegen"] {
        std::fs::create_dir_all(home.join(rel)).unwrap();
        std::fs::write(home.join(rel).join("SKILL.md"), "---\nname: x\ndescription: y\n---\n").unwrap();
    }
    std::fs::write(
        home.join(".codex/config.toml"),
        "model = \"gpt-6\"\n\n[mcp_servers.rea]\ncommand = \"rea\"\n\n[mcp_servers.node_repl]\ncommand = \"node\"\n\n[mcp_servers.craftcrew]\ncommand = \"old\"\n\n[plugins.\"ecc@ecc\"]\nenabled = true\n\n[plugins.\"off@market\"]\nenabled = false\n",
    )
    .unwrap();
    s.craftcrew(&["daemon", "--stop"]);
    let args = s.tmp.path().join("args.jsonl").display().to_string();
    let out = s.command(&["daemon"]).env("FAKE_ARGS_OUT", &args).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    s
}

/// The `-c` settings each run of the fake `codex` got, oldest first.
fn settings(s: &Sandbox) -> Vec<Vec<String>> {
    std::fs::read_to_string(s.tmp.path().join("args.jsonl"))
        .unwrap_or_default()
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .map(|run| {
            let argv: Vec<&str> = run["argv"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
            argv.windows(2).filter(|w| w[0] == "-c").map(|w| w[1].to_owned()).collect()
        })
        .collect()
}

fn last_task(s: &Sandbox) -> String {
    Db::open(s.home().join("craftcrew.db")).unwrap().with(|c| list_tasks(c, &TaskFilter::default())).unwrap().remove(0).id
}

#[test]
fn a_codex_task_leaves_out_the_users_own_and_says_so() {
    let s = lab();
    let home = s.tmp.path().display().to_string();
    let skills_off = format!(
        "skills.config=[{{path=\"{home}/.agents/skills/ffmpeg-skill/SKILL.md\",enabled=false}},{{path=\"{home}/.codex/skills/my-notes/SKILL.md\",enabled=false}}]"
    );
    let isolating = |run: &[String]| -> Vec<String> {
        run.iter()
            .filter(|c| {
                // `features.image_generation=false` is on every run whatever the isolation says
                // (pictures go through the hub's `generate_image`): not one of these.
                c.starts_with("features.plugins")
                    || c.starts_with("skills.")
                    || (c.starts_with("mcp_servers") && !c.starts_with("mcp_servers.craftcrew."))
            })
            .cloned()
            .collect()
    };
    let expected = [
        "mcp_servers.node_repl.enabled=false".to_owned(),
        "mcp_servers.rea.enabled=false".to_owned(),
        "features.plugins=false".to_owned(),
        skills_off,
    ];

    // A new run and its continuation: the same settings (they hold for one process only).
    s.ok(&["run", "Draw a fox logo", "--agent", "codex", "--apps", "vectorcraft"]);
    s.ok(&["continue", &last_task(&s), "Make it red"]);
    let runs = settings(&s);
    assert_eq!(runs.len(), 2);
    for (n, run) in runs.iter().enumerate() {
        assert_eq!(isolating(run), expected, "run {n}: {run:?}");
        assert!(run.iter().any(|c| c.starts_with("mcp_servers.craftcrew.command=")), "the hub itself is given: {run:?}");
        assert!(!run.iter().any(|c| c.contains(".system")), "the CLI's own skills stay: {run:?}");
    }

    // `doctor` names what stays out…
    let doctor = s.ok(&["doctor"]);
    assert!(
        doctor.contains("· Codex tasks leave out your own 2 skills and 1 plugin (ecc@ecc); with isolate_skills = false they would load them"),
        "{doctor}"
    );
    assert!(
        doctor.contains("· Codex tasks leave out your own 2 MCP servers (node_repl, rea); with isolate_mcp = false they would load them."),
        "{doctor}"
    );

    // …and with the settings off nothing of it is sent, and `doctor` warns.
    s.ok(&["config", "set", "isolate_skills", "false"]);
    s.ok(&["config", "set", "isolate_mcp", "false"]);
    s.ok(&["run", "Draw a wolf logo", "--agent", "codex", "--apps", "vectorcraft"]);
    let runs = settings(&s);
    assert_eq!(runs.len(), 3);
    assert!(isolating(&runs[2]).is_empty(), "{:?}", runs[2]);
    assert!(runs[2].iter().any(|c| c.starts_with("mcp_servers.craftcrew.command=")));
    let doctor = s.ok(&["doctor"]);
    assert!(doctor.contains("⚠ Codex tasks also load your own 2 skills and 1 plugin (ecc@ecc)"), "{doctor}");
    assert!(doctor.contains("⚠ Codex tasks also load your own 2 MCP servers (node_repl, rea) (isolate_mcp = false)."), "{doctor}");

    // Each switch on its own.
    s.ok(&["config", "set", "isolate_mcp", "true"]);
    s.ok(&["run", "Draw a bear logo", "--agent", "codex", "--apps", "vectorcraft"]);
    assert_eq!(isolating(&settings(&s)[3]), expected.get(..2).unwrap());
}

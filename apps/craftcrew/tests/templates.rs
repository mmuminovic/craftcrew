//! Prompt templates end to end: `templates.list` / `templates.get` (built-in and the user's), and
//! a message sent with one: the brief in the session folder (`work/templates/<id>.md`), the
//! user's words and a note on it in the prompt, the template's skills added to the session's;
//! and the same from the terminal.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::time::{Duration, Instant};

use common::{Sandbox, sandbox_with_apps};
use craftcrew_ipc::Client;
use craftcrew_proto::ipc::{SessionSent, TaskInfo, TemplateInfo};
use craftcrew_proto::{CraftApp, TaskState};
use craftcrew_testkit::make_fake_app_bundle;
use serde_json::{Value, json};

fn daemon(s: &Sandbox) -> Client {
    s.craftcrew(&["daemon", "--stop"]);
    let out = s.command(&["daemon"]).env("FAKE_ARGS_OUT", s.tmp.path().join("args.jsonl")).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    Client::connect(&s.socket()).unwrap().with_timeout(Duration::from_secs(60))
}

fn done(c: &Client, id: &str) -> TaskInfo {
    let started = Instant::now();
    loop {
        let t: TaskInfo = c.call("tasks.get", &json!({"id": id})).unwrap();
        if t.summary.state.is_terminal() {
            assert_eq!(t.summary.state, TaskState::Done, "{id}: {:?}", t.error);
            return t;
        }
        assert!(started.elapsed() < Duration::from_secs(30), "{id}: {:?}", t.summary.state);
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn a_message_is_shaped_into_a_template() {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    // The user's own template, and one that is not a template.
    let mine = s.home().join("templates");
    std::fs::create_dir_all(&mine).unwrap();
    std::fs::write(
        mine.join("menu-board.md"),
        "---\nname: Cafe menu board\ncategory: My templates\ndescription: Our A3 menu.\nskills: graphic-design, nope\n---\nA menu for {{CAFE}} with {{DISHES}}.\n",
    )
    .unwrap();
    std::fs::write(mine.join("broken.md"), "no frontmatter").unwrap();
    let c = daemon(&s);

    let list: Vec<TemplateInfo> = c.call("templates.list", &Value::Null).unwrap();
    assert!(list.iter().all(|t| t.body.is_none()), "the list leaves the briefs out");
    let own = list.iter().find(|t| t.id == "menu-board").unwrap();
    assert_eq!((own.category.as_str(), own.builtin, own.fields.clone()), ("My templates", false, vec!["CAFE".to_owned(), "DISHES".to_owned()]));
    assert!(!list.iter().any(|t| t.id == "broken"));
    let one: TemplateInfo = c.call("templates.get", &json!({"id": "menu-board"})).unwrap();
    assert_eq!(one.body.as_deref(), Some("A menu for {{CAFE}} with {{DISHES}}."));
    let unknown = c.call::<_, TemplateInfo>("templates.get", &json!({"id": "nope"})).unwrap_err();
    assert!(unknown.to_string().contains("no template \"nope\""), "{unknown}");
    let refused = c.call::<_, SessionSent>("sessions.send", &json!({"prompt": "x", "template": "nope"})).unwrap_err();
    assert!(refused.to_string().contains("no template"), "{refused}");

    // Sent with it: the message stays the user's own words (the chat, the journal and Retry show
    // those), the template stays with its task, the agent is told of the brief when it runs, and
    // the template's skills go with this message only.
    let sent: SessionSent = c
        .call(
            "sessions.send",
            &json!({"prompt": "Menu for Cafe Noor: burek, pita, kafa", "agent": "claude", "mode": "single", "skills": ["brand-kit"], "template": "menu-board"}),
        )
        .unwrap();
    assert_eq!(sent.session.title, "Menu for Cafe Noor: burek, pita, kafa");
    assert_eq!(sent.session.skills.as_deref(), Some(&["brand-kit".to_owned()][..]), "the session's own choice is not changed");
    assert!(sent.warnings.iter().any(|w| w.contains("\"nope\"")), "{:?}", sent.warnings);
    assert_eq!(sent.task.template.as_deref(), Some("menu-board"));
    let task = done(&c, &sent.task.id);
    assert_eq!(task.prompt, "Menu for Cafe Noor: burek, pita, kafa");
    let folder = std::path::Path::new(&sent.session.workdir);
    let brief = std::fs::read_to_string(folder.join("work/templates/menu-board.md")).unwrap();
    assert!(brief.starts_with("# Cafe menu board\n\n_Our A3 menu._\n\nA menu for {{CAFE}}"), "{brief}");
    let log = std::fs::read_to_string(s.tmp.path().join("args.jsonl")).unwrap();
    let run: Value = log
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .find(|r: &Value| r["stdin"].as_str().is_some_and(|x| x.starts_with("Menu for Cafe Noor")))
        .unwrap();
    let told = run["stdin"].as_str().unwrap();
    assert!(told.contains("CraftCrew's note on this message (not the user's words):"), "{told}");
    assert!(
        told.contains("- The user sent this message with the template \"Cafe menu board\": `work/templates/menu-board.md` in the session folder."),
        "{told}"
    );
    assert!(told.contains("fill every field") && told.contains("Never invent what can be checked in the real world"), "{told}");
    // The template's skill is in the folder for this message, beside the session's own.
    assert!(folder.join(".claude/skills/graphic-design/SKILL.md").is_file() && folder.join(".claude/skills/brand-kit/SKILL.md").is_file());

    // A built-in one, from the terminal.
    let listed = s.ok(&["templates", "list", "spec"]);
    assert!(listed.contains("Spec ad") && !listed.contains("My templates"), "{listed}");
    let first = list.iter().find(|t| t.builtin).unwrap();
    let shown = s.ok(&["templates", "show", &first.id]);
    assert!(shown.contains(&first.name) && shown.contains(&first.category), "{shown}");
    let out = s.ok(&["session", "send", "--id", &sent.session.id, "--template", &first.id, "--detach", "A spot for our perfume"]);
    assert!(out.contains("message 2"), "{out}");
    let info: craftcrew_proto::ipc::SessionInfo = c.call("sessions.get", &json!({"id": sent.session.id})).unwrap();
    let last = info.messages.last().unwrap();
    assert_eq!((last.task.prompt.as_str(), last.task.summary.template.as_deref()), ("A spot for our perfume", Some(first.id.as_str())));
    assert_eq!(info.summary.skills.as_deref(), Some(&["brand-kit".to_owned()][..]), "still the session's own choice");
    // The user's files that are not templates are named, with why.
    let problems: Vec<String> = c.call("templates.problems", &Value::Null).unwrap();
    assert!(problems.len() == 1 && problems[0].contains("broken.md"), "{problems:?}");
}

#[test]
fn a_sessions_choices_stay_until_a_message_changes_them() {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    make_fake_app_bundle(&dir, CraftApp::PhotoCraft, "0.7.0").unwrap();
    let mine = s.home().join("templates");
    std::fs::create_dir_all(&mine).unwrap();
    std::fs::write(
        mine.join("menu-board.md"),
        "---\nname: Cafe menu board\ncategory: My templates\ndescription: Our A3 menu.\n---\nA menu for {{CAFE}}.\n",
    )
    .unwrap();
    let c = daemon(&s);
    let told = |prompt: &str| -> String {
        let log = std::fs::read_to_string(s.tmp.path().join("args.jsonl")).unwrap();
        log.lines()
            .map(|l| serde_json::from_str::<Value>(l).unwrap())
            .filter_map(|r| r["stdin"].as_str().map(str::to_owned))
            .rfind(|x| x.starts_with(prompt))
            .unwrap_or_else(|| panic!("no run of {prompt}"))
    };

    // The first message chooses: an app, a permission, a template.
    let first: SessionSent = c
        .call(
            "sessions.send",
            &json!({"prompt": "Menu for this week", "agent": "claude", "mode": "single", "apps": ["vectorcraft"], "permission": "auto",
                "template": "menu-board"}),
        )
        .unwrap();
    let id = first.session.id.clone();
    done(&c, &first.task.id);
    let settings = &first.session.settings;
    assert_eq!(
        (settings.apps.clone(), settings.permission, settings.template.as_deref()),
        (Some(vec![CraftApp::VectorCraft]), Some(craftcrew_proto::PermissionMode::Auto), Some("menu-board"))
    );
    assert!(told("Menu for this week").contains("The user sent this message with the template \"Cafe menu board\""));

    // The next one names nothing: it goes with the same choices, and the agent is told it goes on
    // with the template's work rather than starting it over.
    let second: SessionSent = c.call("sessions.send", &json!({"id": id, "prompt": "Make the prices bigger"})).unwrap();
    assert_eq!(
        (second.task.apps.clone(), second.task.permission, second.task.template.as_deref()),
        (vec![CraftApp::VectorCraft], craftcrew_proto::PermissionMode::Auto, Some("menu-board"))
    );
    done(&c, &second.task.id);
    let note = told("Make the prices bigger");
    assert!(note.contains("chosen with an earlier message") && note.contains("do not start the brief over"), "{note}");

    // Talk: this message and the next go without the template and change nothing; the template
    // waits for the next work message.
    let talk: SessionSent = c.call("sessions.send", &json!({"id": id, "prompt": "Which font is that?", "talk": true})).unwrap();
    assert_eq!(
        (talk.task.template.as_deref(), talk.task.permission, talk.task.intent.as_deref()),
        (None, craftcrew_proto::PermissionMode::Read, Some("talk"))
    );
    done(&c, &talk.task.id);
    let still: SessionSent = c.call("sessions.send", &json!({"id": id, "prompt": "And the size?"})).unwrap();
    assert_eq!(still.task.intent.as_deref(), Some("talk"), "talk stays until the session works again");
    done(&c, &still.task.id);
    let work: SessionSent = c.call("sessions.send", &json!({"id": id, "prompt": "Use it in the header", "talk": false})).unwrap();
    assert_eq!((work.task.intent.as_deref(), work.task.template.as_deref()), (None, Some("menu-board")));
    done(&c, &work.task.id);

    // Changed in a message: from that message on. The template off, other apps, the default
    // permission; then nothing named keeps those.
    let changed: SessionSent = c
        .call("sessions.send", &json!({"id": id, "prompt": "A photo for it", "apps": ["photocraft"], "template": "", "permission": "default"}))
        .unwrap();
    assert_eq!((changed.task.apps.clone(), changed.task.template.as_deref()), (vec![CraftApp::PhotoCraft], None));
    done(&c, &changed.task.id);
    let after: SessionSent = c.call("sessions.send", &json!({"id": id, "prompt": "Brighter"})).unwrap();
    assert_eq!((after.task.apps.clone(), after.task.template.as_deref()), (vec![CraftApp::PhotoCraft], None));
    assert_eq!((after.session.settings.permission, after.session.settings.template.as_deref()), (None, None));
    done(&c, &after.task.id);
    // The terminal goes the same way: `--no-template` and `--work` change, the rest stays.
    let out = s.ok(&["session", "send", "--id", &id, "--template", "menu-board", "--detach", "Back to the menu"]);
    assert!(out.contains("message"), "{out}");
    let info: craftcrew_proto::ipc::SessionInfo = c.call("sessions.get", &json!({"id": id})).unwrap();
    let last = info.messages.last().unwrap();
    assert_eq!((last.task.summary.apps.clone(), last.task.summary.template.as_deref()), (vec![CraftApp::PhotoCraft], Some("menu-board")));
    assert_eq!(info.summary.settings.template.as_deref(), Some("menu-board"));
}

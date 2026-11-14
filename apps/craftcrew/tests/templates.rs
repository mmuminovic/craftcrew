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
    let out = s.command(&["daemon"]).output().unwrap();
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

    // Sent with it: the session keeps the user's words as its title, the agent gets the note and
    // the brief in the folder, and the session's chosen skills get the template's.
    let sent: SessionSent = c
        .call(
            "sessions.send",
            &json!({"prompt": "Menu for Cafe Noor: burek, pita, kafa", "agent": "claude", "mode": "single", "skills": ["brand-kit"], "template": "menu-board"}),
        )
        .unwrap();
    assert_eq!(sent.session.title, "Menu for Cafe Noor: burek, pita, kafa");
    assert_eq!(sent.session.skills.as_deref(), Some(&["brand-kit".to_owned(), "graphic-design".to_owned()][..]));
    assert!(sent.warnings.iter().any(|w| w.contains("\"nope\"")), "{:?}", sent.warnings);
    let task = done(&c, &sent.task.id);
    assert!(
        task.prompt.starts_with("Menu for Cafe Noor: burek, pita, kafa\n\n---\nTemplate: Cafe menu board (`work/templates/menu-board.md`"),
        "{}",
        task.prompt
    );
    let brief = std::fs::read_to_string(std::path::Path::new(&sent.session.workdir).join("work/templates/menu-board.md")).unwrap();
    assert!(brief.starts_with("# Cafe menu board\n\n_Our A3 menu._\n\nA menu for {{CAFE}}"), "{brief}");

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
    assert!(last.task.prompt.contains(&format!("Template: {} (`work/templates/{}.md`", first.name, first.id)), "{}", last.task.prompt);
    let skills = info.summary.skills.unwrap();
    assert!(first.skills.iter().all(|k| skills.contains(k)), "{skills:?} has {:?}", first.skills);
}

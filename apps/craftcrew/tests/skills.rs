//! Skills end to end: before the agent starts they are copied to the session's folder, with
//! CraftCrew's marker (`.claude/skills/<name>/` for Claude, which may use them: `Skill` among its
//! allowed tools; `.agents/skills/<name>/` for Codex, which lists them itself and is only told
//! where they are); the user's own skills come too, a disabled one does not, and a skill the user
//! put in the folder stays.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::time::{Duration, Instant};

use common::{Sandbox, sandbox_with_apps};
use craftcrew_ipc::Client;
use craftcrew_proto::ipc::{SessionSent, SkillInfo, TaskInfo};
use craftcrew_proto::{CraftApp, TaskState};
use craftcrew_testkit::make_fake_app_bundle;
use serde_json::{Value, json};

fn daemon(s: &Sandbox, env: &[(&str, String)]) -> Client {
    s.craftcrew(&["daemon", "--stop"]);
    let out = s.command(&["daemon"]).envs(env.iter().map(|(k, v)| (*k, v.as_str()))).output().unwrap();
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

fn runs(s: &Sandbox) -> Vec<Value> {
    let log = std::fs::read_to_string(s.tmp.path().join("args.jsonl")).unwrap_or_default();
    log.lines().map(|l| serde_json::from_str(l).unwrap()).collect()
}

fn allowed_tools(argv: &Value) -> Vec<String> {
    let argv: Vec<&str> = argv.as_array().unwrap().iter().filter_map(Value::as_str).collect();
    argv.iter().skip_while(|a| **a != "--allowedTools").skip(1).map(|a| (*a).to_owned()).collect()
}

#[test]
fn skills_reach_the_session_folder_and_both_agents() {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    // The user's own skill, beside the built-in ones.
    let mine = s.home().join("skills/poster-rules");
    std::fs::create_dir_all(&mine).unwrap();
    std::fs::write(mine.join("SKILL.md"), "---\nname: poster-rules\ndescription: Our poster rules. Use it for posters.\n---\n# Rules\n").unwrap();
    let args = ("FAKE_ARGS_OUT", s.tmp.path().join("args.jsonl").display().to_string());
    let c = daemon(&s, &[args]);

    let list: Vec<SkillInfo> = c.call("skills.list", &Value::Null).unwrap();
    let names: Vec<&str> = list.iter().map(|x| x.name.as_str()).collect();
    assert!(names.contains(&"craftcrew-basics") && names.contains(&"poster-rules"), "{names:?}");
    assert!(list.iter().all(|x| x.enabled));
    assert!(list.iter().any(|x| x.name == "poster-rules" && !x.builtin));

    // Claude: the skills are in the folder it works in, and it may use them.
    let sent: SessionSent = c.call("sessions.send", &json!({"prompt": "A poster", "agent": "claude", "apps": ["vectorcraft"]})).unwrap();
    done(&c, &sent.task.id);
    let folder = s.workspace().join("sessions").join(&sent.session.id);
    let skills = folder.join(".claude/skills");
    assert!(skills.join("craftcrew-basics/SKILL.md").is_file());
    assert!(skills.join("craftcrew-basics/.craftcrew-managed").is_file());
    assert!(skills.join("poster-rules/SKILL.md").is_file());
    let claude = runs(&s).into_iter().find(|r| r["stdin"].as_str().is_some_and(|x| x.contains("A poster\n\n---\nCraftCrew's note"))).unwrap();
    assert!(allowed_tools(&claude["argv"]).contains(&"Skill".to_owned()), "{claude}");
    // What the task shows of its folder leaves the skills out.
    let shown = s.ok(&["show", &sent.task.id]);
    assert!(!shown.contains(".claude") && !shown.contains("SKILL.md"), "{shown}");

    // The user's own skill in the folder stays; a disabled one of ours goes.
    std::fs::create_dir_all(skills.join("by-hand")).unwrap();
    std::fs::write(skills.join("by-hand/SKILL.md"), "---\nname: by-hand\ndescription: d\n---\n").unwrap();
    s.ok(&["config", "set", "skills.disabled", "craftcrew-basics"]);
    let list: Vec<SkillInfo> = c.call("skills.list", &Value::Null).unwrap();
    assert!(list.iter().any(|x| x.name == "craftcrew-basics" && !x.enabled));

    // Codex, in the same session: the skills are in the folder it lists by itself (`.agents/skills`),
    // and its instructions say where, in one line, without a list of them. What the user keeps
    // there is theirs, also under the name of a skill of ours.
    let native = folder.join(".agents/skills");
    for (name, text) in [("by-hand", "---\nname: by-hand\ndescription: d\n---\n"), ("typography", "the user's own typography")] {
        std::fs::create_dir_all(native.join(name)).unwrap();
        std::fs::write(native.join(name).join("SKILL.md"), text).unwrap();
    }
    let next: SessionSent =
        c.call("sessions.send", &json!({"id": sent.session.id, "prompt": "Now in Codex", "agent": "codex", "apps": ["vectorcraft"]})).unwrap();
    done(&c, &next.task.id);
    assert!(native.join("poster-rules/SKILL.md").is_file() && native.join("poster-rules/.craftcrew-managed").is_file());
    assert!(native.join("graphic-design/.craftcrew-managed").is_file());
    assert!(!native.join("craftcrew-basics").exists(), "disabled");
    assert_eq!(std::fs::read_to_string(native.join("typography/SKILL.md")).unwrap(), "the user's own typography");
    assert!(native.join("by-hand/SKILL.md").is_file() && !native.join("by-hand/.craftcrew-managed").exists());
    assert!(!native.join("typography/.craftcrew-managed").exists() && !native.join("typography/reference.md").exists());
    // Claude's folder is as its last task left it, with the user's own skill.
    assert!(skills.join("poster-rules/SKILL.md").is_file() && skills.join("by-hand/SKILL.md").is_file());
    let codex = runs(&s).into_iter().find(|r| r["stdin"].as_str().is_some_and(|x| x.contains("Now in Codex\n\n---\nCraftCrew's note"))).unwrap();
    let stdin = codex["stdin"].as_str().unwrap();
    let section = stdin.split("\n## Skills\n").nth(1).unwrap_or_else(|| panic!("{stdin}"));
    let section = section.split("\n## ").next().unwrap().split("\n---\n").next().unwrap().trim();
    assert_eq!(section.lines().count(), 1, "one line, no list: {section}");
    assert!(section.contains(&format!("`{}`", native.display())), "{section}");
    assert!(!stdin.contains("Our poster rules") && !stdin.contains("poster-rules/SKILL.md") && !stdin.contains("`graphic-design` —"), "{stdin}");
    // Nothing is left where the copies were put together, and the task's file list leaves it all out.
    assert_eq!(std::fs::read_dir(folder.join(".agents/.craftcrew-skills-staging")).map(|d| d.count()).unwrap_or(0), 0);
    let shown = s.ok(&["show", &next.task.id]);
    assert!(!shown.contains(".agents") && !shown.contains("SKILL.md"), "{shown}");
}

#[test]
fn a_session_chooses_its_skills() {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    let mine = s.home().join("skills/poster-rules");
    std::fs::create_dir_all(&mine).unwrap();
    std::fs::write(mine.join("SKILL.md"), "---\nname: poster-rules\ndescription: Our poster rules.\n---\n").unwrap();
    let c = daemon(&s, &[]);

    // Chosen with the first message: only that one in the folder.
    let unknown = c.call::<_, SessionSent>("sessions.send", &json!({"prompt": "x", "skills": ["nope"]})).unwrap_err();
    let why = unknown.to_string();
    assert!(why.contains("no skill \"nope\"; there are: ") && why.contains("craftcrew-basics") && why.contains("poster-rules"), "{why}");
    let sent: SessionSent =
        c.call("sessions.send", &json!({"prompt": "A poster", "agent": "claude", "skills": ["poster-rules"], "mode": "single"})).unwrap();
    assert_eq!(sent.session.skills.as_deref(), Some(&["poster-rules".to_owned()][..]));
    done(&c, &sent.task.id);
    let skills = s.workspace().join("sessions").join(&sent.session.id).join(".claude/skills");
    assert!(skills.join("poster-rules/SKILL.md").is_file() && !skills.join("craftcrew-basics").exists());

    // Changed: from the next message on. A disabled skill can still be chosen for a session.
    s.ok(&["config", "set", "skills.disabled", "craftcrew-basics"]);
    let changed: craftcrew_proto::ipc::SessionSummary =
        c.call("sessions.set_skills", &json!({"id": sent.session.id, "skills": ["craftcrew-basics"]})).unwrap();
    assert_eq!(changed.skills.as_deref(), Some(&["craftcrew-basics".to_owned()][..]));
    let next: SessionSent = c.call("sessions.send", &json!({"id": sent.session.id, "prompt": "Bigger", "agent": "claude"})).unwrap();
    done(&c, &next.task.id);
    assert!(skills.join("craftcrew-basics/SKILL.md").is_file() && !skills.join("poster-rules").exists());

    // Back to the defaults (here: all but the disabled one).
    let back: craftcrew_proto::ipc::SessionSummary = c.call("sessions.set_skills", &json!({"id": sent.session.id, "skills": null})).unwrap();
    assert_eq!(back.skills, None);
    let third: SessionSent = c.call("sessions.send", &json!({"id": sent.session.id, "prompt": "Again", "agent": "claude"})).unwrap();
    done(&c, &third.task.id);
    assert!(skills.join("poster-rules/SKILL.md").is_file() && !skills.join("craftcrew-basics").exists());

    // From the terminal.
    let list = s.ok(&["skills", "list"]);
    assert!(list.contains("off  craftcrew-basics") && list.contains("on   poster-rules           yours"), "{list}");
    let out = s.ok(&["session", "send", "--id", &sent.session.id, "--skills", "none", "--detach", "No skills now"]);
    assert!(out.contains("message 4"), "{out}");
    let info: craftcrew_proto::ipc::SessionInfo = c.call("sessions.get", &json!({"id": sent.session.id})).unwrap();
    assert_eq!(info.summary.skills, Some(vec![]));
}

#[test]
fn a_visual_skill_brings_typography() {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    let c = daemon(&s, &[("FAKE_ARGS_OUT", s.tmp.path().join("args.jsonl").display().to_string())]);

    // Chosen: promo-video only; typography comes along, for Claude in its folder.
    let sent: SessionSent =
        c.call("sessions.send", &json!({"prompt": "A promo", "agent": "claude", "skills": ["promo-video"], "mode": "single"})).unwrap();
    done(&c, &sent.task.id);
    let skills = s.workspace().join("sessions").join(&sent.session.id).join(".claude/skills");
    assert!(skills.join("promo-video/SKILL.md").is_file() && skills.join("typography/reference.md").is_file());
    assert_eq!(sent.session.skills.as_deref(), Some(&["promo-video".to_owned()][..]), "the session's choice stays as chosen");

    // And for Codex in its folder.
    let next: SessionSent =
        c.call("sessions.send", &json!({"id": sent.session.id, "prompt": "Shorter, in Codex", "agent": "codex", "apps": ["vectorcraft"]})).unwrap();
    done(&c, &next.task.id);
    let native = s.workspace().join("sessions").join(&sent.session.id).join(".agents/skills");
    assert!(native.join("promo-video/SKILL.md").is_file() && native.join("typography/reference.md").is_file());
    let codex = runs(&s).into_iter().find(|r| r["stdin"].as_str().is_some_and(|x| x.contains("Shorter, in Codex\n\n---\nCraftCrew's note"))).unwrap();
    let stdin = codex["stdin"].as_str().unwrap();
    assert!(stdin.contains("5 how-tos for common jobs are in") && !stdin.contains("`typography` — "), "{stdin}");
    // What promo-video names most, of the ones the task's apps can use.
    let mut given: Vec<String> = std::fs::read_dir(&native).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    given.sort();
    assert_eq!(given, ["NOTICE.md", "ad-creative", "graphic-design", "promo-video", "social-formats", "typography"]);

    // Turned off by the user: not added.
    s.ok(&["config", "set", "skills.disabled", "typography"]);
    let third: SessionSent = c.call("sessions.send", &json!({"id": sent.session.id, "prompt": "Again", "agent": "claude"})).unwrap();
    done(&c, &third.task.id);
    assert!(skills.join("promo-video/SKILL.md").is_file() && !skills.join("typography").exists());
}

/// A folder of `~/.craftcrew/skills` that is no skill is named with why (`skills.problems`, and
/// under `craftcrew skills list`); a description folded over several lines is a skill like any other.
#[test]
fn a_folder_that_is_no_skill_is_named_with_the_reason() {
    let (s, _, _) = sandbox_with_apps();
    let skills = s.home().join("skills");
    let write = |name: &str, text: &str| {
        std::fs::create_dir_all(skills.join(name)).unwrap();
        std::fs::write(skills.join(name).join("SKILL.md"), text).unwrap();
    };
    write("folded", "---\nname: folded\ndescription: >-\n  Our poster rules.\n  Use it for posters.\n---\n# Rules\n");
    write("broken", "---\nname: broken\n---\n# No description\n");
    write("renamed", "---\nname: other-name\ndescription: d\n---\n");
    let c = daemon(&s, &[]);

    let list: Vec<SkillInfo> = c.call("skills.list", &Value::Null).unwrap();
    let folded = list.iter().find(|x| x.name == "folded").unwrap();
    assert_eq!(folded.description, "Our poster rules. Use it for posters.");
    assert!(!list.iter().any(|x| x.name == "broken" || x.name == "renamed" || x.name == "other-name"));

    let problems: Vec<String> = c.call("skills.problems", &Value::Null).unwrap();
    assert_eq!(problems.len(), 2, "{problems:?}");
    let broken = skills.join("broken").display().to_string();
    assert!(problems.iter().any(|p| p.starts_with(&broken) && p.ends_with("the frontmatter has no description")), "{problems:?}");
    assert!(problems.iter().any(|p| p.contains("its name is \"other-name\", but the folder is \"renamed\"")), "{problems:?}");

    // From the terminal: the list on stdout, what was left out on stderr.
    let out = s.craftcrew(&["skills", "list"]);
    assert!(out.status.success(), "{out:?}");
    let (stdout, stderr) = (String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    let listed = |name: &str| stdout.lines().any(|l| l.split_whitespace().nth(1) == Some(name));
    assert!(listed("folded") && !listed("broken") && !listed("renamed"), "{stdout}");
    assert!(stderr.contains("not a skill: ") && stderr.contains("broken") && stderr.contains("the frontmatter has no description"), "{stderr}");
    assert!(stderr.contains("renamed"), "{stderr}");
}

/// With no choice of the session a task gets the skills of its apps, not all of them: a
/// FilmCraft task fewer than 12, `craftcrew-basics` among them, none for another app; the task
/// of another app in the same session then leaves its own.
#[test]
fn a_task_gets_the_skills_of_its_apps_by_default() {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::FilmCraft, "0.9.0").unwrap();
    make_fake_app_bundle(&dir, CraftApp::CADCraft, "0.9.0").unwrap();
    let c = daemon(&s, &[("FAKE_ARGS_OUT", s.tmp.path().join("args.jsonl").display().to_string())]);
    let all: Vec<SkillInfo> = c.call("skills.list", &Value::Null).unwrap();
    assert!(all.len() > 30 && all.iter().all(|x| x.enabled), "every one is on, and still not every one is given");

    let sent: SessionSent =
        c.call("sessions.send", &json!({"prompt": "Cut a 15 second reel from these clips", "agent": "claude", "apps": ["filmcraft"]})).unwrap();
    done(&c, &sent.task.id);
    let folder = s.workspace().join("sessions").join(&sent.session.id).join(".claude/skills");
    let given = |folder: &std::path::Path| -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(folder)
            .unwrap()
            .map(|e| e.unwrap())
            .filter(|e| e.path().join("SKILL.md").is_file())
            .map(|e| e.file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    };
    let film = given(&folder);
    assert!(film.len() < 12, "{film:?}");
    for name in ["craftcrew-basics", "promo-video", "broll-cutaways", "typography"] {
        assert!(film.contains(&name.to_owned()), "{name}: {film:?}");
    }
    assert!(!film.iter().any(|n| ["ui-screens", "technical-drawing", "pitch-deck", "music-for-video"].contains(&n.as_str())), "{film:?}");
    let total: usize = all.iter().filter(|x| film.contains(&x.name)).map(|x| x.description.chars().count()).sum();
    assert!(total < 6_000, "{total} characters of descriptions");
    // The licences once in the folder, and next to each skill that has them.
    assert!(folder.join("NOTICE.md").is_file() && folder.join("promo-video/NOTICE.md").is_file());

    // The next message, for another app: its own skills, and the first one's are gone.
    let next: SessionSent =
        c.call("sessions.send", &json!({"id": sent.session.id, "prompt": "A floor plan of the shop", "apps": ["cadcraft"]})).unwrap();
    done(&c, &next.task.id);
    let plan = given(&folder);
    assert!(plan.len() < 12 && ["craftcrew-basics", "technical-drawing", "typography"].iter().all(|n| plan.contains(&(*n).to_owned())), "{plan:?}");
    assert!(!plan.iter().any(|n| ["promo-video", "broll-cutaways", "ugc-video", "voice-over"].contains(&n.as_str())), "{plan:?}");
}

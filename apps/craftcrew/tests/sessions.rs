//! Sessions end to end: every message of a session works in its one folder and resumes the agent's
//! session of the message before; another session is independent; the next message waits for the
//! last one; deleting a session keeps its files; every message is written in the session's journal
//! (`crew.md`), which an agent that does not remember it is given.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::path::Path;
use std::time::{Duration, Instant};

use common::{Sandbox, sandbox_with_apps};
use craftcrew_ipc::Client;
use craftcrew_proto::ending::EndReason;
use craftcrew_proto::ipc::{MessageAnswer, Push, SessionInfo, SessionSent, SessionSummary, TaskInfo, TaskSummary};
use craftcrew_proto::progress::MessageProgress;
use craftcrew_proto::results::{FileKind, FileRole, SessionResults};
use craftcrew_proto::{AgentKind, CraftApp, PermissionMode, TaskState};
use craftcrew_testkit::{agent_fixture, make_fake_app_bundle};
use serde_json::{Value, json};

/// The session id in Claude's `success.jsonl`.
const CLAUDE_SESSION: &str = "5f0c2a8e-1b7d-4e39-9a64-2c8d1e7f3b90";

fn daemon(s: &Sandbox, env: &[(&str, String)]) -> Client {
    s.craftcrew(&["daemon", "--stop"]);
    let out = s.command(&["daemon"]).envs(env.iter().map(|(k, v)| (*k, v.as_str()))).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    Client::connect(&s.socket()).unwrap().with_timeout(Duration::from_secs(60))
}

fn send(c: &Client, params: Value) -> SessionSent {
    c.call("sessions.send", &params).unwrap()
}

/// Waits until the task is in a state `until` accepts.
fn wait(c: &Client, id: &str, until: impl Fn(TaskState) -> bool) -> TaskInfo {
    let started = Instant::now();
    loop {
        let t: TaskInfo = c.call("tasks.get", &json!({"id": id})).unwrap();
        if until(t.summary.state) {
            return t;
        }
        assert!(started.elapsed() < Duration::from_secs(30), "{id}: {:?}", t.summary.state);
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn ended(c: &Client, id: &str) -> TaskInfo {
    wait(c, id, TaskState::is_terminal)
}

fn done(c: &Client, id: &str) -> TaskInfo {
    let t = ended(c, id);
    assert_eq!(t.summary.state, TaskState::Done, "{id}: {:?}", t.error);
    t
}

fn runs(s: &Sandbox) -> Vec<Value> {
    let log = std::fs::read_to_string(s.tmp.path().join("args.jsonl")).unwrap_or_default();
    log.lines().map(|l| serde_json::from_str(l).unwrap()).collect()
}

fn after(argv: &Value, flag: &str) -> Option<String> {
    let argv = argv.as_array()?;
    let i = argv.iter().position(|a| a == flag)?;
    argv.get(i + 1)?.as_str().map(str::to_owned)
}

/// What an agent got on stdin is the user's `prompt`: alone or after the instructions (a new
/// conversation of Codex), or with CraftCrew's note under it (a resumed conversation).
fn asks(stdin: &str, prompt: &str) -> bool {
    stdin.ends_with(prompt) || stdin.contains(&format!("{prompt}\n\n---\nCraftCrew's note on this message"))
}

fn same(a: &str, b: &Path) -> bool {
    Path::new(a).canonicalize().unwrap() == b.canonicalize().unwrap()
}

#[test]
fn a_session_goes_on_in_one_folder_and_another_is_independent() {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    make_fake_app_bundle(&dir, CraftApp::PhotoCraft, "0.7.0").unwrap();
    let args = ("FAKE_ARGS_OUT", s.tmp.path().join("args.jsonl").display().to_string());
    let c = daemon(&s, &[args, ("FAKE_DELAY_MS", "100".into())]);

    // The first message makes the session, named after it, with its own folder.
    let first = send(&c, json!({"prompt": "Draw a logo\nwith a fox", "agent": "claude", "mode": "single"}));
    assert_eq!(first.session.title, "Draw a logo");
    let folder = s.workspace().join("sessions").join(&first.session.id);
    assert!(same(&first.session.workdir, &folder));
    assert_eq!(first.task.session.as_deref(), Some(first.session.id.as_str()));
    // No app chosen: it may use every installed app (and starts none by itself).
    assert_eq!(first.task.apps, [CraftApp::VectorCraft, CraftApp::PhotoCraft]);
    // One message at a time.
    let busy = c.call::<_, SessionSent>("sessions.send", &json!({"id": first.session.id, "prompt": "Too soon"})).unwrap_err();
    assert!(busy.to_string().contains("still working on the previous message"), "{busy}");
    let t1 = done(&c, &first.task.id);
    assert!(same(&t1.workdir, &folder));

    // The next message resumes the agent's session, in the same folder.
    let second = send(&c, json!({"id": first.session.id, "prompt": "Make it red", "apps": ["vectorcraft"], "agent": "claude"}));
    assert_eq!(second.session.id, first.session.id);
    assert_eq!(second.session.message_count, 2);
    let t2 = done(&c, &second.task.id);
    assert!(same(&t2.workdir, &folder));
    assert_eq!(t2.parent.as_deref(), Some(first.task.id.as_str()));

    // Another session knows nothing of the first.
    let other = send(&c, json!({"prompt": "A poster", "agent": "claude", "mode": "single"}));
    assert_ne!(other.session.id, first.session.id);
    done(&c, &other.task.id);

    // The same session with the other agent: a new agent session, told what was said before.
    let third = send(&c, json!({"id": first.session.id, "prompt": "Now a PNG", "agent": "codex"}));
    done(&c, &third.task.id);

    let runs = runs(&s);
    let run = |stdin: &str| runs.iter().find(|r| r["stdin"].as_str().is_some_and(|x| asks(x, stdin))).unwrap_or_else(|| panic!("{stdin}: {runs:#?}"));
    let (r1, r2, r3, r4) = (run("Draw a logo\nwith a fox"), run("Make it red"), run("A poster"), run("Now a PNG"));
    for r in [r1, r2, r4] {
        assert!(same(r["cwd"].as_str().unwrap(), &folder), "{r}");
    }
    assert_eq!(after(&r1["argv"], "--resume"), None);
    assert_eq!(after(&r2["argv"], "--resume").as_deref(), Some(CLAUDE_SESSION), "the second message resumes the first one's session");
    assert_eq!(after(&r3["argv"], "--resume"), None, "another session starts fresh");
    assert!(!same(r3["cwd"].as_str().unwrap(), &folder));
    // Codex is not resumed (it was never in this session) and reads what came before.
    let codex = r4["stdin"].as_str().unwrap();
    assert!(!r4["argv"].as_array().unwrap().contains(&json!("resume")), "{r4}");
    assert!(codex.contains("## Session") && codex.contains("- This is message 3 of the session."), "{codex}");
    // The earlier messages are in the session's journal (`crew.md`), so it gets their entries.
    assert!(codex.contains("## Session journal") && codex.contains("**Asked:** Make it red") && codex.contains("**Result:** OK"), "{codex}");
    assert!(codex.contains(&folder.canonicalize().unwrap().display().to_string()) || codex.contains(&folder.display().to_string()), "{codex}");
    // Claude got the session's rules with the first message; a resumed conversation keeps them,
    // so nothing in them is about one message.
    let system = std::fs::read_to_string(after(&r1["argv"], "--append-system-prompt-file").unwrap()).unwrap();
    assert!(system.contains("## Session") && system.contains("Under each message CraftCrew adds a note"), "{system}");
    assert!(!system.contains("vectorcraft/v1") && !system.contains("message 1") && !system.contains("Permission mode: Standard"), "{system}");
    // What is this message's comes under its prompt, for the first message as for every other.
    let note = r1["stdin"].as_str().unwrap();
    assert!(note.starts_with("Draw a logo\nwith a fox\n\n---\nCraftCrew's note on this message (not the user's words):\n- This is message 1 of the session. Permission mode: Standard (standard)."), "{note}");
    assert!(
        note.contains("Apps you may use now: VectorCraft, PhotoCraft. Results made in this message go in `vectorcraft/v1`, `photocraft/v1`"),
        "{note}"
    );
    // A session's message may ask the user first ([sessions] ask_first).
    assert!(system.contains("## Questions before you start") && system.contains("```craftcrew-questions"), "{system}");
    // And it first tells talk from work: a question is answered, "not sure" asks whether to start.
    assert!(system.contains("## Talk or work") && system.contains("```craftcrew-proposal"), "{system}");
    assert!(system.find("## Talk or work") < system.find("## Questions before you start"), "{system}");
    assert_eq!(after(&r2["argv"], "--append-system-prompt-file"), None);
    // A resumed conversation keeps those instructions, so what is new for the message comes with
    // its prompt: which message it is, where its results go, and that it may be talk.
    let note = r2["stdin"].as_str().unwrap();
    assert!(
        note.starts_with("Make it red\n\n---\nCraftCrew's note on this message (not the user's words):\n- This is message 2 of the session."),
        "{note}"
    );
    assert!(note.contains("Results made in this message go in `vectorcraft/v1`") && note.contains("- Talk or work:"), "{note}");
    // (The fake agent made nothing, so the first message's `v1` was removed and is this one's.)
    assert!(!note.contains("has entries you do not remember"), "it remembers the first message: {note}");

    assert!(after(&r2["argv"], "--mcp-config").unwrap().contains(&second.task.id), "the hub of the new message");

    // The whole session: its messages in order, with what they reported.
    let info: SessionInfo = c.call("sessions.get", &json!({"id": first.session.id})).unwrap();
    let prompts: Vec<&str> = info.messages.iter().map(|m| m.task.prompt.as_str()).collect();
    assert_eq!(prompts, ["Draw a logo\nwith a fox", "Make it red", "Now a PNG"]);
    assert_eq!(info.messages[2].task.summary.agent, Some(AgentKind::Codex));
    assert!(info.messages.iter().all(|m| !m.events.is_empty()));
    assert_eq!(info.summary.state, Some(TaskState::Done));
    let list: Vec<SessionSummary> = c.call("sessions.list", &json!(null)).unwrap();
    assert_eq!(list.iter().map(|x| x.id.as_str()).collect::<Vec<_>>(), [first.session.id.as_str(), other.session.id.as_str()]);

    // Renamed; deleted: off the list, its folder and tasks stay.
    let renamed: SessionSummary = c.call("sessions.rename", &json!({"id": first.session.id, "title": "Fox logo"})).unwrap();
    assert_eq!(renamed.title, "Fox logo");
    std::fs::write(folder.join("logo.svg"), "<svg/>").unwrap();
    let _: SessionSummary = c.call("sessions.delete", &json!({"id": first.session.id})).unwrap();
    assert!(folder.join("logo.svg").is_file());
    let list: Vec<SessionSummary> = c.call("sessions.list", &json!(null)).unwrap();
    assert_eq!(list.len(), 1);
    let kept: TaskInfo = c.call("tasks.get", &json!({"id": first.task.id})).unwrap();
    assert_eq!(kept.summary.session, None);
    assert!(c.call::<_, SessionInfo>("sessions.get", &json!({"id": first.session.id})).is_err());

    // From the terminal.
    assert!(s.ok(&["session", "list"]).contains("A poster"));
    let out = s.ok(&["session", "send", "--id", &other.session.id, "Bigger letters", "--agent", "claude"]);
    assert!(out.contains(&format!("session {} \"A poster\" · message 2", other.session.id)), "{out}");
    assert!(out.contains(&format!("craftcrew session send --id {}", other.session.id)), "{out}");
}

#[test]
fn talk_only_starts_nothing_and_a_reply_goes_to_who_asked() {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    make_fake_app_bundle(&dir, CraftApp::PhotoCraft, "0.7.0").unwrap();
    let args = ("FAKE_ARGS_OUT", s.tmp.path().join("args.jsonl").display().to_string());
    let c = daemon(&s, &[args]);
    // Talk only: read only and with no app's tools, so nothing can start or change, and told so.
    let talk = send(&c, json!({"prompt": "What can PhotoCraft export?", "agent": "claude", "mode": "single", "talk": true}));
    assert_eq!((talk.task.apps.len(), talk.task.permission, talk.task.intent.as_deref()), (0, PermissionMode::Read, Some("talk")));
    let hub: Value = c.call("hub.list", &json!({"task_id": talk.task.id})).unwrap();
    let names: Vec<&str> = hub["tools"].as_array().unwrap().iter().filter_map(|t| t["name"].as_str()).collect();
    assert_eq!(
        names,
        ["apps_list", "workspace_info", "transcribe", "image_info", "images_batch", "media_tools", "media_run", "media_job"],
        "and the tools that need no app: speech to text, image files and the media tools"
    );
    done(&c, &talk.task.id);
    let told = runs_of(&s, "What can PhotoCraft export?");
    let stdin = told["stdin"].as_str().unwrap();
    assert!(stdin.contains("- The user marked this message as talk only") && !stdin.contains("- Talk or work:"), "{stdin}");
    assert!(stdin.contains("Permission mode: Read only (read)") && !stdin.contains("Apps you may use now"), "{stdin}");
    let id = talk.session.id.clone();
    for (extra, why) in [(json!({"plan_first": true}), "plans nothing"), (json!({"template": "spec-hero-reveal"}), "a template shapes work")] {
        let mut p = json!({"id": id, "prompt": "x", "talk": true});
        p.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        let refused = c.call::<_, SessionSent>("sessions.send", &p).unwrap_err().to_string();
        assert!(refused.contains(why), "{refused}");
    }
    // Talk stays the session's mode until a message turns it off: then it is work again, with the
    // apps, in the same conversation.
    let work = send(&c, json!({"id": id, "prompt": "Make a poster", "agent": "claude", "apps": ["photocraft"], "talk": false}));
    assert_eq!(
        (work.task.apps.as_slice(), work.task.permission, work.task.intent.as_deref()),
        (&[CraftApp::PhotoCraft][..], PermissionMode::Standard, None)
    );
    done(&c, &work.task.id);
    let stdin = runs_of(&s, "Make a poster")["stdin"].as_str().unwrap().to_owned();
    assert!(
        stdin.contains("Apps you may use now: PhotoCraft")
            && stdin.contains("Permission mode: Standard (standard)")
            && stdin.contains("- Talk or work:"),
        "{stdin}"
    );
    // A reply goes on in exactly the conversation that asked, whatever else the message names.
    let reply = send(
        &c,
        json!({"id": id, "prompt": "Yes, the blue one", "agent": "codex", "apps": ["vectorcraft"], "fresh": true, "reply_to": work.task.id}),
    );
    assert_eq!((reply.task.agent, reply.task.fresh_reason.as_deref()), (Some(AgentKind::Claude), None));
    done(&c, &reply.task.id);
    let run = runs_of(&s, "Yes, the blue one");
    assert_eq!((run["agent"].as_str(), after(&run["argv"], "--resume").as_deref()), (Some("claude"), Some(CLAUDE_SESSION)));
    // "Continue" on a message of a session is the session's next message, in that conversation:
    // it stays in the chat and the journal instead of becoming a task outside the session.
    let more: craftcrew_proto::ipc::TaskSummary = c.call("tasks.continue", &json!({"id": reply.task.id, "prompt": "A bit lighter"})).unwrap();
    assert_eq!(more.session.as_deref(), Some(id.as_str()));
    done(&c, &more.id);
    let info: SessionInfo = c.call("sessions.get", &json!({"id": id})).unwrap();
    assert_eq!(info.messages.last().map(|m| m.task.prompt.as_str()), Some("A bit lighter"));
    assert_eq!(after(&runs_of(&s, "A bit lighter")["argv"], "--resume").as_deref(), Some(CLAUDE_SESSION));
    // A message refused for what it asks leaves no empty session behind.
    let before: Vec<SessionSummary> = c.call("sessions.list", &json!(null)).unwrap();
    let refused = c.call::<_, SessionSent>("sessions.send", &json!({"prompt": "A logo", "folders": ["/nowhere/at/all"]})).unwrap_err();
    assert!(refused.to_string().contains("/nowhere/at/all"), "{refused}");
    let after_it: Vec<SessionSummary> = c.call("sessions.list", &json!(null)).unwrap();
    assert_eq!(before.len(), after_it.len(), "no session was made for it");
}

#[test]
fn the_session_folder_is_sorted() {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    let calls = r#"[{"tool": "workspace_info", "arguments": {}}]"#;
    let c = daemon(&s, &[("FAKE_MCP_CALLS", calls.into()), ("FAKE_DELAY_MS_CLAUDE", "300".into())]);
    let sent = send(&c, json!({"prompt": "Where do files go?", "apps": ["vectorcraft"]}));
    let folder = s.workspace().join("sessions").join(&sent.session.id);
    // While the agent works, its app has a version folder for the message's results.
    let started = std::time::Instant::now();
    while !folder.join("vectorcraft/v1").is_dir() {
        assert!(started.elapsed() < std::time::Duration::from_secs(10), "no vectorcraft/v1 while the agent works");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    done(&c, &sent.task.id);
    let events: Vec<Value> = c.call("tasks.events", &json!({"id": sent.task.id})).unwrap();
    let info = events.iter().find(|e| e["event"]["type"] == "tool_result").unwrap();
    let summary = info["event"]["summary"].as_str().unwrap();
    // Each kind of file has its folder in the session's, made before the agent started.
    // (The event's summary is cut, so `results` — VectorCraft's `v1` — is not always in it.)
    for (key, sub) in [("exchange", "exchange"), ("assets", "assets")] {
        assert!(summary.contains(&format!("\"{key}\": \"{}\"", folder.join(sub).display())), "{summary}");
    }
    for sub in ["assets", "exchange", "work", "screenshots"] {
        assert!(folder.join(sub).is_dir(), "{sub}");
    }
    // VectorCraft made nothing in message 1: its folder is gone, and no `v1/` by message.
    assert!(!folder.join("vectorcraft").exists() && !folder.join("v1").exists());
    // Nothing was started: workspace_info needs no app.
    assert!(s.ok(&["apps", "status", "vectorcraft"]).contains("not running"));

    // Message 2 makes VectorCraft's first result (its v1, which message 1 left unused), message 3
    // its second: the highest version is the app's latest work.
    for (prompt, version) in [("Draw a fox", "v1"), ("Make the fox red", "v2")] {
        let next = send(&c, json!({"id": sent.session.id, "prompt": prompt, "apps": ["vectorcraft"]}));
        let file = folder.join("vectorcraft").join(version).join("fox.svg");
        let started = std::time::Instant::now();
        while std::fs::write(&file, "<svg/>").is_err() {
            assert!(started.elapsed() < std::time::Duration::from_secs(10), "no vectorcraft/{version} while the agent works");
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        done(&c, &next.task.id);
        assert!(file.is_file(), "{version}");
    }
    assert!(!folder.join("vectorcraft/v3").exists());
}

#[test]
fn every_message_is_in_the_session_journal() {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    // Claude takes a moment (files are made meanwhile); Codex's message fails.
    let codex_fails = ("FAKE_FIXTURE_CODEX", agent_fixture(AgentKind::Codex, "error").display().to_string());
    let c = daemon(&s, &[codex_fails, ("FAKE_DELAY_MS_CLAUDE", "150".into())]);

    let first = send(&c, json!({"prompt": "Draw a logo\nwith a fox", "agent": "claude", "mode": "single"}));
    let folder = s.workspace().join("sessions").join(&first.session.id);
    wait(&c, &first.task.id, |state| state != TaskState::Queued);
    // What the message makes, and what is not its own: hidden folders, screenshots.
    for path in ["logo.svg", "exports/logo.png", "screenshots/01-vectorcraft.png", ".background/bg.png"] {
        let p = folder.join(path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, "x").unwrap();
    }
    done(&c, &first.task.id);
    let journal = std::fs::read_to_string(folder.join("crew.md")).unwrap();
    assert!(journal.starts_with("# Session journal\n\nWritten by CraftCrew after every message."), "{journal}");
    assert!(journal.contains(&format!("<!-- craftcrew task {} -->\n## Message 1 · ", first.task.id)), "{journal}");
    assert!(journal.contains(" · Claude · VectorCraft · done\n"), "{journal}");
    assert!(journal.contains("**Asked:** Draw a logo with a fox\n") && journal.contains("**Result:** OK\n"), "{journal}");
    assert!(journal.contains("**Files:** `exports/logo.png`, `logo.svg`\n"), "{journal}");

    // A note of the user's own stays.
    let mut noted = journal.clone();
    noted.push_str("\nMy note: keep the orange.\n");
    std::fs::write(folder.join("crew.md"), &noted).unwrap();

    // The other agent does not remember the first message: it is given the journal.
    let second = send(&c, json!({"id": first.session.id, "prompt": "Now a PNG", "agent": "codex"}));
    let t2 = ended(&c, &second.task.id);
    assert_eq!(t2.summary.state, TaskState::Failed, "{:?}", t2.error);
    let system = std::fs::read_to_string(s.home().join("prompts").join(format!("{}.system.md", second.task.id))).unwrap();
    assert!(system.contains("## Session journal") && system.contains("`crew.md` in the session folder is CraftCrew's journal"), "{system}");
    assert!(
        system.contains(&format!("<!-- craftcrew task {} -->", first.task.id)) && system.contains("**Asked:** Draw a logo with a fox"),
        "{system}"
    );
    assert!(!system.contains("The user: Draw a logo"), "the journal has it, not told twice: {system}");

    let journal = std::fs::read_to_string(folder.join("crew.md")).unwrap();
    assert!(journal.starts_with(&noted), "only appended: {journal}");
    assert_eq!(journal.matches("# Session journal").count(), 1);
    assert_eq!(journal.matches("<!-- craftcrew task ").count(), 2, "{journal}");
    assert!(journal.contains(&format!("<!-- craftcrew task {} -->\n## Message 2 · ", second.task.id)), "{journal}");
    assert!(journal.contains(" · Codex · VectorCraft · failed\n") && journal.contains("**Result:** did not finish: "), "{journal}");
    assert!(journal.contains("My note: keep the orange."), "{journal}");
}

/// What a message made is kept as data: 300 frames in `assets/` and one cut are 301 files with
/// their kinds, and the journal names the cut first and counts the frames.
#[test]
fn what_a_message_made_is_in_its_results_manifest() {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::FilmCraft, "0.13.0").unwrap();
    let c = daemon(&s, &[("FAKE_DELAY_MS_CLAUDE", "250".into())]);
    let first = send(&c, json!({"prompt": "Cut the clip from the frames", "apps": ["filmcraft"], "agent": "claude", "mode": "single"}));
    let folder = s.workspace().join("sessions").join(&first.session.id);
    // The message's folders are made before its agent starts: the files are written while it works.
    let started = Instant::now();
    while !(folder.join("filmcraft/v1").is_dir() && folder.join("assets").is_dir()) {
        assert!(started.elapsed() < Duration::from_secs(30), "the folders of the message were not made");
        std::thread::sleep(Duration::from_millis(10));
    }
    for i in 0..300 {
        std::fs::write(folder.join(format!("assets/frame-{i:04}.png")), b"png").unwrap();
    }
    std::fs::write(folder.join("filmcraft/v1/cut.mp4"), vec![0u8; 4096]).unwrap();
    std::fs::write(folder.join("screenshots/01-filmcraft.png"), b"shot").unwrap();
    done(&c, &first.task.id);

    assert!(folder.join(".craftcrew/results/1.json").is_file());
    let results: SessionResults = c.call("sessions.results", &json!({"id": first.session.id, "message": 1})).unwrap();
    assert_eq!((results.session.as_str(), results.manifests.len()), (first.session.id.as_str(), 1));
    let m = &results.manifests[0];
    assert_eq!((m.message, m.tasks.as_slice(), m.files.len()), (1, [first.task.id.clone()].as_slice(), 301));
    let cut = m.files.iter().find(|f| f.path == "filmcraft/v1/cut.mp4").unwrap();
    assert_eq!(
        (cut.kind, cut.role, cut.app, cut.version, cut.bytes, cut.task.as_deref()),
        (FileKind::Video, FileRole::Result, Some(CraftApp::FilmCraft), Some(1), 4096, Some(first.task.id.as_str()))
    );
    let frames: Vec<_> = m.files.iter().filter(|f| f.path.starts_with("assets/frame-")).collect();
    assert_eq!(frames.len(), 300);
    assert!(frames.iter().all(|f| (f.kind, f.role, f.app, f.bytes) == (FileKind::Image, FileRole::Asset, None, 3) && f.mtime > 0));
    // The journal names the result and counts the pieces: the cut is not lost behind the frames.
    let journal = std::fs::read_to_string(folder.join("crew.md")).unwrap();
    assert!(journal.contains("**Files:** `filmcraft/v1/cut.mp4`, 300 files in `assets/`\n"), "{journal}");

    // By one of the message's tasks, and every message of the session.
    let by_task: SessionResults = c.call("sessions.results", &json!({"id": first.session.id, "message": first.task.id})).unwrap();
    assert_eq!(by_task, results);
    let second = send(&c, json!({"id": first.session.id, "prompt": "Thanks", "talk": true}));
    done(&c, &second.task.id);
    let all: SessionResults = c.call("sessions.results", &json!({"id": first.session.id})).unwrap();
    assert_eq!(all.manifests.iter().map(|m| (m.message, m.files.len())).collect::<Vec<_>>(), [(1, 301), (2, 0)], "talk made nothing");
    // A file deleted since is not served; a message with no manifest has none; an unknown task is an error.
    std::fs::remove_file(folder.join("assets/frame-0000.png")).unwrap();
    let now: SessionResults = c.call("sessions.results", &json!({"id": first.session.id, "message": 1})).unwrap();
    assert_eq!(now.manifests[0].files.len(), 300);
    let none: SessionResults = c.call("sessions.results", &json!({"id": first.session.id, "message": 9})).unwrap();
    assert!(none.manifests.is_empty());
    let unknown = c.call::<_, SessionResults>("sessions.results", &json!({"id": first.session.id, "message": "nope00"})).unwrap_err();
    assert!(unknown.to_string().contains("has no task \"nope00\""), "{unknown}");
}

#[test]
fn a_conversation_grown_too_big_starts_afresh() {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    let args = ("FAKE_ARGS_OUT", s.tmp.path().join("args.jsonl").display().to_string());
    // Every Claude run reports that its last request read 241,002 tokens.
    let big = ("FAKE_FIXTURE_CLAUDE", agent_fixture(AgentKind::Claude, "big-context").display().to_string());
    let c = daemon(&s, &[args, big]);
    let message = |id: Option<&str>, prompt: &str, fresh: bool| -> TaskInfo {
        let sent = send(&c, json!({"id": id, "prompt": prompt, "agent": "claude", "fresh": fresh, "mode": "single"}));
        done(&c, &sent.task.id)
    };
    let first = message(None, "Draw a logo", false);
    let id = first.summary.session.clone().unwrap();
    let context = first.usage.as_ref().and_then(|u| u["context_tokens"].as_u64());
    assert_eq!(context, Some(241_002));

    // Over the limit (150,000 by default): a fresh conversation, told why, with the journal.
    let over = message(Some(&id), "Make it red", false);
    assert_eq!(over.summary.fresh_reason.as_deref(), Some("context"));
    // At 0 it always resumes; under a higher limit too.
    s.ok(&["config", "set", "sessions.fresh_after_tokens", "0"]);
    let never = message(Some(&id), "Make it blue", false);
    assert_eq!(never.summary.fresh_reason, None);
    s.ok(&["config", "set", "sessions.fresh_after_tokens", "500000"]);
    let under = message(Some(&id), "Make it green", false);
    assert_eq!(under.summary.fresh_reason, None);
    // Asked for, through `sessions.send` and from the terminal.
    let asked = message(Some(&id), "Start over", false);
    assert_eq!(asked.summary.fresh_reason, None);
    let asked = message(Some(&id), "Start over now", true);
    assert_eq!(asked.summary.fresh_reason.as_deref(), Some("user"));
    s.ok(&["session", "send", "--id", &id, "And once more", "--agent", "claude", "--fresh"]);
    let info: SessionInfo = c.call("sessions.get", &json!({"id": id})).unwrap();
    let last = info.messages.last().unwrap();
    assert_eq!((last.task.prompt.as_str(), last.task.summary.fresh_reason.as_deref()), ("And once more", Some("user")));

    let runs = runs(&s);
    let run = |stdin: &str| runs.iter().find(|r| r["stdin"].as_str().is_some_and(|x| asks(x, stdin))).unwrap_or_else(|| panic!("{stdin}: {runs:#?}"));
    let resumed = |stdin: &str| after(&run(stdin)["argv"], "--resume").is_some();
    assert!(!resumed("Make it red"), "over the limit");
    assert!(resumed("Make it blue") && resumed("Make it green") && resumed("Start over"), "0, and under the limit");
    assert!(!resumed("Start over now") && !resumed("And once more"), "asked for");
    // A fresh conversation gets the session's rules, why it starts afresh, and the journal.
    let system = std::fs::read_to_string(after(&run("Make it red")["argv"], "--append-system-prompt-file").unwrap()).unwrap();
    assert!(system.contains("You start a fresh conversation in this session to keep the context small"), "{system}");
    assert!(system.contains("## Session journal") && system.contains("**Asked:** Draw a logo"), "{system}");
}

#[test]
fn an_agent_per_app_has_its_own_conversation() {
    use craftcrew_proto::SessionMode;

    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    make_fake_app_bundle(&dir, CraftApp::PhotoCraft, "0.7.0").unwrap();
    let args = ("FAKE_ARGS_OUT", s.tmp.path().join("args.jsonl").display().to_string());
    let c = daemon(&s, &[args]);

    // VectorCraft, then PhotoCraft (its own conversation), then VectorCraft again (its lane goes on).
    let v1 = send(&c, json!({"prompt": "Draw a logo", "apps": ["vectorcraft"], "agent": "claude", "mode": "per_app"}));
    assert_eq!(v1.session.mode, SessionMode::PerApp);
    let id = v1.session.id.clone();
    done(&c, &v1.task.id);
    let p1 = send(&c, json!({"id": id, "prompt": "Retouch the photo", "apps": ["photocraft"], "agent": "claude"}));
    let photo = done(&c, &p1.task.id);
    assert_eq!(photo.summary.apps, [CraftApp::PhotoCraft]);
    let v2 = send(&c, json!({"id": id, "prompt": "Make the logo red", "apps": ["vectorcraft"], "agent": "claude"}));
    done(&c, &v2.task.id);
    // (A message for several apps goes to the coordinator: tests/crew.rs.)

    let runs = runs(&s);
    let run = |stdin: &str| runs.iter().find(|r| r["stdin"].as_str().is_some_and(|x| asks(x, stdin))).unwrap_or_else(|| panic!("{stdin}: {runs:#?}"));
    assert_eq!(after(&run("Draw a logo")["argv"], "--resume"), None);
    assert_eq!(after(&run("Retouch the photo")["argv"], "--resume"), None, "PhotoCraft's own conversation");
    assert_eq!(after(&run("Make the logo red")["argv"], "--resume").as_deref(), Some(CLAUDE_SESSION), "VectorCraft's lane goes on");
    // What is new for its message comes with the prompt (what the other lane did meanwhile too:
    // tests/crew.rs, where each lane's agent session has its own id).
    let note = run("Make the logo red")["stdin"].as_str().unwrap().to_owned();
    assert!(note.contains("- This is message 3 of the session.") && note.contains("go in `vectorcraft/v1`"), "{note}");
    // The PhotoCraft agent is told its role and what the VectorCraft agent did.
    let system = std::fs::read_to_string(after(&run("Retouch the photo")["argv"], "--append-system-prompt-file").unwrap()).unwrap();
    assert!(system.contains("You are the PhotoCraft agent of this session.") && system.contains("Work only in PhotoCraft."), "{system}");
    assert!(system.contains(&format!("<!-- craftcrew task {} -->", v1.task.id)) && system.contains("**Asked:** Draw a logo"), "{system}");

    // The PhotoCraft agent's hub has PhotoCraft's tools only.
    let hub: Value = c.call("hub.list", &json!({"task_id": p1.task.id})).unwrap();
    let tools = hub["tools"].as_array().unwrap();
    assert!(!tools.is_empty());
    for tool in tools {
        let name = tool["name"].as_str().unwrap();
        assert!(!name.contains("vectorcraft"), "{name}");
        if let Some(apps) = tool["inputSchema"]["properties"]["app"]["enum"].as_array() {
            assert_eq!(apps, &[json!("photocraft")], "{name}");
        }
    }

    // The lanes, in the summary and from the terminal.
    let info: SessionInfo = c.call("sessions.get", &json!({"id": id})).unwrap();
    let lanes: Vec<(CraftApp, AgentKind, u32, &str)> =
        info.summary.agents.iter().map(|a| (a.app, a.agent, a.messages, a.last_task.as_str())).collect();
    assert_eq!(
        lanes,
        [(CraftApp::VectorCraft, AgentKind::Claude, 2, v2.task.id.as_str()), (CraftApp::PhotoCraft, AgentKind::Claude, 1, p1.task.id.as_str())]
    );
    assert!(info.summary.agents.iter().all(|a| a.state == Some(TaskState::Done)));
    let table = s.ok(&["session", "agents", &id]);
    assert!(table.contains("APP") && table.contains("VectorCraft") && table.contains("PhotoCraft"), "{table}");
    let listed: Vec<Value> = serde_json::from_str(&s.ok(&["session", "agents", &id, "--json"])).unwrap();
    assert_eq!(listed.len(), 2);

    // Back to one agent for every app. It has a conversation of its own: an app's agent was told
    // "work only in VectorCraft" for good (a conversation keeps its instructions), so its
    // conversation is not the one agent's. The next message to the one agent goes on with it.
    assert!(s.ok(&["session", "mode", &id, "single"]).contains("one agent for every app"));
    let single = send(&c, json!({"id": id, "prompt": "Now both apps together", "agent": "claude"}));
    assert_eq!((single.session.mode, single.session.agents.len()), (SessionMode::Single, 0));
    done(&c, &single.task.id);
    let one = runs_of(&s, "Now both apps together");
    assert_eq!(after(&one["argv"], "--resume"), None, "not a lane's conversation");
    let system = std::fs::read_to_string(after(&one["argv"], "--append-system-prompt-file").unwrap()).unwrap();
    assert!(!system.contains("You are the VectorCraft agent") && system.contains("**Asked:** Make the logo red"), "{system}");
    let again = send(&c, json!({"id": id, "prompt": "And a bit bigger", "agent": "claude"}));
    done(&c, &again.task.id);
    assert_eq!(after(&runs_of(&s, "And a bit bigger")["argv"], "--resume").as_deref(), Some(CLAUDE_SESSION));
    let back: SessionSummary = c.call("sessions.set_mode", &json!({"id": id, "mode": "per_app"})).unwrap();
    assert_eq!(back.mode, SessionMode::PerApp);

    // From the terminal: a new session with an agent per app.
    let out = s.ok(&["session", "send", "--per-app", "--app", "photocraft", "Crop it square", "--agent", "claude"]);
    assert!(out.contains("Crop it square") || out.contains("session "), "{out}");
    let list: Vec<SessionSummary> = c.call("sessions.list", &json!(null)).unwrap();
    let made = list.iter().find(|x| x.title == "Crop it square").unwrap();
    assert_eq!((made.mode, made.agents.len()), (SessionMode::PerApp, 1));

    // Without a mode a new session has an agent per app (`sessions.default_mode`), or what the setting says.
    let default = send(&c, json!({"prompt": "Default mode", "apps": ["vectorcraft"], "agent": "claude"}));
    assert_eq!(default.session.mode, SessionMode::PerApp);
    done(&c, &default.task.id);
    s.ok(&["config", "set", "sessions.default_mode", "single"]);
    let single = send(&c, json!({"prompt": "One agent, please", "agent": "claude"}));
    assert_eq!(single.session.mode, SessionMode::Single);
    done(&c, &single.task.id);
}

/// The run whose prompt is `stdin`.
/// The server answers each client on a thread of its own: of the messages sent to one session
/// at the same moment, one is taken and the others are told the session is working.
#[test]
fn of_two_messages_sent_at_once_only_one_is_taken() {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    // Slow runs: the message that is taken still works when the others are checked. Many senders
    // and rounds: without the lock, two are taken in one of the first rounds.
    let c = daemon(&s, &[("FAKE_DELAY_MS", "120".into())]);
    let first = send(&c, json!({"prompt": "A logo", "apps": ["vectorcraft"], "agent": "claude", "mode": "single"}));
    done(&c, &first.task.id);
    let sid = first.session.id.clone();
    for round in 0..12 {
        const SENDERS: usize = 24;
        let gate = std::sync::Arc::new(std::sync::Barrier::new(SENDERS));
        let senders: Vec<_> = (0..SENDERS)
            .map(|i| {
                let (gate, socket, sid) = (std::sync::Arc::clone(&gate), s.socket(), sid.clone());
                std::thread::spawn(move || {
                    let c = Client::connect(&socket).unwrap().with_timeout(Duration::from_secs(60));
                    gate.wait();
                    c.call::<_, SessionSent>("sessions.send", &json!({"id": sid, "prompt": format!("Change {round}.{i}")})).map_err(|e| e.to_string())
                })
            })
            .collect();
        let answers: Vec<Result<SessionSent, String>> = senders.into_iter().map(|t| t.join().unwrap()).collect();
        let taken: Vec<&SessionSent> = answers.iter().filter_map(|a| a.as_ref().ok()).collect();
        assert_eq!(taken.len(), 1, "round {round}: {answers:#?}");
        for refused in answers.iter().filter_map(|a| a.as_ref().err()) {
            assert!(refused.contains("the session is still working on the previous message"), "{refused}");
        }
        let info: SessionInfo = c.call("sessions.get", &json!({"id": sid})).unwrap();
        assert_eq!(info.messages.len(), round + 2, "one message more, not {SENDERS}");
        done(&c, &taken[0].task.id);
    }
}

/// A message of a session goes back in the queue (`tasks.resume`) only while the session works
/// on nothing else; one cancelled while it waited never starts.
#[test]
fn a_message_is_resumed_only_while_its_session_is_free() {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    let c = daemon(&s, &[("FAKE_ARGS_OUT", s.tmp.path().join("args.jsonl").display().to_string()), ("FAKE_DELAY_MS", "500".into())]);
    let first = send(&c, json!({"prompt": "A logo", "apps": ["vectorcraft"], "agent": "claude", "mode": "single"}));
    // Stopped once its agent has a conversation to go on with.
    let started = Instant::now();
    while c.call::<_, TaskInfo>("tasks.get", &json!({"id": first.task.id})).unwrap().session_id.is_none() {
        assert!(started.elapsed() < Duration::from_secs(30), "the agent never started");
        std::thread::sleep(Duration::from_millis(20));
    }
    let _: Value = c.call("tasks.cancel", &json!({"id": first.task.id})).unwrap();
    wait(&c, &first.task.id, |state| state == TaskState::Cancelled);
    // The next message works: the first cannot go on beside it.
    let second = send(&c, json!({"id": first.session.id, "prompt": "Another one", "fresh": true}));
    wait(&c, &second.task.id, |state| state == TaskState::Running);
    let refused = c.call::<_, Value>("tasks.resume", &json!({"id": first.task.id})).unwrap_err().to_string();
    assert!(refused.contains("the session is still working on a message") && refused.contains(&second.task.id), "{refused}");
    assert_eq!(wait(&c, &first.task.id, |_| true).summary.state, TaskState::Cancelled);
    // Neither can a task that works be put in the queue again.
    let working = c.call::<_, Value>("tasks.resume", &json!({"id": second.task.id})).unwrap_err().to_string();
    assert!(working.contains("only an interrupted, cancelled or limited task can be resumed"), "{working}");
    done(&c, &second.task.id);
    // Free again: it goes on in its own conversation.
    let before = runs(&s).len();
    let _: Value = c.call("tasks.resume", &json!({"id": first.task.id})).unwrap();
    done(&c, &first.task.id);
    assert_eq!(runs(&s).len(), before + 1);
}

/// A message that keeps running out of its turns goes on by itself `sessions.auto_continue` times
/// (2), then fails and says so; the user's Continue gives it the same again.
#[test]
fn a_message_out_of_turns_goes_on_twice_then_fails_and_can_be_resumed() {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    let fixtures = s.tmp.path().join("answers");
    std::fs::create_dir_all(&fixtures).unwrap();
    for n in 1..=4 {
        std::fs::write(fixtures.join(format!("{n:02}.jsonl")), craftcrew_testkit::claude_out_of_turns("work-1", "Still drawing.", 80)).unwrap();
    }
    std::fs::copy(agent_fixture(AgentKind::Claude, "success"), fixtures.join("05.jsonl")).unwrap();
    let c = daemon(
        &s,
        &[("FAKE_ARGS_OUT", s.tmp.path().join("args.jsonl").display().to_string()), ("FAKE_FIXTURE_DIR_CLAUDE", fixtures.display().to_string())],
    );
    let sent = send(&c, json!({"prompt": "A very big logo", "apps": ["vectorcraft"], "agent": "claude", "mode": "single"}));
    let t = ended(&c, &sent.task.id);
    assert_eq!((t.summary.state, t.summary.end_reason), (TaskState::Failed, Some(EndReason::OutOfTurns)), "{:?}", t.error);
    let why = t.error.as_deref().unwrap();
    assert!(why.contains("maximum number of turns (80) before finishing. CraftCrew let it go on by itself 2 times, and it ran out again."), "{why}");
    // Three runs: its own, and two more in the same conversation.
    let ran = runs(&s);
    assert_eq!(ran.len(), 3, "{ran:#?}");
    assert!(asks(ran[0]["stdin"].as_str().unwrap(), "A very big logo"));
    for again in &ran[1..] {
        assert_eq!(again["stdin"].as_str(), Some("Continue the task where you left off. At the end write a short summary."));
        assert_eq!(after(&again["argv"], "--resume").as_deref(), Some("work-1"));
    }
    assert_eq!(t.usage.as_ref().map(|u| u["turns"].clone()), Some(json!(240)), "{:?}", t.usage);
    // It ended once: one entry in the journal.
    let journal = std::fs::read_to_string(Path::new(&sent.session.workdir).join("crew.md")).unwrap();
    assert_eq!(journal.matches("## Message 1 · ").count(), 1, "{journal}");
    assert!(journal.contains("did not finish: The agent used up its maximum number of turns (80)"), "{journal}");

    // Continue: it may go on by itself again (once here), and ends well.
    let _: Value = c.call("tasks.resume", &json!({"id": sent.task.id})).unwrap();
    let t = done(&c, &sent.task.id);
    assert_eq!((t.summary.end_reason, runs(&s).len()), (None, 5));
}

/// A conversation keeps the instructions it started with, written for its first message's apps.
/// A later message that adds an app brings what there is to know about that app in its note, once.
#[test]
fn a_message_that_adds_an_app_brings_that_apps_note() {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    make_fake_app_bundle(&dir, CraftApp::PhotoCraft, "0.7.0").unwrap();
    let c = daemon(&s, &[("FAKE_ARGS_OUT", s.tmp.path().join("args.jsonl").display().to_string())]);
    let first = send(&c, json!({"prompt": "Draw a fox logo", "apps": ["vectorcraft"], "agent": "claude", "mode": "single"}));
    done(&c, &first.task.id);
    let sid = first.session.id.clone();
    let second = send(&c, json!({"id": sid, "prompt": "Now put it on a poster", "apps": ["vectorcraft", "photocraft"], "agent": "claude"}));
    done(&c, &second.task.id);
    let third = send(&c, json!({"id": sid, "prompt": "Make the poster darker", "apps": ["photocraft"], "agent": "claude"}));
    done(&c, &third.task.id);

    let ran = runs(&s);
    let run =
        |prompt: &str| ran.iter().find(|r| r["stdin"].as_str().is_some_and(|x| asks(x, prompt))).unwrap_or_else(|| panic!("{prompt}: {ran:#?}"));
    let (r1, r2, r3) = (run("Draw a fox logo"), run("Now put it on a poster"), run("Make the poster darker"));
    let photocraft =
        "- PhotoCraft is new to this conversation. What to know about it: Under automation PhotoCraft refuses commands that work with paths";
    // The conversation started without PhotoCraft: neither its instructions nor its first note has it.
    let system = std::fs::read_to_string(after(&r1["argv"], "--append-system-prompt-file").unwrap()).unwrap();
    assert!(
        !system.contains("Under automation PhotoCraft refuses") && !r1["stdin"].as_str().unwrap().contains("new to this conversation"),
        "{system}"
    );
    // The second message goes on in it and adds PhotoCraft: its note says what the instructions could not.
    assert_eq!(after(&r2["argv"], "--resume").as_deref(), Some(CLAUDE_SESSION));
    let note = r2["stdin"].as_str().unwrap();
    assert!(note.contains(photocraft) && note.contains("save and export with `app.save {\"path\": …}`"), "{note}");
    assert!(!note.contains("VectorCraft is new"), "{note}");
    // Told once: the conversation knows it from then on.
    assert_eq!(after(&r3["argv"], "--resume").as_deref(), Some(CLAUDE_SESSION));
    assert!(!r3["stdin"].as_str().unwrap().contains("new to this conversation"), "{}", r3["stdin"]);
}

/// The session's last message as `sessions.answer` gives it, once `ready` says so.
fn answer_when(c: &Client, session: &str, what: &str, ready: impl Fn(&MessageAnswer) -> bool) -> MessageAnswer {
    let started = Instant::now();
    loop {
        let answer: MessageAnswer = c.call("sessions.answer", &json!({"id": session})).unwrap();
        if ready(&answer) {
            return answer;
        }
        assert!(started.elapsed() < Duration::from_secs(30), "{what}: {answer:#?}");
        std::thread::sleep(Duration::from_millis(40));
    }
}

/// An agent that makes a tool call and then says nothing: after `sessions.stall_minutes` its part
/// is marked as stalled — in the session's summary, its answer, a push and the task's events —
/// with the tool call it made last. It is not stopped: when it goes on, the mark goes too.
#[test]
fn a_part_whose_agent_goes_silent_is_marked_as_stalled_with_its_last_tool_call() {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    // The run says three lines (the third: a call of `app_execute`) and is silent until the test
    // lets it go on (`go`), then a moment more (`FAKE_IDLE_MS`): nothing here is read against
    // a clock.
    const TOOL: &str = "mcp__craftcrew__app_execute";
    let go = s.tmp.path().join("go");
    let c = daemon(
        &s,
        &[
            ("FAKE_FIXTURE_CLAUDE", agent_fixture(AgentKind::Claude, "mcp-tools").display().to_string()),
            ("FAKE_WAIT_AFTER_CLAUDE", "3".into()),
            ("FAKE_WAIT_FILE_CLAUDE", go.display().to_string()),
            ("FAKE_IDLE_MS_CLAUDE", "100".into()),
            ("CRAFTCREW_STALL_MS", "700".into()),
        ],
    );
    let listener = Client::connect(&s.socket()).unwrap();
    let pushes = listener.subscribe().unwrap();
    let sent = send(&c, json!({"prompt": "A new document", "apps": ["vectorcraft"], "agent": "claude", "mode": "single"}));
    let sid = sent.session.id.clone();

    // Stalled after its tool call. (On a slow machine the agent may take longer than the limit to
    // say its first line, and is marked before it: that mark goes with the line, and is not this.)
    let after_the_call = |p: &MessageProgress| p.parts.first().is_some_and(|part| part.stalled && part.tool.as_deref() == Some(TOOL));
    let stalled = answer_when(&c, &sid, "marked as stalled after its tool call", |a| a.progress.as_ref().is_some_and(after_the_call));
    let progress = stalled.progress.unwrap();
    assert!(stalled.open && (progress.done, progress.total) == (0, 1), "{progress:?}");
    let [part] = progress.parts.as_slice() else { panic!("{progress:?}") };
    assert_eq!(
        (part.task.as_deref(), part.name.as_str(), part.app, part.state),
        (Some(sent.task.id.as_str()), "message", Some(CraftApp::VectorCraft), TaskState::Running)
    );
    assert_eq!((part.tool.as_deref(), part.in_call, part.stalled), (Some(TOOL), true, true), "{part:?}");
    assert!(part.idle_s.is_some() && part.waits.is_none(), "{part:?}");
    assert!(
        part.line().starts_with("message (VectorCraft): stalled — no sign for ")
            && part.line().ends_with(", last tool call mcp__craftcrew__app_execute")
    );
    // The session's summary says the same, asked for and pushed: the agent is silent until the
    // test lets it go on, so the mark stays for as long as these take.
    let info: SessionInfo = c.call("sessions.get", &json!({"id": sid})).unwrap();
    let in_summary = info.summary.progress.unwrap();
    assert!(after_the_call(&in_summary), "{in_summary:?}");
    let pushed = |what: &str, is: &dyn Fn(&MessageProgress) -> bool| {
        let started = Instant::now();
        loop {
            match pushes.recv_timeout(Duration::from_secs(20)) {
                Ok(Push::Session(summary)) if summary.id == sid && summary.progress.as_ref().is_some_and(is) => return,
                Ok(_) => assert!(started.elapsed() < Duration::from_secs(30), "no push of the session {what}"),
                Err(e) => panic!("no push of the session {what}: {e}"),
            }
        }
    };
    pushed("stalled after its tool call", &after_the_call);
    // It was only slow: its next line takes the mark off, and it ends as any other.
    std::fs::write(&go, "").unwrap();
    pushed("with the mark off", &|p| !p.stalled());
    done(&c, &sent.task.id);
    let ended = answer_when(&c, &sid, "answered", |a| !a.open);
    assert_eq!(ended.progress, Some(MessageProgress { done: 1, total: 1, parts: Vec::new() }));
    let info: SessionInfo = c.call("sessions.get", &json!({"id": sid})).unwrap();
    assert_eq!(info.summary.progress, None, "a message that has answered has no progress to tell");
    // The task was told in its own events. (That a silence is told once is `watch.rs`'s test: here
    // a slow machine may put a second silence between two lines.)
    let events: Vec<Value> = c.call("tasks.events", &json!({"id": sent.task.id})).unwrap();
    let told: Vec<&str> = events.iter().filter(|e| e["event"]["type"] == "progress").filter_map(|e| e["event"]["text"].as_str()).collect();
    assert!(told.iter().all(|t| t.starts_with("Stalled: no sign of life from the agent for ")), "{told:?}");
    assert!(told.iter().any(|t| t.contains(&format!("Its last tool call: {TOOL}."))), "{told:?}");
}

/// `sessions.max_minutes`: a part whose run takes longer is stopped — failed, not cancelled, with
/// `timed_out` as its reason and how to go on — and Continue goes on in its conversation.
#[test]
fn a_part_that_runs_too_long_is_stopped_as_timed_out_and_can_go_on() {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    let c = daemon(
        &s,
        &[
            ("FAKE_ARGS_OUT", s.tmp.path().join("args.jsonl").display().to_string()),
            ("FAKE_WAIT_AFTER_CLAUDE", "1".into()),
            ("FAKE_WAIT_FILE_CLAUDE", s.tmp.path().join("go").display().to_string()),
            // Long enough for the agent to start and say which session it is, also on a busy
            // machine, and for its second run (which is let through) to end.
            ("CRAFTCREW_MAX_RUN_MS", "3000".into()),
        ],
    );
    let sent = send(&c, json!({"prompt": "Draw for hours", "apps": ["vectorcraft"], "agent": "claude", "mode": "single"}));
    let t = ended(&c, &sent.task.id);
    assert_eq!((t.summary.state, t.summary.end_reason), (TaskState::Failed, Some(EndReason::TimedOut)));
    let error = t.error.unwrap();
    assert!(error.starts_with("The run took longer than 3 s (`sessions.max_minutes`) and was stopped."), "{error}");
    assert!(error.contains(&format!("`craftcrew resume {}`", sent.task.id)), "{error}");
    assert_eq!(t.session_id.as_deref(), Some(CLAUDE_SESSION), "the conversation it had is kept");
    let answer = answer_when(&c, &sent.session.id, "answered", |a| !a.open);
    assert_eq!((answer.state, answer.progress.map(|p| (p.done, p.total, p.parts.len()))), (TaskState::Failed, Some((0, 1, 0))));
    // Continue: the agent may answer now, and the same task goes on where it was.
    std::fs::write(s.tmp.path().join("go"), "").unwrap();
    let _: TaskSummary = c.call("tasks.resume", &json!({"id": sent.task.id})).unwrap();
    let t = done(&c, &sent.task.id);
    assert_eq!((t.summary.end_reason, t.error), (None, None));
    assert_eq!(
        after(&runs_of(&s, "Continue the task where you left off. At the end write a short summary.")["argv"], "--resume").as_deref(),
        Some(CLAUDE_SESSION)
    );
}

/// What the daemon's start does with a message it finds "working" (the daemon went down under
/// it): it goes on by itself, once; one the user had asked to stop ends as cancelled; one the
/// daemon stopped under a second time fails as interrupted, and the user's Continue goes on.
#[test]
fn a_message_found_working_at_the_start_goes_on_once_and_a_cancel_is_kept() {
    use craftcrew_core::repo::{claim_task, mark_cancelling, requeue_interrupted, set_task_state};
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    let env = [("FAKE_ARGS_OUT", s.tmp.path().join("args.jsonl").display().to_string())];
    let c = daemon(&s, &env);
    let sent = send(&c, json!({"prompt": "A fox logo", "apps": ["vectorcraft"], "agent": "claude", "mode": "single"}));
    let id = sent.task.id.clone();
    let session = done(&c, &id).session_id.unwrap();
    drop(c);
    // The daemon is stopped, and the message left as one it went down under: only working; with
    // a cancel asked for; or sent on once already and working again.
    let left = |how: &str| {
        s.ok(&["daemon", "--stop"]);
        let db = craftcrew_core::db::Db::open(s.home().join("craftcrew.db")).unwrap();
        db.with(|c| {
            set_task_state(c, &id, TaskState::Running)?;
            match how {
                "cancelling" => assert!(mark_cancelling(c, &id)?),
                "sent on" => assert!(requeue_interrupted(c, &id)? && claim_task(c, &id)?),
                _ => {}
            }
            Ok(())
        })
        .unwrap();
    };

    // Found working: back in the queue, and it goes on in its conversation.
    left("working");
    let c = daemon(&s, &env);
    let t = done(&c, &id);
    assert_eq!((t.summary.end_reason, t.session_id.as_deref()), (None, Some(session.as_str())));
    let ran = runs(&s);
    assert_eq!(ran.len(), 2, "{ran:#?}");
    assert_eq!(ran[1]["stdin"].as_str(), Some("Continue the task where you left off. At the end write a short summary."));
    assert_eq!(after(&ran[1]["argv"], "--resume").as_deref(), Some(session.as_str()));
    drop(c);

    // The user had asked to stop it, and the daemon went down before its agent had stopped.
    left("cancelling");
    let c = daemon(&s, &env);
    let t = ended(&c, &id);
    assert_eq!((t.summary.state, t.summary.end_reason, t.error.as_deref()), (TaskState::Cancelled, Some(EndReason::Cancelled), Some("cancelled")));
    drop(c);

    // Sent on once already, and the daemon went down under it again: it does not go round.
    left("sent on");
    let c = daemon(&s, &env);
    let t = ended(&c, &id);
    assert_eq!((t.summary.state, t.summary.end_reason), (TaskState::Failed, Some(EndReason::Interrupted)));
    assert_eq!(
        t.error.as_deref(),
        Some(format!("interrupted: the CraftCrew daemon stopped while the task was running. The agent's session is saved: `craftcrew resume {id}` goes on with it.").as_str())
    );
    assert_eq!(runs(&s).len(), 2, "neither ran again by itself");
    let _: Value = c.call("tasks.resume", &json!({"id": id})).unwrap();
    assert_eq!(done(&c, &id).summary.end_reason, None);
    assert_eq!(runs(&s).len(), 3);
}

fn runs_of(s: &Sandbox, stdin: &str) -> Value {
    runs(s).into_iter().find(|r| r["stdin"].as_str().is_some_and(|x| asks(x, stdin))).unwrap_or_else(|| panic!("{stdin}"))
}

#[test]
fn a_message_keeps_the_model_and_effort_of_the_same_agent_only() {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::VectorCraft, "0.9.0").unwrap();
    let args = ("FAKE_ARGS_OUT", s.tmp.path().join("args.jsonl").display().to_string());
    let c = daemon(&s, &[args]);
    s.ok(&["agents", "models"]);

    let first = send(&c, json!({"prompt": "A logo", "agent": "codex", "mode": "single", "model": "gpt-6-sol", "effort": "high"}));
    assert!(first.warnings.is_empty(), "{:?}", first.warnings);
    let t1 = done(&c, &first.task.id);
    assert_eq!((t1.model.as_deref(), t1.effort.as_deref()), (Some("gpt-6-sol"), Some("high")));
    // The next message to the same agent goes on with them.
    let second = send(&c, json!({"id": first.session.id, "prompt": "Red", "agent": "codex"}));
    let t2 = done(&c, &second.task.id);
    assert_eq!((t2.model.as_deref(), t2.effort.as_deref()), (Some("gpt-6-sol"), Some("high")));
    // Another agent takes nothing from Codex's conversation.
    let third = send(&c, json!({"id": first.session.id, "prompt": "A PNG", "agent": "claude"}));
    let t3 = done(&c, &third.task.id);
    assert_eq!((t3.model.as_deref(), t3.effort.as_deref()), (None, None));
    let so_far = runs(&s);
    assert_eq!(after(&so_far[1]["argv"], "-m").as_deref(), Some("gpt-6-sol"));
    let codex_c: Vec<String> = so_far[1]["argv"].as_array().unwrap().iter().filter_map(Value::as_str).map(str::to_owned).collect();
    assert!(codex_c.contains(&"model_reasoning_effort=\"high\"".to_owned()), "{codex_c:?}");
    assert_eq!(after(&so_far[2]["argv"], "--model"), None);
    assert_eq!(after(&so_far[2]["argv"], "--effort"), None);

    // An effort the model does not take: refused, with the ones it does.
    let refused = c
        .call::<_, SessionSent>(
            "sessions.send",
            &json!({"id": first.session.id, "prompt": "x", "agent": "codex", "model": "gpt-5.6-luna", "effort": "ultra"}),
        )
        .unwrap_err();
    assert!(refused.to_string().contains("gpt-5.6-luna does not support effort ultra; choose one of: low, medium, high, xhigh, max"), "{refused}");
    // A Codex model the CLI does not list: a warning; any full Claude name is fine.
    let hidden = send(&c, json!({"id": first.session.id, "prompt": "y", "agent": "codex", "model": "gpt-reserve"}));
    assert_eq!(hidden.warnings, ["codex does not list the model gpt-reserve (`craftcrew agents models codex`); it is sent as given"]);
    done(&c, &hidden.task.id);
    let full = send(&c, json!({"id": first.session.id, "prompt": "z", "agent": "claude", "model": "claude-opus-4-6-20260101", "effort": "max"}));
    assert!(full.warnings.is_empty(), "{:?}", full.warnings);
    let t = done(&c, &full.task.id);

    // `craftcrew continue` keeps the task's model and effort, or takes others.
    s.ok(&["continue", &t.summary.id, "Go on"]);
    s.ok(&["continue", &t.summary.id, "Faster", "--effort", "low"]);
    let runs = runs(&s);
    let n = runs.len();
    assert_eq!(
        (after(&runs[n - 2]["argv"], "--model").as_deref(), after(&runs[n - 2]["argv"], "--effort").as_deref()),
        (Some("claude-opus-4-6-20260101"), Some("max"))
    );
    assert_eq!(after(&runs[n - 1]["argv"], "--effort").as_deref(), Some("low"));
}

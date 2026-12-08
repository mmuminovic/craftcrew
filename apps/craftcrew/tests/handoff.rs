//! A session's video hand-off over IPC (`sessions.handoff`, `sessions.get`): the clips its
//! `handoff.md` asks for, the takes counted in `assets/takes/`, "Continue with these takes" for
//! what the last message has not seen, and a session that hands nothing over. The fake `claude`
//! answers; nothing is generated anywhere.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use common::{Sandbox, sandbox_with_apps};
use craftcrew_ipc::Client;
use craftcrew_proto::handoff::{HandoffState, SessionHandoff};
use craftcrew_proto::ipc::{SessionInfo, SessionSent, TaskInfo};
use craftcrew_proto::{CraftApp, TaskState};
use craftcrew_testkit::make_fake_app_bundle;
use serde_json::json;

const HANDOFF: &str = "# Hand-off\n\nMake each clip in your video tool and put it in `assets/takes/`, named as its section.\n\n\
    ## clip01 — the pour (6 s, 9:16)\nModel and settings: your model, 6 s, 9:16. Start frame: `assets/keyframes/clip01.png`.\n\n\
    ```prompt\nThe hand tilts the bottle; the liquid falls in one stream.\n```\n\n\
    ## clip02 — the smile (4 s, 9:16)\n\n```prompt\nShe looks up and smiles; the camera holds.\n```\n\n\
    ## Labels\nEach platform's AI label at upload.\n";

fn daemon(s: &Sandbox) -> Client {
    s.craftcrew(&["daemon", "--stop"]);
    let out = s.command(&["daemon"]).env("FAKE_DELAY_MS", "50").output().unwrap();
    assert!(out.status.success(), "{out:?}");
    Client::connect(&s.socket()).unwrap().with_timeout(Duration::from_secs(60))
}

fn handoff(c: &Client, id: &str) -> Option<SessionHandoff> {
    c.call("sessions.handoff", &json!({"id": id})).unwrap()
}

/// Sends a message and waits for its end; the session's id and folder.
fn message(c: &Client, s: &Sandbox, id: Option<&str>, prompt: &str) -> (String, PathBuf) {
    let sent: SessionSent = c.call("sessions.send", &json!({"id": id, "prompt": prompt, "agent": "claude", "mode": "single"})).unwrap();
    let started = Instant::now();
    loop {
        let t: TaskInfo = c.call("tasks.get", &json!({"id": sent.task.id})).unwrap();
        if t.summary.state.is_terminal() {
            assert_eq!(t.summary.state, TaskState::Done, "{:?}", t.error);
            break;
        }
        assert!(started.elapsed() < Duration::from_secs(30), "{:?}", t.summary.state);
        std::thread::sleep(Duration::from_millis(20));
    }
    let folder = s.workspace().join("sessions").join(&sent.session.id);
    (sent.session.id, folder)
}

fn put(folder: &Path, name: &str) {
    let file = folder.join("assets/takes").join(name);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, b"not really a clip").unwrap();
}

fn sandbox() -> Sandbox {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::FilmCraft, "0.6.0").unwrap();
    s
}

#[test]
fn a_session_without_a_hand_off_has_none() {
    let s = sandbox();
    let c = daemon(&s);
    let (id, folder) = message(&c, &s, None, "Write the script");
    assert_eq!(handoff(&c, &id), None);
    let info: serde_json::Value = c.call("sessions.get", &json!({"id": id})).unwrap();
    assert!(info.get("handoff").is_none(), "{info}");
    // A hand-off for people only (nothing to generate) is not one either.
    std::fs::write(folder.join("work/handoff.md"), "# Hand-off\n\nSend the brief to the creator; the footage goes into `raw/`.\n").unwrap();
    assert_eq!(handoff(&c, &id), None);
    assert!(!folder.join("assets/takes").exists(), "no inbox is made for it");
    let missing = c.call::<_, Option<SessionHandoff>>("sessions.handoff", &json!({"id": "nope"})).unwrap_err();
    assert!(missing.to_string().contains("nope"), "{missing}");
}

#[test]
fn takes_are_counted_and_new_ones_offer_to_continue() {
    let s = sandbox();
    let c = daemon(&s);
    let (id, folder) = message(&c, &s, None, "Write the prompts for the two clips");
    // What the agent of that message would have written.
    std::fs::write(folder.join("work/handoff.md"), HANDOFF).unwrap();

    // Waiting, with what the window needs for "Copy prompt" and "Reveal folder".
    let h = handoff(&c, &id).unwrap();
    assert_eq!((h.state, h.status.as_str(), h.expected, h.received), (HandoffState::Waiting, "Waiting for your clips (0 of 2)", 2, 0));
    assert_eq!(h.clips.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), ["clip01", "clip02"]);
    assert_eq!(h.clips[0].prompt, "The hand tilts the bottle; the liquid falls in one stream.");
    assert_eq!(h.clips[0].title, "the pour (6 s, 9:16)");
    assert!(h.clips[0].notes.as_deref().unwrap().contains("Start frame"), "{:?}", h.clips[0]);
    let inbox = folder.join("assets/takes");
    assert_eq!(Path::new(&h.inbox).canonicalize().unwrap(), inbox.canonicalize().unwrap());
    assert!(inbox.is_dir(), "the inbox is made, so it can be shown");
    assert_eq!(Path::new(h.file.as_deref().unwrap()).canonicalize().unwrap(), folder.join("work/handoff.md").canonicalize().unwrap());
    assert_eq!(h.continue_message, None);
    // The same with the session.
    let info: SessionInfo = c.call("sessions.get", &json!({"id": id})).unwrap();
    assert_eq!(info.handoff, Some(h));

    // The user brings two takes of the first clip; a download still under way does not count.
    std::thread::sleep(Duration::from_millis(30));
    put(&folder, "clip01.mp4");
    put(&folder, "clip01_takeB.mp4");
    put(&folder, "clip02.mp4.crdownload");
    let h = handoff(&c, &id).unwrap();
    assert_eq!((h.state, h.status.as_str(), h.received), (HandoffState::NewTakes, "2 new clips in assets/takes (1 of 2)", 1));
    assert_eq!(h.clips[0].takes, ["clip01.mp4", "clip01_takeB.mp4"]);
    assert_eq!(h.new_takes, ["clip01.mp4", "clip01_takeB.mp4"]);
    let go_on = h.continue_message.expect("Continue with these takes");
    assert!(
        go_on.starts_with("Continue with these takes.") && go_on.contains("`clip01_takeB.mp4`") && go_on.contains("Still to come: clip02"),
        "{go_on}"
    );

    // "Continue with these takes" is that message, sent like any other; it has then seen them.
    std::thread::sleep(Duration::from_millis(30));
    message(&c, &s, Some(&id), &go_on);
    let h = handoff(&c, &id).unwrap();
    assert_eq!((h.state, h.status.as_str(), h.continue_message.as_deref()), (HandoffState::Waiting, "Waiting for your clips (1 of 2)", None));
    assert!(h.new_takes.is_empty());
    assert_eq!(h.clips[0].takes.len(), 2, "the takes stay where the user put them");

    // The last clip comes: new again, only that one; then seen, and nothing is left to wait for.
    std::thread::sleep(Duration::from_millis(30));
    put(&folder, "clip02.mov");
    let h = handoff(&c, &id).unwrap();
    assert_eq!((h.state, h.status.as_str()), (HandoffState::NewTakes, "1 new clip in assets/takes (2 of 2)"));
    assert_eq!(h.new_takes, ["clip02.mov"]);
    let go_on = h.continue_message.unwrap();
    assert!(!go_on.contains("Still to come"), "{go_on}");
    std::thread::sleep(Duration::from_millis(30));
    message(&c, &s, Some(&id), &go_on);
    let h = handoff(&c, &id).unwrap();
    assert_eq!((h.state, h.status.as_str(), h.received), (HandoffState::Complete, "All 2 clips are in", 2));
}

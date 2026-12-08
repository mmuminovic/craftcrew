//! A session's narrator end to end: chosen with the first message (or `sessions.set_narrator`,
//! `craftcrew session narrator`), it reaches the message's hub (`narrate` speaks with its voice) and
//! CraftCrew's note on the message (who speaks, as it is for that message); ElevenLabs without a
//! key is refused. Against `FakeEdge`, never the real service.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::time::{Duration, Instant};

use common::{Sandbox, sandbox_with_apps};
use craftcrew_ipc::Client;
use craftcrew_proto::ipc::{Push, SessionInfo, SessionSent, SessionSummary, TaskInfo};
use craftcrew_proto::{CraftApp, Narrator, TaskState, TtsProvider};
use craftcrew_testkit::{EDGE_HELLO_MP3, FakeEdge, make_fake_app_bundle};
use serde_json::{Value, json};

const NARRATE: &str = r#"[{"tool": "narrate", "arguments": {"text": "Hello world", "name": "intro"}}]"#;

fn vesna() -> Narrator {
    Narrator { provider: TtsProvider::Edge, voice: Some("bs-BA-VesnaNeural".into()), language: Some("bs-BA".into()) }
}

/// A sandbox with FilmCraft installed, the narrator's Edge TTS a fake one, and a daemon whose fake
/// agents call `narrate`.
fn lab() -> (Sandbox, FakeEdge, Client) {
    let (s, dir, _) = sandbox_with_apps();
    make_fake_app_bundle(&dir, CraftApp::FilmCraft, "0.4.0").unwrap();
    let edge = FakeEdge::start().unwrap();
    s.ok(&["config", "set", "narration.edge.url", &edge.url()]);
    s.ok(&["config", "set", "narration.edge.voices_url", &edge.voices_url()]);
    s.craftcrew(&["daemon", "--stop"]);
    let out = s.command(&["daemon"]).env("FAKE_MCP_CALLS", NARRATE).env("FAKE_ARGS_OUT", s.tmp.path().join("args.jsonl")).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let c = Client::connect(&s.socket()).unwrap().with_timeout(Duration::from_secs(60));
    (s, edge, c)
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
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn system(s: &Sandbox, task: &str) -> String {
    std::fs::read_to_string(s.home().join("prompts").join(format!("{task}.system.md"))).unwrap()
}

/// What the agent was sent for the message that starts with `prompt`: the prompt with CraftCrew's
/// note under it.
fn sent_with(s: &Sandbox, prompt: &str) -> String {
    let log = std::fs::read_to_string(s.tmp.path().join("args.jsonl")).unwrap_or_default();
    let found = log
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .find_map(|r| r["stdin"].as_str().filter(|x| x.starts_with(prompt)).map(str::to_owned));
    found.unwrap_or_else(|| panic!("{prompt}: {log}"))
}

#[test]
fn the_sessions_narrator_speaks_its_messages() {
    let (s, edge, c) = lab();
    let sent: SessionSent = c
        .call("sessions.send", &json!({"prompt": "A promo with a voice-over", "apps": ["filmcraft"], "mode": "single", "narrator": vesna()}))
        .unwrap();
    assert_eq!(sent.session.narrator, Some(vesna()), "a new session gets it");
    done(&c, &sent.task.id);

    // `narrate` spoke with the session's voice into the session's `assets/`.
    let folder = s.workspace().join("sessions").join(&sent.session.id);
    assert_eq!(std::fs::read(folder.join("assets/intro.wav")).unwrap(), EDGE_HELLO_MP3);
    let ssml = edge.connections()[0].ssml().unwrap().to_owned();
    assert!(ssml.contains("xml:lang='bs-BA'") && ssml.contains("(bs-BA, VesnaNeural)"), "{ssml}");
    // Who speaks is told with the message, in CraftCrew's note on it: the user may change the
    // narrator before the next one, and the conversation's instructions stay as they started.
    let text = sent_with(&s, "A promo with a voice-over");
    assert!(
        text.contains(
            "\n- The narrator of this message is Edge TTS. Use narrate only when the user asks for a voice-over or narration, never on your \
             own. Language: bs-BA, the user's choice for this session. Voice: bs-BA-VesnaNeural, the user's choice: use it (another voice \
             only for a second speaker or a quote)."
        ),
        "{text}"
    );
    assert!(!system(&s, &sent.task.id).contains("narrator of this message") && !system(&s, &sent.task.id).contains("## Narrator"));
    let info: SessionInfo = c.call("sessions.get", &json!({"id": sent.session.id})).unwrap();
    assert_eq!(info.summary.narrator, Some(vesna()));

    // Back to the settings' narrator: with a voice-over skill the note has the agent pick the
    // language and voice (the settings' voice the fallback), without one there is none.
    let pushes = Client::connect(&s.socket()).unwrap();
    let rx = pushes.subscribe().unwrap();
    let summary: SessionSummary = c.call("sessions.set_narrator", &json!({"id": sent.session.id, "narrator": null})).unwrap();
    assert_eq!(summary.narrator, None);
    let started = Instant::now();
    loop {
        match rx.recv_timeout(Duration::from_secs(5)).unwrap() {
            Push::Session(p) if p.id == sent.session.id && p.narrator.is_none() => break,
            _ => assert!(started.elapsed() < Duration::from_secs(5), "no Push::Session"),
        }
    }
    let second: SessionSent =
        c.call("sessions.send", &json!({"id": sent.session.id, "prompt": "Again", "apps": ["filmcraft"], "skills": ["promo-video"]})).unwrap();
    done(&c, &second.task.id);
    let text = sent_with(&s, "Again");
    assert!(text.contains("- The narrator of this message is Edge TTS."), "{text}");
    assert!(text.contains("Language: the one the voice-over is in"), "{text}");
    assert!(text.contains("Voice: choose the one that fits this video best"), "{text}");
    assert!(!text.contains("VesnaNeural"), "the narrator the session had before is not this message's: {text}");
    assert!(text.contains("Without voice, the settings' voice en-US-AriaNeural (or, for another language, the first voice of it) speaks."), "{text}");
    let ssml = edge.connections()[1].ssml().unwrap().to_owned();
    assert!(ssml.contains("(en-US, AriaNeural)"), "the settings' voice: {ssml}");
    let third: SessionSent =
        c.call("sessions.send", &json!({"id": sent.session.id, "prompt": "Once more", "apps": ["filmcraft"], "skills": ["brand-kit"]})).unwrap();
    done(&c, &third.task.id);
    assert!(!sent_with(&s, "Once more").contains("narrator"));

    // A narrator chosen between two messages is in the next one's note, in the same conversation.
    let guy = Narrator { provider: TtsProvider::Edge, voice: Some("en-US-GuyNeural".into()), language: Some("en-US".into()) };
    let _: SessionSummary = c.call("sessions.set_narrator", &json!({"id": sent.session.id, "narrator": guy})).unwrap();
    let fourth: SessionSent =
        c.call("sessions.send", &json!({"id": sent.session.id, "prompt": "With a man's voice", "apps": ["filmcraft"]})).unwrap();
    done(&c, &fourth.task.id);
    let text = sent_with(&s, "With a man's voice");
    assert!(text.contains("- This is message 4 of the session."), "{text}");
    assert!(text.contains("Language: en-US, the user's choice for this session. Voice: en-US-GuyNeural, the user's choice: use it"), "{text}");
    let ssml = edge.connections()[3].ssml().unwrap().to_owned();
    assert!(ssml.contains("(en-US, GuyNeural)"), "and narrate speaks with it: {ssml}");

    // ElevenLabs needs its key; an empty voice is no voice.
    let e = c.request("sessions.set_narrator", json!({"id": sent.session.id, "narrator": {"provider": "elevenlabs"}})).unwrap_err();
    assert!(e.to_string().contains("ElevenLabs has no key: add it in Settings › Narrator"), "{e}");
    let e = c.request("sessions.send", json!({"prompt": "x", "apps": ["filmcraft"], "narrator": {"provider": "elevenlabs"}})).unwrap_err();
    assert!(e.to_string().contains("ElevenLabs has no key"), "{e}");
    let e = c.request("sessions.set_narrator", json!({"id": sent.session.id, "narrator": {"provider": "edge", "voice": " "}})).unwrap_err();
    assert!(e.to_string().contains("voice is empty"), "{e}");
    let sessions: Vec<SessionSummary> = c.call("sessions.list", &Value::Null).unwrap();
    assert_eq!(sessions.len(), 1, "a refused narrator makes no session");
}

#[test]
fn the_cli_chooses_a_sessions_narrator() {
    let (s, _edge, c) = lab();
    let sent: SessionSent = c.call("sessions.send", &json!({"prompt": "A promo", "apps": ["filmcraft"], "mode": "single"})).unwrap();
    assert_eq!(sent.session.narrator, None);
    done(&c, &sent.task.id);
    let id = sent.session.id.as_str();

    let out = s.ok(&["session", "narrator", id, "edge", "--voice", "hr-HR-GabrijelaNeural", "--language", "hr-HR"]);
    assert!(out.contains("narrator Edge TTS, voice hr-HR-GabrijelaNeural, language hr-HR from its next message on"), "{out}");
    let list: Vec<SessionSummary> = serde_json::from_str(&s.ok(&["session", "list", "--json"])).unwrap();
    assert_eq!(list[0].narrator.as_ref().and_then(|n| n.voice.as_deref()), Some("hr-HR-GabrijelaNeural"));

    assert!(s.ok(&["session", "narrator", id, "default"]).contains("the narrator of the settings"));
    let list: Vec<SessionSummary> = serde_json::from_str(&s.ok(&["session", "list", "--json"])).unwrap();
    assert_eq!(list[0].narrator, None);
    assert!(!s.craftcrew(&["session", "narrator", id, "polly"]).status.success());
    assert!(!s.craftcrew(&["session", "narrator", id, "default", "--voice", "x"]).status.success());
    let out = s.craftcrew(&["session", "narrator", id, "elevenlabs"]);
    assert!(String::from_utf8_lossy(&out.stderr).contains("ElevenLabs has no key"), "{out:?}");

    s.ok(&["session", "send", "--id", id, "--app", "filmcraft", "--narrator", "edge", "--voice", "bs-BA-VesnaNeural", "--detach", "Now in Bosnian"]);
    let list: Vec<SessionSummary> = serde_json::from_str(&s.ok(&["session", "list", "--json"])).unwrap();
    assert_eq!(list[0].narrator, Some(Narrator { provider: TtsProvider::Edge, voice: Some("bs-BA-VesnaNeural".into()), language: None }));
    assert!(!s.craftcrew(&["session", "send", "--id", id, "--voice", "x", "Hi"]).status.success(), "--voice needs --narrator");
}

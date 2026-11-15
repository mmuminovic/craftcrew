//! A session's narrator with `egui_kittest`: the "Narrator · …" button by the prompt, its panel
//! (default, provider, language, voice, preview), a new session's choice sent with its first
//! message and an open session's sent at once. Against a fake daemon.

// Tests: unwrapping and panicking on failure is fine here (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use craftcrew_ipc::{Ctx, Handler, Server};
use craftcrew_proto::ipc::PROTOCOL_VERSION;
use craftcrew_proto::{Narrator, TtsProvider};
use craftcrew_ui_egui::CraftCrewApp;
use craftcrew_ui_egui::link::{DaemonLink, LinkConfig};
use craftcrew_ui_egui::prompt_bar::SEND_KEYS;
use craftcrew_ui_egui::state::{Screen, UiState};
use egui::accesskit::Role;
use egui_kittest::kittest::{By, NodeT as _, Queryable as _};
use egui_kittest::{Harness, Node};
use serde_json::{Value, json};

fn harness(app: CraftCrewApp) -> Harness<'static, CraftCrewApp> {
    Harness::builder().with_size(egui::vec2(1280.0, 860.0)).build_ui_state(
        |ui, app: &mut CraftCrewApp| {
            app.logic(ui.ctx());
            app.ui(ui);
        },
        app,
    )
}

fn until(h: &mut Harness<'static, CraftCrewApp>, what: &str, done: impl Fn(&CraftCrewApp) -> bool) {
    let started = Instant::now();
    loop {
        h.step();
        if done(h.state()) {
            h.run_steps(2);
            return;
        }
        assert!(started.elapsed() < Duration::from_secs(10), "{what}: {:?}", h.state().state.sessions.message);
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn summary(id: &str, narrator: &Value) -> Value {
    json!({"id": id, "title": "Promo", "workdir": format!("/tmp/none/sessions/{id}"), "created_at": 0, "updated_at": 1_000,
        "message_count": 0, "state": null, "agent": "claude", "mode": "single", "narrator": narrator})
}

fn voice(id: &str, name: &str, locale: &str, gender: &str) -> Value {
    json!({"id": id, "name": name, "locale": locale, "languages": [locale], "gender": gender})
}

#[derive(Clone, Default)]
struct FakeDaemon {
    calls: Arc<Mutex<Vec<(String, Value)>>>,
    /// The narrator of session `s1`.
    narrator: Arc<Mutex<Value>>,
}

impl FakeDaemon {
    fn calls(&self, method: &str) -> Vec<Value> {
        self.calls.lock().unwrap().iter().filter(|(m, _)| m == method).map(|(_, p)| p.clone()).collect()
    }
}

impl Handler for FakeDaemon {
    fn handle(&self, _: &mut Ctx, method: &str, params: Value) -> Result<Value, String> {
        self.calls.lock().unwrap().push((method.to_owned(), params.clone()));
        let narrator = self.narrator.lock().unwrap().clone();
        match method {
            "hello" => Ok(json!({"protocol": PROTOCOL_VERSION, "version": "test", "pid": 1})),
            "tasks.list" | "approvals.list" | "tasks.events" | "skills.list" => Ok(json!([])),
            "apps.list" => Ok(json!([{"app": "filmcraft", "state": "not_running", "installed": true, "path": "/Applications/FilmCraft.app",
                "version": "0.4.0", "running": false, "pid": null, "control_port": null, "channel": "no_answer"}])),
            "doctor" => Ok(json!({"agents": [], "apps": [], "updates": [], "shell_api_vars": [], "daemon_api_vars": []})),
            "sessions.list" => Ok(json!([summary("s1", &narrator)])),
            "sessions.get" => {
                let mut info = summary("s1", &narrator);
                info["messages"] = json!([]);
                Ok(info)
            }
            "sessions.send" => Ok(json!({"session": summary("s3", &params["narrator"]),
                "task": {"id": "t9", "kind": "agent", "state": "queued", "apps": ["filmcraft"], "agent": "claude", "permission": "standard",
                    "title": "A promo", "created_at": 0, "started_at": null, "finished_at": null, "session": "s3"}})),
            "sessions.set_narrator" => {
                *self.narrator.lock().unwrap() = params["narrator"].clone();
                Ok(summary("s1", &params["narrator"]))
            }
            "tts.status" => Ok(json!({
                "default_provider": "edge",
                "edge": {"voice": "bs-BA-VesnaNeural", "language": "bs-BA", "problem": null},
                "elevenlabs": {"key_set": false, "key_masked": null, "voice": null, "voice_name": null, "model": "eleven_multilingual_v2",
                    "language": null, "credits": null, "problem": null},
            })),
            "tts.voices" => Ok(json!([
                voice("bs-BA-VesnaNeural", "Vesna", "bs-BA", "Female"),
                voice("bs-BA-GoranNeural", "Goran", "bs-BA", "Male"),
                voice("hr-HR-GabrijelaNeural", "Gabrijela", "hr-HR", "Female"),
            ])),
            "tts.languages" => {
                Ok(json!([{"code": "bs-BA", "name": "Bosnian (Bosnia and Herzegovina)"}, {"code": "hr-HR", "name": "Croatian (Croatia)"}]))
            }
            "tts.preview" => Ok(json!({"file": "/h/cache/tts/preview/preview.wav", "sample": false})),
            _ => Err(format!("unknown method {method}")),
        }
    }
}

fn start(daemon: &FakeDaemon) -> (Harness<'static, CraftCrewApp>, craftcrew_ipc::ServerHandle, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("craftcrew.sock");
    let server = Server::bind(&socket).unwrap();
    let handle = server.handle();
    let served = daemon.clone();
    std::thread::spawn(move || server.run(served));
    let link =
        DaemonLink::spawn(LinkConfig { socket, client: "test".into(), starter: None, retry: Duration::from_millis(50) }, egui::Context::default());
    let state = UiState { screen: Screen::Sessions, ..UiState::default() };
    let mut h = harness(CraftCrewApp::new(state).with_link(link));
    until(&mut h, "the list", |a| a.state.sessions.list.is_some() && a.state.prompt.seeded);
    (h, handle, dir)
}

/// The button whose label contains `text`.
fn button<'a>(h: &'a Harness<'static, CraftCrewApp>, text: &'a str) -> Node<'a> {
    h.query_all(By::new().role(Role::Button).label_contains(text)).next().unwrap_or_else(|| panic!("no button with {text:?}"))
}

fn combo<'a>(h: &'a Harness<'static, CraftCrewApp>, value: &str) -> Node<'a> {
    h.query_all_by_role(Role::ComboBox).find(|n| n.accesskit_node().value().as_deref() == Some(value)).unwrap()
}

#[test]
fn a_new_session_sends_its_narrator_with_the_first_message() {
    let daemon = FakeDaemon::default();
    let (mut h, handle, _dir) = start(&daemon);

    // The voices are asked for only when the panel opens.
    assert!(daemon.calls("tts.status").is_empty());
    h.get_by_role_and_label(Role::Button, "Narrator · default").click();
    until(&mut h, "voices", |a| a.state.settings.narrator.status.is_some() && !a.state.settings.narrator.voices.is_empty());
    let use_default = h.get_by_role_and_label(Role::CheckBox, "Use the default (Edge · Vesna)");
    assert_eq!(use_default.accesskit_node().toggled(), Some(egui::accesskit::Toggled::True));
    use_default.click();
    h.run_steps(2);
    assert_eq!(
        h.state().state.sessions.new_narrator,
        Some(Narrator { provider: TtsProvider::Edge, voice: Some("bs-BA-VesnaNeural".into()), language: Some("bs-BA".into()) })
    );
    button(&h, "Narrator · Edge · Vesna");

    // ElevenLabs has no key: it cannot be chosen, and says why.
    assert!(h.get_by_role_and_label(Role::Button, "ElevenLabs").accesskit_node().is_disabled());
    h.get_by_label("ElevenLabs needs a key (Settings › Narrator)");

    // Another voice of the language.
    combo(&h, "Vesna · female").click();
    h.run_steps(2);
    assert!(h.query_all_by_label("Gabrijela · female").next().is_none(), "only Bosnian voices");
    h.get_by_label("Goran · male").click();
    h.run_steps(2);
    assert_eq!(h.state().state.sessions.new_narrator.as_ref().and_then(|n| n.voice.as_deref()), Some("bs-BA-GoranNeural"));

    // A preview from the panel.
    h.get_by_role_and_label(Role::Button, "▶ Preview").click();
    until(&mut h, "preview", |_| !daemon.calls("tts.preview").is_empty());
    assert_eq!(daemon.calls("tts.preview")[0], json!({"provider": "edge", "voice": "bs-BA-GoranNeural", "language": "bs-BA", "text": null}));

    // The first message carries it; the next new session starts from the default again.
    h.state_mut().state.prompt.text = "A promo with a voice-over".into();
    h.run_steps(2);
    h.get_by_role_and_label(Role::Button, &format!("Send  {SEND_KEYS}")).click();
    until(&mut h, "sent", |_| !daemon.calls("sessions.send").is_empty());
    assert_eq!(daemon.calls("sessions.send")[0]["narrator"], json!({"provider": "edge", "voice": "bs-BA-GoranNeural", "language": "bs-BA"}));
    until(&mut h, "opened", |a| a.state.sessions.open.is_some());
    assert_eq!(h.state().state.sessions.new_narrator, None);
    handle.stop();
}

#[test]
fn an_open_session_shows_and_changes_its_narrator() {
    let daemon =
        FakeDaemon { narrator: Arc::new(Mutex::new(json!({"provider": "edge", "voice": "hr-HR-GabrijelaNeural"}))), ..FakeDaemon::default() };
    let (mut h, handle, _dir) = start(&daemon);
    h.state_mut().state.sessions.open = Some("s1".into());
    until(&mut h, "s1", |a| a.state.sessions.view.as_ref().is_some_and(|v| v.id() == "s1"));
    // The session's settings name its narrator; a click opens its choices.
    h.get_by_role_and_label(Role::Button, "Session settings").click();
    h.run_steps(3);
    button(&h, "Edge · Gabrijela").click();
    until(&mut h, "voices", |a| !a.state.settings.narrator.voices.is_empty());
    combo(&h, "Gabrijela · female");

    // Back to the default: sent at once.
    h.get_by_role_and_label(Role::CheckBox, "Use the default (Edge · Vesna)").click();
    until(&mut h, "set", |_| !daemon.calls("sessions.set_narrator").is_empty());
    assert_eq!(daemon.calls("sessions.set_narrator")[0], json!({"id": "s1", "narrator": null}));
    handle.stop();
}

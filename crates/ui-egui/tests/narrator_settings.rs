//! The Settings screen's Narrator section with `egui_kittest`, linked to a fake daemon that answers
//! `tts.*` like `craftcrew daemon` (and keeps `narration.*` in its config).

// Tests: unwrapping and panicking on failure is fine here (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use craftcrew_ipc::{Ctx, Handler, Server};
use craftcrew_proto::TtsProvider;
use craftcrew_proto::ipc::PROTOCOL_VERSION;
use craftcrew_ui_egui::CraftCrewApp;
use craftcrew_ui_egui::link::{DaemonLink, LinkConfig};
use craftcrew_ui_egui::settings_screen::EDGE_NOTE;
use craftcrew_ui_egui::state::{Screen, UiState};
use egui::accesskit::Role;
use egui_kittest::kittest::{By, NodeT as _, Queryable as _};
use egui_kittest::{Harness, Node};
use serde_json::{Value, json};

const GOOD_KEY: &str = "sk_good0narrator0key0for0tests0a1b2";

fn harness(app: CraftCrewApp) -> Harness<'static, CraftCrewApp> {
    Harness::builder().with_size(egui::vec2(1400.0, 3200.0)).build_ui_state(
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
        assert!(started.elapsed() < Duration::from_secs(10), "{what}: {:?}", h.state().state.settings.narrator.messages);
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[derive(Clone, Default)]
struct FakeDaemon {
    asked: Arc<Mutex<Vec<(String, Value)>>>,
    config: Arc<Mutex<Value>>,
    key_set: Arc<Mutex<bool>>,
}

impl FakeDaemon {
    fn last(&self, method: &str) -> Option<Value> {
        self.asked.lock().unwrap().iter().rev().find(|(m, _)| m == method).map(|(_, p)| p.clone())
    }

    fn all(&self, method: &str) -> Vec<Value> {
        self.asked.lock().unwrap().iter().filter(|(m, _)| m == method).map(|(_, p)| p.clone()).collect()
    }

    fn status(&self) -> Value {
        let key_set = *self.key_set.lock().unwrap();
        let config = self.config.lock().unwrap();
        json!({
            "default_provider": config["narration"]["provider"],
            "edge": {"voice": config["narration"]["edge"]["voice"], "language": config["narration"]["edge"]["language"], "problem": null},
            "elevenlabs": {
                "key_set": key_set, "key_masked": if key_set { json!("sk_…a1b2") } else { json!(null) },
                "voice": null, "voice_name": null, "model": "eleven_multilingual_v2", "language": null,
                "credits": if key_set { json!({"used": 87_655, "limit": 100_000, "resets_at_ms": null}) } else { json!(null) },
                "problem": null,
            },
        })
    }
}

fn voice(id: &str, name: &str, locale: Option<&str>, languages: &[&str], gender: &str) -> Value {
    json!({"id": id, "name": name, "locale": locale, "languages": languages, "gender": gender, "description": "calm"})
}

fn put(config: &mut Value, key: &str, value: Value) {
    let parts: Vec<&str> = key.split('.').collect();
    let (last, parents) = parts.split_last().unwrap();
    let mut table = config;
    for p in parents {
        table = table.as_object_mut().unwrap().entry(*p).or_insert_with(|| json!({}));
    }
    table[*last] = value;
}

impl Handler for FakeDaemon {
    fn handle(&self, _: &mut Ctx, method: &str, params: Value) -> Result<Value, String> {
        self.asked.lock().unwrap().push((method.to_owned(), params.clone()));
        let provider = params["provider"].as_str().unwrap_or("edge");
        match method {
            "hello" => Ok(json!({"protocol": PROTOCOL_VERSION, "version": "test", "pid": 1})),
            "tasks.list" | "apps.list" | "skills.list" => Ok(json!([])),
            "doctor" => Ok(json!({"agents": [], "apps": [], "updates": [], "shell_api_vars": [], "daemon_api_vars": []})),
            "config.all" => Ok(json!({"path": "/h/config.toml", "config": self.config.lock().unwrap().clone()})),
            "agents.limits" => Ok(json!([])),
            "config.set" => {
                let (key, value) = (params["key"].as_str().unwrap(), params["value"].as_str().unwrap());
                let parsed: Value = serde_json::from_str(value).unwrap_or_else(|_| json!(value));
                put(&mut self.config.lock().unwrap(), key, parsed);
                Ok(json!({"value": value}))
            }
            "tts.status" => Ok(self.status()),
            "tts.voices" if provider == "edge" => Ok(json!([
                voice("bs-BA-VesnaNeural", "Vesna", Some("bs-BA"), &["bs-BA"], "Female"),
                voice("hr-HR-GabrijelaNeural", "Gabrijela", Some("hr-HR"), &["hr-HR"], "Female"),
                voice("hr-HR-SreckoNeural", "Srecko", Some("hr-HR"), &["hr-HR"], "Male"),
                voice("en-US-AriaNeural", "Aria", Some("en-US"), &["en-US"], "Female"),
            ])),
            "tts.voices" if *self.key_set.lock().unwrap() => Ok(json!([
                voice("21m00Tcm4TlvDq8ikWAM", "Rachel", None, &["en", "bs"], "Female"),
                voice("pNInz6obpgDQGcFmaJgB", "Adam", None, &["en"], "Male"),
            ])),
            "tts.models" if *self.key_set.lock().unwrap() => {
                Ok(json!([{"id": "eleven_multilingual_v2", "name": "Eleven Multilingual v2", "languages": [{"code": "en", "name": "English"}]}]))
            }
            "tts.voices" | "tts.models" => Err("there is no ElevenLabs API key: add it in Settings › Narrator".into()),
            "tts.languages" if provider == "edge" => Ok(json!([
                {"code": "bs-BA", "name": "Bosnian (Bosnia and Herzegovina)"},
                {"code": "en-US", "name": "English (United States)"},
                {"code": "hr-HR", "name": "Croatian (Croatia)"},
            ])),
            "tts.languages" => Ok(json!([{"code": "en", "name": "English"}, {"code": "bs", "name": "Bosnian"}])),
            "tts.set_key" if params["key"] == GOOD_KEY => {
                *self.key_set.lock().unwrap() = true;
                Ok(self.status())
            }
            "tts.set_key" => Err("ElevenLabs refused the key: it was not saved; check that you copied all of it".into()),
            "tts.clear_key" => {
                *self.key_set.lock().unwrap() = false;
                Ok(self.status())
            }
            "tts.preview" => Ok(json!({"file": "/h/cache/tts/preview/preview.wav", "sample": false})),
            "tts.preview_stop" => Ok(json!({"stopped": true})),
            other => Err(format!("unknown method \"{other}\"")),
        }
    }
}

struct Lab {
    h: Harness<'static, CraftCrewApp>,
    daemon: FakeDaemon,
    stop: craftcrew_ipc::ServerHandle,
    _dir: tempfile::TempDir,
}

fn lab() -> Lab {
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("craftcrew.sock");
    let server = Server::bind(&socket).unwrap();
    let stop = server.handle();
    let daemon = FakeDaemon {
        config: Arc::new(Mutex::new(json!({
            "default_agent": "claude", "default_permission": "standard",
            "narration": {
                "provider": "edge", "max_chars": 5000,
                "edge": {"language": "bs-BA", "voice": "bs-BA-VesnaNeural", "rate": "+0%", "pitch": "+0Hz"},
                "elevenlabs": {"model": "eleven_multilingual_v2", "voice": "", "voice_name": "", "language": "", "speed": 1.0, "stability": 0.5, "similarity": 0.75},
            },
        }))),
        ..FakeDaemon::default()
    };
    let served = daemon.clone();
    std::thread::spawn(move || server.run(served));
    let link =
        DaemonLink::spawn(LinkConfig { socket, client: "test".into(), starter: None, retry: Duration::from_millis(50) }, egui::Context::default());
    let mut h = harness(CraftCrewApp::new(UiState::default()).with_link(link));
    until(&mut h, "connected", |a| a.state.connection.is_connected());
    h.state_mut().state.screen = Screen::Settings;
    until(&mut h, "narrator", |a| {
        let n = &a.state.settings.narrator;
        a.state.settings.config.is_some()
            && n.status.is_some()
            && n.voices.contains_key(&TtsProvider::Edge)
            && n.languages.contains_key(&TtsProvider::Edge)
    });
    Lab { h, daemon, stop, _dir: dir }
}

/// The list showing `value`.
fn combo<'a>(h: &'a Harness<'static, CraftCrewApp>, value: &str) -> Node<'a> {
    h.query_all_by_role(Role::ComboBox).find(|n| n.accesskit_node().value().as_deref() == Some(value)).unwrap_or_else(|| {
        let shown: Vec<String> = h.query_all_by_role(Role::ComboBox).filter_map(|n| n.accesskit_node().value()).collect();
        panic!("no list shows {value:?}; there are {shown:?}")
    })
}

fn click(h: &mut Harness<'static, CraftCrewApp>, node: impl for<'a> Fn(&'a Harness<'static, CraftCrewApp>) -> Node<'a>) {
    node(h).scroll_to_me();
    // A scroll is animated over a few frames.
    h.run_steps(8);
    node(h).click();
    h.run_steps(2);
}

fn edge_sample<'a>(h: &'a Harness<'static, CraftCrewApp>) -> Node<'a> {
    h.query_all_by_role(Role::TextInput).find(|n| n.accesskit_node().placeholder() == Some("Hello, I will be the narrator of your video.")).unwrap()
}

fn key_field<'a>(h: &'a Harness<'static, CraftCrewApp>) -> Node<'a> {
    h.query_all_by_role(Role::PasswordInput).next().unwrap_or_else(|| panic!("no password field: {:?}", labels(h)))
}

fn labels(h: &Harness<'static, CraftCrewApp>) -> Vec<String> {
    h.query_all(By::new()).filter_map(|n| n.accesskit_node().label()).collect()
}

#[test]
fn the_section_draws_and_a_language_filters_the_voices() {
    let mut lab = lab();
    let h = &mut lab.h;
    h.get_by_label("Narrator");
    h.get_by_label("Edge TTS");
    h.get_by_label(EDGE_NOTE);
    h.get_by_label("Default narrator");
    combo(h, "Bosnian (Bosnia and Herzegovina) · bs-BA");
    combo(h, "Vesna · female");

    // The voices of Bosnian only.
    click(h, |h| combo(h, "Vesna · female"));
    let shown = labels(h);
    assert!(shown.iter().any(|l| l == "Vesna · female"), "{shown:?}");
    assert!(!shown.iter().any(|l| l.starts_with("Gabrijela") || l.starts_with("Aria")), "{shown:?}");
    h.key_press(egui::Key::Escape);
    h.run_steps(2);

    // Croatian: saved, with a Croatian voice; then the list has Croatian voices only.
    click(h, |h| combo(h, "Bosnian (Bosnia and Herzegovina) · bs-BA"));
    click(h, |h| h.get_by_label("Croatian (Croatia) · hr-HR"));
    let daemon = lab.daemon.clone();
    until(h, "language", |_| daemon.all("config.set").len() >= 2);
    // Each request goes on a thread of its own: they may arrive in either order.
    let sets = lab.daemon.all("config.set");
    assert!(sets.contains(&json!({"key": "narration.edge.language", "value": "hr-HR"})), "{sets:?}");
    assert!(sets.contains(&json!({"key": "narration.edge.voice", "value": "hr-HR-GabrijelaNeural"})), "{sets:?}");
    until(h, "reloaded", |a| a.state.settings.text("narration.edge.voice") == Some("hr-HR-GabrijelaNeural"));
    click(h, |h| combo(h, "Gabrijela · female"));
    let shown = labels(h);
    assert!(shown.iter().any(|l| l == "Srecko · male") && !shown.iter().any(|l| l == "Vesna · female"), "{shown:?}");
    // Clicking into the filter and typing keeps the list open.
    let filter = |h: &Harness<'static, CraftCrewApp>| {
        h.query_all_by_role(Role::TextInput)
            .any(|n| n.accesskit_node().placeholder() == Some("Type to filter") || n.accesskit_node().value().as_deref() == Some("sre"))
    };
    h.query_all_by_role(Role::TextInput).find(|n| n.accesskit_node().placeholder() == Some("Type to filter")).unwrap().click();
    h.run_steps(2);
    assert!(filter(h), "the list stayed open: {:?}", labels(h));
    h.query_all_by_role(Role::TextInput).find(|n| n.accesskit_node().placeholder() == Some("Type to filter")).unwrap().type_text("sre");
    h.run_steps(2);
    let shown = labels(h);
    assert!(filter(h) && shown.iter().any(|l| l == "Srecko · male"), "{shown:?}");
    assert!(!shown.iter().any(|l| l == "Gabrijela · female"), "filtered: {shown:?}");
    click(h, |h| h.get_by_label("Srecko · male"));
    assert!(!filter(h), "a pick closes the list");
    until(h, "voice", |_| daemon.last("config.set").is_some_and(|p| p["value"] == "hr-HR-SreckoNeural"));

    // The default narrator.
    click(h, |h| h.get_by_role_and_label(Role::Button, "ElevenLabs"));
    until(h, "provider", |_| daemon.last("config.set").is_some_and(|p| p["key"] == "narration.provider"));
    assert_eq!(lab.daemon.last("config.set").unwrap(), json!({"key": "narration.provider", "value": "elevenlabs"}));

    // Preview with the sample text.
    click(h, edge_sample);
    edge_sample(h).type_text("Dobar dan");
    h.run_steps(2);
    let previews: Vec<Node<'_>> = h.query_all_by_role_and_label(Role::Button, "Preview").collect();
    let top = previews.into_iter().min_by(|a, b| a.rect().top().total_cmp(&b.rect().top())).unwrap();
    top.click();
    until(h, "preview", |_| daemon.last("tts.preview").is_some());
    assert_eq!(
        lab.daemon.last("tts.preview").unwrap(),
        json!({"provider": "edge", "voice": "hr-HR-SreckoNeural", "language": "hr-HR", "text": "Dobar dan"})
    );
    h.run_steps(2);
    assert_eq!(h.query_all_by_label("Speaking the preview…").count(), 1, "said beside Edge's Preview only");
    lab.stop.stop();
}

#[test]
fn the_elevenlabs_key_is_checked_masked_and_removed() {
    let mut lab = lab();
    let h = &mut lab.h;
    // No key: a password field.
    h.get_by_label("Get a key");
    assert!(!lab.daemon.all("tts.voices").iter().any(|p| p["provider"] == "elevenlabs"), "no lists asked without a key");
    // A refused key: the error under it, the field emptied, nothing saved.
    click(h, key_field);
    key_field(h).type_text("sk_wrong");
    h.run_steps(2);
    click(h, |h| h.get_by_role_and_label(Role::Button, "Save key"));
    let daemon = lab.daemon.clone();
    until(h, "refused", |a| a.state.settings.narrator.messages.get("key").is_some_and(|(ok, _)| !ok));
    assert_eq!(lab.daemon.last("tts.set_key").unwrap(), json!({"key": "sk_wrong"}));
    h.get_by_label("ElevenLabs refused the key: it was not saved; check that you copied all of it");
    assert!(h.state().state.settings.narrator.key_input.is_empty(), "the typed key left memory");

    // The right key: saved, shown only masked, with the characters left; ElevenLabs' lists come.
    click(h, key_field);
    key_field(h).type_text(GOOD_KEY);
    h.run_steps(2);
    assert!(!labels(h).iter().any(|l| l.contains(GOOD_KEY)), "the key is never drawn");
    click(h, |h| h.get_by_role_and_label(Role::Button, "Save key"));
    until(h, "saved", |a| a.state.settings.narrator.status.as_ref().is_some_and(|s| s.elevenlabs.key_set));
    assert_eq!(lab.daemon.last("tts.set_key").unwrap(), json!({"key": GOOD_KEY}));
    assert!(h.state().state.settings.narrator.key_input.is_empty());
    h.get_by_label("Key sk_…a1b2");
    h.get_by_label("Characters: 12 345 of 100 000 left");
    until(h, "lists", |a| a.state.settings.narrator.voices.contains_key(&TtsProvider::ElevenLabs));
    assert!(!labels(h).iter().any(|l| l.contains(GOOD_KEY)));
    assert!(h.query_all_by_role(Role::PasswordInput).next().is_none());

    // A voice: none yet, so a hint; its id and its name are saved.
    h.get_by_label("Choose a voice to preview and narrate.");
    click(h, |h| combo(h, "—"));
    click(h, |h| h.get_by_label("Rachel · female — calm"));
    until(h, "voice", |_| {
        let sets = daemon.all("config.set");
        ["narration.elevenlabs.voice", "narration.elevenlabs.voice_name"].iter().all(|k| sets.iter().any(|p| p["key"] == *k))
    });
    let sets = lab.daemon.all("config.set");
    assert!(sets.contains(&json!({"key": "narration.elevenlabs.voice", "value": "21m00Tcm4TlvDq8ikWAM"})), "{sets:?}");
    assert!(sets.contains(&json!({"key": "narration.elevenlabs.voice_name", "value": "Rachel"})), "{sets:?}");

    // Preview without a text: the voice's sample (no characters).
    until(h, "voice shown", |a| a.state.settings.text("narration.elevenlabs.voice") == Some("21m00Tcm4TlvDq8ikWAM"));
    let previews: Vec<Node<'_>> = h.query_all_by_role_and_label(Role::Button, "Preview").collect();
    let lowest = previews.into_iter().max_by(|a, b| a.rect().top().total_cmp(&b.rect().top())).unwrap();
    lowest.click();
    until(h, "preview", |_| daemon.last("tts.preview").is_some());
    assert_eq!(
        lab.daemon.last("tts.preview").unwrap(),
        json!({"provider": "elevenlabs", "voice": "21m00Tcm4TlvDq8ikWAM", "language": null, "text": null})
    );

    // Remove, after a confirmation.
    click(h, |h| h.get_by_role_and_label(Role::Button, "Remove"));
    assert!(lab.daemon.last("tts.clear_key").is_none(), "asks first");
    h.get_by_label(&format!("Remove the key from {}?", craftcrew_ui_egui::platform::this_computer()));
    click(h, |h| h.get_by_role_and_label(Role::Button, "Remove key"));
    until(h, "removed", |a| a.state.settings.narrator.status.as_ref().is_some_and(|s| !s.elevenlabs.key_set));
    assert!(lab.daemon.last("tts.clear_key").is_some());
    assert!(h.query_all_by_role(Role::PasswordInput).next().is_some(), "the field is back");
    lab.stop.stop();
}

#[test]
fn the_demo_shows_both_providers() {
    let mut h = harness(CraftCrewApp::demo());
    h.state_mut().state.screen = Screen::Settings;
    h.run_steps(3);
    combo(&h, "Bosnian (Bosnia and Herzegovina) · bs-BA");
    combo(&h, "Vesna · female");
    combo(&h, "Rachel · female — american, calm");
    combo(&h, "Eleven Multilingual v2");
    combo(&h, "Detect automatically");
    h.get_by_label("Key sk_…a1b2");
    h.get_by_label("Characters: 12 345 of 100 000 left · resets in 6 d");
}

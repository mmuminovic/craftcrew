//! The start of a session, with `egui_kittest` and a fake daemon: a card per intent sets the apps,
//! the mode and a template and leaves the keyboard in the composer; the intent's templates are
//! one click away under the cards, the whole list one click away in the composer's row; "Generate
//! an image" says who makes the picture here, as Options › Images does, and turns that switch on.

// Tests: unwrapping and panicking on failure is fine here (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use craftcrew_ipc::{Ctx, Handler, Server, ServerHandle};
use craftcrew_proto::ipc::PROTOCOL_VERSION;
use craftcrew_proto::{AgentKind, CraftApp, SessionMode};
use craftcrew_ui_egui::CraftCrewApp;
use craftcrew_ui_egui::intents::Intent;
use craftcrew_ui_egui::link::{DaemonLink, LinkConfig};
use craftcrew_ui_egui::prompt_bar::{self, Mode};
use craftcrew_ui_egui::state::{Screen, UiState};
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use serde_json::{Value, json};

/// The categories a daemon lists after wave 2, in its order.
const CATEGORIES: [&str; 17] = [
    "Spec ad",
    "Promo video",
    "App ads",
    "AI commercial",
    "UGC video",
    "B-roll",
    "Product scenes",
    "Posters & print",
    "Static social ads",
    "Storyboard & motion",
    "Voice-over & music",
    "Full campaigns",
    "Photo editing",
    "Video editing",
    "YouTube",
    "Explainers & demos",
    "Overlays & titles",
];

#[derive(Clone, Default)]
struct StartDaemon {
    calls: Arc<Mutex<Vec<(String, Value)>>>,
}

impl StartDaemon {
    fn calls(&self, method: &str) -> Vec<Value> {
        self.calls.lock().unwrap().iter().filter(|(m, _)| m == method).map(|(_, p)| p.clone()).collect()
    }
}

fn app(id: &str, installed: bool) -> Value {
    json!({"app": id, "state": if installed { "not_running" } else { "not_installed" }, "installed": installed,
        "path": installed.then(|| format!("/Applications/{id}.app")), "version": installed.then_some("1.0.0"), "running": false,
        "pid": null, "control_port": null, "channel": "no_answer"})
}

fn template(id: &str, name: &str, category: &str) -> Value {
    json!({"id": id, "name": name, "category": category, "description": format!("When to pick {name}."), "skills": []})
}

impl Handler for StartDaemon {
    fn handle(&self, _: &mut Ctx, method: &str, params: Value) -> Result<Value, String> {
        self.calls.lock().unwrap().push((method.to_owned(), params.clone()));
        match method {
            "hello" => Ok(json!({"protocol": PROTOCOL_VERSION, "version": "test", "pid": 1})),
            "tasks.list" | "approvals.list" | "tasks.events" | "sessions.list" | "skills.list" => Ok(json!([])),
            "apps.list" => Ok(json!([
                app("vectorcraft", true),
                app("photocraft", true),
                app("lightcraft", true),
                app("filmcraft", true),
                app("soundcraft", false)
            ])),
            // Claude has no image tool, Codex has one.
            "doctor" => Ok(json!({"agents": [], "apps": [], "updates": [], "shell_api_vars": [], "daemon_api_vars": [], "capabilities": [
                {"agent": "claude", "image": "no", "video": "no", "how": null, "reason": "Claude Code has no image tool.", "checked": "known",
                    "cli_version": null},
                {"agent": "codex", "image": "yes", "video": "no", "how": "image_gen, on the ChatGPT plan's limits", "reason": null,
                    "checked": "cli", "cli_version": "0.171.0"}]})),
            "templates.list" => {
                // One per category, and the two categories the cards list in full.
                let mut all: Vec<Value> = CATEGORIES
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| !c.ends_with("editing"))
                    .map(|(i, c)| template(&format!("t{i}"), &format!("One of {c}"), c))
                    .collect();
                all.push(template("photo-single-fix", "Fix one photo", "Photo editing"));
                all.push(template("photo-portrait-retouch", "Portrait retouch", "Photo editing"));
                for (id, name) in [
                    ("edit-talking-head-shorten-caption", "Talking head shortened and captioned"),
                    ("edit-podcast-to-shorts", "Podcast episode into short vertical clips"),
                    ("edit-reformat-finished-video", "Finished video into other formats"),
                    ("edit-clean-level-sound", "Sound of a video cleaned and leveled"),
                    ("edit-long-recording-chapters", "Long recording into chapters"),
                    ("edit-captions-for-finished-video", "Captions for a finished video"),
                ] {
                    all.push(template(id, name, "Video editing"));
                }
                Ok(json!(all))
            }
            "sessions.send" => Err("not in this test".into()),
            _ => Err(format!("unknown method {method}")),
        }
    }
}

fn until(h: &mut Harness<'static, CraftCrewApp>, what: &str, done: impl Fn(&CraftCrewApp) -> bool) {
    let started = Instant::now();
    loop {
        h.step();
        if done(h.state()) {
            h.run_steps(2);
            return;
        }
        assert!(started.elapsed() < Duration::from_secs(10), "{what}: {:#?}", h.state().state.prompt);
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// The window on the start of a new session, at `size`, once the daemon said everything.
fn start(size: egui::Vec2) -> (Harness<'static, CraftCrewApp>, StartDaemon, ServerHandle, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("craftcrew.sock");
    let server = Server::bind(&socket).unwrap();
    let handle = server.handle();
    let daemon = StartDaemon::default();
    let served = daemon.clone();
    std::thread::spawn(move || server.run(served));
    let link =
        DaemonLink::spawn(LinkConfig { socket, client: "test".into(), starter: None, retry: Duration::from_millis(50) }, egui::Context::default());
    let state = UiState { screen: Screen::Sessions, ..UiState::default() };
    let mut h = Harness::builder().with_size(size).build_ui_state(
        |ui, app: &mut CraftCrewApp| {
            app.logic(ui.ctx());
            app.ui(ui);
        },
        CraftCrewApp::new(state).with_link(link),
    );
    until(&mut h, "apps, templates and what the agents can make", |a| {
        a.state.prompt.seeded && a.state.sessions.templates.is_some() && a.state.sessions.list.is_some() && a.state.capabilities.is_some()
    });
    (h, daemon, handle, dir)
}

/// A card changes what is under it and the composer's height: a few frames until every widget
/// is where a click will find it.
fn settle(h: &mut Harness<'static, CraftCrewApp>) {
    h.run_steps(10);
}

/// Whether the keyboard is in the composer's field.
fn composer_has_the_keyboard(h: &Harness<'static, CraftCrewApp>) -> bool {
    h.ctx.memory(|m| m.has_focus(egui::Id::new(prompt_bar::FIELD)))
}

#[test]
fn a_card_sets_the_apps_the_mode_and_a_template_and_the_keyboard_is_in_the_composer() {
    let (mut h, _daemon, handle, _dir) = start(egui::vec2(1280.0, 860.0));
    // The six intents, and the explanation folded away.
    for intent in Intent::ALL {
        h.get_by_role_and_label(Role::Button, intent.title());
    }
    assert!(h.query_by_label("Each session is independent of the others.").is_none());
    assert_eq!(h.state().state.prompt_apps().len(), 4, "every installed app before a card is chosen");
    // The keyboard goes elsewhere first, so the card is what brings it back.
    h.ctx.memory_mut(|m| m.surrender_focus(egui::Id::new(prompt_bar::FIELD)));
    h.run_steps(2);
    assert!(!composer_has_the_keyboard(&h));

    // Edit a photo: LightCraft and PhotoCraft, Work, "Fix one photo".
    h.get_by_role_and_label(Role::Button, "Edit a photo").click();
    settle(&mut h);
    let s = &h.state().state;
    assert_eq!(s.prompt_apps(), [CraftApp::PhotoCraft, CraftApp::LightCraft]);
    assert_eq!(
        (prompt_bar::mode(s), s.prompt.template.as_deref(), s.sessions.intent),
        (Mode::Work, Some("photo-single-fix"), Some(Intent::EditPhoto))
    );
    assert!(composer_has_the_keyboard(&h), "ready to write");
    h.get_by_role_and_label(Role::Label, "Template: Fix one photo");
    // What goes to the daemon with the first message.
    h.state_mut().state.prompt.text = "Straighten it and warm the light".into();
    let sent = h.state().state.session_request().unwrap();
    assert_eq!((sent["apps"].clone(), sent["template"].clone()), (json!(["photocraft", "lightcraft"]), json!("photo-single-fix")));
    h.state_mut().state.prompt.text.clear();
    // The category's other template is one click away under the cards; a click on the chosen one
    // takes it off.
    h.get_by_label("Portrait retouch").click();
    h.run_steps(3);
    assert_eq!(h.state().state.prompt.template.as_deref(), Some("photo-portrait-retouch"));
    assert!(composer_has_the_keyboard(&h));
    h.get_by_label("Portrait retouch").click();
    h.run_steps(3);
    assert_eq!(h.state().state.prompt.template, None);

    // Edit a video: FilmCraft (SoundCraft is not installed), no template chosen for the user, the
    // first three of the category listed and the rest behind "All 6 templates".
    h.get_by_role_and_label(Role::Button, "Edit a video").click();
    settle(&mut h);
    let s = &h.state().state;
    assert_eq!((s.prompt_apps(), s.prompt.template.clone(), prompt_bar::mode(s)), (vec![CraftApp::FilmCraft], None, Mode::Work));
    assert!(composer_has_the_keyboard(&h));
    h.get_by_label("Finished video into other formats");
    assert!(h.query_by_label("Sound of a video cleaned and leveled").is_none() && h.query_by_label("Portrait retouch").is_none());
    // Cards, templates and "All" are in sight together, above the composer.
    let all = h.get_by_role_and_label(Role::Button, "All 6 templates").rect();
    let composer = h.state().state.composer_top.unwrap();
    assert!(all.bottom() < composer, "{all:?} above {composer}");
    h.get_by_role_and_label(Role::Button, "All 6 templates").click();
    // (The list takes its place over its first frames: the composer under it settles too.)
    h.run_steps(10);
    // The composer's list, on that category.
    h.get_by_label("Long recording into chapters").click();
    h.run_steps(3);
    assert_eq!(h.state().state.prompt.template.as_deref(), Some("edit-long-recording-chapters"));
    // The chosen one is in sight under the cards, whichever it is.
    h.get_by_label("Long recording into chapters");

    // An ad: every installed app, a plan first. Talk: nothing is made, no template.
    h.get_by_role_and_label(Role::Button, "Make an ad").click();
    settle(&mut h);
    let s = &h.state().state;
    assert_eq!((s.prompt_apps().len(), prompt_bar::mode(s), s.prompt.template.clone()), (4, Mode::PlanFirst, None));
    h.get_by_label("One of Spec ad");
    h.get_by_role_and_label(Role::Button, "Just talk").click();
    settle(&mut h);
    let s = &h.state().state;
    assert_eq!((prompt_bar::mode(s), s.prompt.template.clone()), (Mode::Talk, None));
    assert!(h.query_by_label("START FROM A TEMPLATE").is_none());
    assert!(composer_has_the_keyboard(&h));
    handle.stop();
}

#[test]
fn the_list_of_templates_opens_with_one_click_and_fits_a_small_window() {
    let (mut h, _daemon, handle, _dir) = start(egui::vec2(1024.0, 700.0));
    // The cards are two in a row here, none cut by the window's side or under the scroll bar.
    let cards: Vec<egui::Rect> = Intent::ALL.iter().map(|i| h.get_by_role_and_label(Role::Button, i.title()).rect()).collect();
    assert!(cards.iter().all(|c| c.right() <= 1024.0 - 10.0 && c.width() > 200.0), "{cards:?}");
    assert_eq!((cards[0].top(), cards[0].left()), (cards[1].top(), cards[2].left()), "{cards:?}");
    h.get_by_role_and_label(Role::Button, "Template").click();
    h.run_steps(5);
    // Every category has its chip, each inside the window, and so are the list and "Done".
    let window = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1024.0, 700.0));
    for category in CATEGORIES {
        let chip = h.get_by_role_and_label(Role::Button, category).rect();
        assert!(window.contains_rect(chip), "{category}: {chip:?}");
    }
    let done = h.get_by_role_and_label(Role::Button, "Done").rect();
    assert!(window.contains_rect(done), "{done:?}");
    let first = h.get_by_label("One of Spec ad").rect();
    assert!(window.contains_rect(first) && first.bottom() < done.top(), "{first:?} above {done:?}");
    // One more click chooses.
    h.get_by_role_and_label(Role::Button, "Overlays & titles").click();
    h.run_steps(3);
    h.get_by_label("One of Overlays & titles").click();
    h.run_steps(3);
    assert_eq!(h.state().state.prompt.template.as_deref(), Some("t16"));
    handle.stop();
}

#[test]
fn generating_says_what_the_agents_here_can_make() {
    let (mut h, daemon, handle, _dir) = start(egui::vec2(1280.0, 860.0));
    assert_eq!(h.state().state.prompt_agent(), AgentKind::Claude);
    // The cards say it before anything is clicked.
    let card = h.get_by_role_and_label(Role::Button, "Generate an image").rect();
    assert!(card.width() > 200.0);
    assert_eq!(Intent::GenerateImage.line(&h.state().state), "Codex's image tool makes it, on your subscription, whichever agent you write to.");
    assert!(Intent::GenerateVideo.line(&h.state().state).starts_with("No agent makes video on a subscription"));
    // The settings have pictures off (`images.generate = false`): the card turns them on for this
    // session. The message's agent stays, no app is chosen, so one agent for the session.
    h.state_mut().state.defaults.generate_images = false;
    h.get_by_role_and_label(Role::Button, "Generate an image").click();
    settle(&mut h);
    let s = &h.state().state;
    assert_eq!((s.prompt_agent(), s.prompt_apps(), s.session_mode()), (AgentKind::Claude, vec![], SessionMode::Single));
    assert_eq!((s.prompt.generate_images, s.prompt_generates()), (Some(true), true));
    assert!(composer_has_the_keyboard(&h));
    h.state_mut().state.prompt.text = "A fox in the snow, flat colors, 1080 square".into();
    let sent = h.state().state.session_request().unwrap();
    assert_eq!((sent["agent"].clone(), sent["apps"].clone(), sent["mode"].clone()), (json!("claude"), json!([]), json!("single")));
    assert_eq!(sent["generate_images"], json!(true));
    // Options › Images tells the same story: on, and by the same agent's image tool.
    h.get_by_role_and_label(Role::Button, "Options").click();
    h.run_steps(8);
    h.get_by_label("IMAGES");
    let switch = h.get_by_role_and_label(Role::CheckBox, craftcrew_ui_egui::generation_view::GENERATE_LABEL);
    assert_eq!(switch.accesskit_node().toggled(), Some(egui::accesskit::Toggled::True));
    assert!(!switch.accesskit_node().is_disabled());
    h.get_by_label("Pictures from a prompt, by Codex's image tool");
    // The template is a button of the composer's row now, not a row of the Options.
    assert!(h.query_all_by_label_contains("Template").all(|n| n.rect().bottom() > switch.rect().bottom()), "no Template row above Images");
    h.key_press(egui::Key::Escape);
    h.run_steps(4);
    // A video is a hand-off: the apps that cut it, and the templates that write the prompts.
    h.get_by_role_and_label(Role::Button, "Generate a video").click();
    settle(&mut h);
    assert_eq!(h.state().state.prompt_apps(), [CraftApp::FilmCraft]);
    h.get_by_label("One of AI commercial");
    // Nothing was asked of an agent for any of this.
    assert!(daemon.calls("sessions.send").is_empty());
    handle.stop();
}

/// The cards name categories and a template by the words of the built-in templates' files: a
/// renamed category or template would leave a card without its list.
#[test]
fn the_cards_name_real_categories() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../templates");
    let mut categories = std::collections::BTreeSet::new();
    let mut ids = std::collections::BTreeSet::new();
    for folder in std::fs::read_dir(&root).unwrap().flatten().filter(|f| f.path().is_dir()) {
        for file in std::fs::read_dir(folder.path()).unwrap().flatten() {
            let name = file.file_name().to_string_lossy().into_owned();
            let Some(stem) = name.strip_suffix(".md") else { continue };
            // `<NN>-<id>.md`
            ids.insert(stem.split_once('-').unwrap().1.to_owned());
            let text = std::fs::read_to_string(file.path()).unwrap();
            let category = text.lines().find_map(|l| l.strip_prefix("category:")).unwrap().trim().to_owned();
            categories.insert(category);
        }
    }
    assert_eq!(categories.len(), CATEGORIES.len(), "{categories:?}");
    for c in CATEGORIES {
        assert!(categories.contains(c), "{c}");
    }
    for intent in Intent::ALL {
        for c in intent.categories() {
            assert!(categories.contains(*c), "{}: no category {c:?} in templates/", intent.title());
        }
        if let Some(id) = intent.template() {
            assert!(ids.contains(id), "{}: no template {id:?} in templates/", intent.title());
        }
    }
}

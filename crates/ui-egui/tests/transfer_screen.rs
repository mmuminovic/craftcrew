//! The Transfer screen with `egui_kittest`, linked to a fake daemon: the source's open documents
//! and formats, the destination's actions, "Without AI" / "With an agent" with the permission mode (and
//! the question before a dangerous run), "Transfer", and the result with the destination's
//! screenshot as it is pushed; a task's file as the source.

// Tests: unwrapping and panicking on failure is fine here (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use craftcrew_ipc::{Ctx, Handler, Server};
use craftcrew_proto::ipc::{PROTOCOL_VERSION, Push};
use craftcrew_proto::{AgentEvent, CraftApp, TransferAs};
use craftcrew_ui_egui::CraftCrewApp;
use craftcrew_ui_egui::link::{DaemonLink, LinkConfig};
use craftcrew_ui_egui::state::{Screen, UiState};
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use serde_json::{Value, json};

fn harness(app: CraftCrewApp) -> Harness<'static, CraftCrewApp> {
    Harness::builder().with_size(egui::vec2(1280.0, 900.0)).build_ui_state(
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
        assert!(started.elapsed() < Duration::from_secs(10), "{what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn status(app: &str) -> Value {
    json!({"app": app, "state": "running_with_channel", "installed": true, "path": format!("/Applications/{app}.app"), "version": "1.0.0",
        "running": true, "pid": 1, "control_port": 7979, "channel": "responds", "cli": null})
}

#[derive(Clone, Default)]
struct FakeDaemon {
    transfers: Arc<Mutex<Vec<Value>>>,
    options_asked: Arc<Mutex<Vec<String>>>,
}

impl Handler for FakeDaemon {
    fn handle(&self, _: &mut Ctx, method: &str, params: Value) -> Result<Value, String> {
        match method {
            "hello" => Ok(json!({"protocol": PROTOCOL_VERSION, "version": "test", "pid": 1})),
            "tasks.list" => Ok(json!([])),
            "apps.list" => Ok(json!([status("vectorcraft"), status("photocraft")])),
            "doctor" => Ok(json!({"agents": [], "apps": [], "updates": [], "shell_api_vars": [], "daemon_api_vars": []})),
            "config.get" => Err("none".into()),
            "transfer.options" => {
                let app = params["app"].as_str().unwrap_or_default().to_owned();
                self.options_asked.lock().unwrap().push(app.clone());
                Ok(match app.as_str() {
                    "photocraft" => json!({"app": "photocraft", "formats": ["png", "jpg", "tiff", "psd"], "checked": true,
                        "documents": [{"title": "concert.jpg", "active": true, "size": "2400 × 1600"}, {"title": "portrait.psd", "active": false, "size": "1200 × 1800", "dirty": true}],
                        "place_unsupported": "PhotoCraft automation refuses file.placeEmbedded"}),
                    other => {
                        json!({"app": other, "formats": ["svg", "png"], "checked": true, "documents": [{"title": "poster.svg", "active": true}]})
                    }
                })
            }
            "transfer" => {
                self.transfers.lock().unwrap().push(params.clone());
                let n = self.transfers.lock().unwrap().len();
                let with_agent = params["with_agent"].as_bool().unwrap_or(false);
                let to = params["to"].clone();
                let apps = match params.get("from") {
                    Some(from) => json!([from, to]),
                    None => json!([to]),
                };
                let task = json!({"id": format!("pr{n:04}"), "kind": if with_agent { "agent" } else { "transfer" }, "state": "running",
                    "apps": apps, "agent": if with_agent { params["agent"].clone() } else { Value::Null },
                    "permission": params.get("permission").cloned().unwrap_or(json!("standard")),
                    "title": "Transfer PhotoCraft → VectorCraft: jpg, place into the active document", "created_at": 0, "started_at": 0, "finished_at": null});
                Ok(json!({"task": task, "agent_reason": if with_agent { json!("a transfer with an agent was chosen") } else { Value::Null }}))
            }
            other => Err(format!("unknown method \"{other}\"")),
        }
    }
}

/// The screen's button of that name, above the prompt bar's.
fn upper<'a>(h: &'a Harness<'static, CraftCrewApp>, label: &'a str) -> egui_kittest::Node<'a> {
    h.query_all_by_role_and_label(Role::Button, label).min_by(|a, b| a.rect().min.y.total_cmp(&b.rect().min.y)).unwrap()
}

/// The lowest button of that name (the screen's, under the top bar's).
fn lower<'a>(h: &'a Harness<'static, CraftCrewApp>, label: &'a str) -> egui_kittest::Node<'a> {
    h.query_all_by_role_and_label(Role::Button, label).max_by(|a, b| a.rect().min.y.total_cmp(&b.rect().min.y)).unwrap()
}

fn contains(h: &Harness<'static, CraftCrewApp>, text: &str) {
    assert!(h.query_all(egui_kittest::kittest::By::new().label_contains(text)).next().is_some(), "no label with \"{text}\"");
}

fn png(path: &Path) {
    let image = egui::ColorImage::new([40, 20], vec![egui::Color32::from_rgb(10, 200, 30); 800]);
    std::fs::write(path, craftcrew_ui_egui::control::encode_png(&image).unwrap()).unwrap();
}

#[test]
fn choose_transfer_and_see_the_destination() {
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("craftcrew.sock");
    let server = Server::bind(&socket).unwrap();
    let handle = server.handle();
    let daemon = FakeDaemon::default();
    let served = daemon.clone();
    std::thread::spawn(move || server.run(served));
    let link =
        DaemonLink::spawn(LinkConfig { socket, client: "test".into(), starter: None, retry: Duration::from_millis(50) }, egui::Context::default());
    let mut app = CraftCrewApp::new(UiState::default()).with_link(link);
    // From PhotoCraft into VectorCraft, as in the sketch.
    app.state.transfer.from = Some(CraftApp::PhotoCraft);
    let mut h = harness(app);
    h.ctx.global_style_mut(|s| s.interaction.tooltip_delay = 0.0);
    until(&mut h, "connected", |a| a.state.connection.is_connected() && !a.state.apps.is_empty());
    h.state_mut().state.screen = Screen::Transfer;
    until(&mut h, "options", |a| a.state.transfer.options.len() == 2);
    let mut asked = daemon.options_asked.lock().unwrap().clone();
    asked.sort();
    assert_eq!(asked, ["photocraft", "vectorcraft"], "each app once");

    // The source: its open documents (the active one exported), its formats.
    h.get_by_label("Transfer between apps");
    h.get_by_label("~/CraftCrew/exchange");
    h.get_by_role_and_label(Role::RadioButton, "concert.jpg");
    h.get_by_role_and_label(Role::RadioButton, "portrait.psd");
    h.get_by_label("active");
    h.get_by_label("1200 × 1800 · unsaved");
    for f in ["PNG", "JPG", "TIFF", "PSD"] {
        h.get_by_role_and_label(Role::Button, f);
    }
    assert_eq!(craftcrew_ui_egui::transfer_screen::format(&h.state().state).as_deref(), Some("png"), "PNG first");
    // The destination: its active document, the two actions.
    h.get_by_label("poster.svg");
    h.get_by_label("Open document:");
    h.get_by_role_and_label(Role::RadioButton, "Place into document");
    h.get_by_role_and_label(Role::RadioButton, "Open as new document");
    h.get_by_role_and_label(Role::Button, "Without AI");
    h.get_by_role_and_label(Role::Button, "With an agent");

    // Without AI, JPG, placed: "Transfer".
    h.get_by_role_and_label(Role::Button, "JPG").click();
    h.run_steps(2);
    h.get_by_role_and_label(Role::Button, "Transfer").click();
    until(&mut h, "transfer", |a| a.state.transfer.result.is_some());
    assert_eq!(
        daemon.transfers.lock().unwrap().last().cloned().unwrap(),
        json!({"from": "photocraft", "to": "vectorcraft", "format": "jpg", "as": "place", "with_agent": false})
    );
    assert_eq!(h.state().state.transfer.result.as_ref().unwrap().screenshot, None, "no screenshot yet");
    h.get_by_label("Running");

    // The task goes on: the destination's screenshot, its end.
    let shot = dir.path().join("01-vectorcraft.png");
    png(&shot);
    let shot = shot.display().to_string();
    handle.push(&Push::Event {
        task_id: "pr0001".into(),
        event: AgentEvent::Screenshot { app: CraftApp::PhotoCraft, path: "/not/the-destination.png".into() },
    });
    handle.push(&Push::Event { task_id: "pr0001".into(), event: AgentEvent::Screenshot { app: CraftApp::VectorCraft, path: shot.clone() } });
    let done = "PhotoCraft → VectorCraft: \"concert\" exported as jpg and placed into the active document.";
    handle.push(&Push::Event { task_id: "pr0001".into(), event: AgentEvent::Done { ok: true, final_text: Some(done.into()) } });
    let finished: craftcrew_proto::ipc::TaskSummary = serde_json::from_value(json!({"id": "pr0001", "kind": "transfer", "state": "done",
        "apps": ["photocraft", "vectorcraft"], "agent": null, "permission": "standard", "title": "Transfer PhotoCraft → VectorCraft: jpg, place into the active document",
        "created_at": 0, "started_at": 0, "finished_at": 900}))
    .unwrap();
    handle.push(&Push::Task(finished));
    until(&mut h, "finished", |a| a.state.transfer.result.as_ref().is_some_and(|r| r.task.state.is_terminal() && r.text.is_some()));
    let r = h.state().state.transfer.result.clone().unwrap();
    assert_eq!(r.screenshot.as_deref(), Some(shot.as_str()), "the destination's, not the source's");
    h.get_by_label(done);
    h.get_by_label("Done");
    h.get_by_role_and_label(Role::Button, "Screenshot from VectorCraft");
    // What the apps have open is asked for again.
    until(&mut h, "asked again", |_| daemon.options_asked.lock().unwrap().len() == 4);

    // With an agent (Codex), Dangerously skip permissions: asked first.
    h.get_by_role_and_label(Role::Button, "With an agent").click();
    h.run_steps(2);
    upper(&h, "Codex").click();
    h.run_steps(2);
    // The screen's select, not the top bar's chip (also "Standard").
    lower(&h, "Standard").click();
    h.run_steps(2);
    h.get_by_role_and_label(Role::Button, "Dangerously skip permissions").click();
    h.run_steps(2);
    h.get_by_role_and_label(Role::RadioButton, "Open as new document").click();
    h.run_steps(2);
    h.get_by_role_and_label(Role::Button, "Transfer").click();
    h.run_steps(2);
    h.get_by_label("Run without asking anything?");
    assert_eq!(daemon.transfers.lock().unwrap().len(), 1, "not yet");
    h.get_by_role_and_label(Role::Button, "Transfer without asking").click();
    until(&mut h, "agent", |_| daemon.transfers.lock().unwrap().len() == 2);
    assert_eq!(
        daemon.transfers.lock().unwrap().last().cloned().unwrap(),
        json!({"from": "photocraft", "to": "vectorcraft", "format": "jpg", "as": "open", "with_agent": true, "agent": "codex", "permission": "dangerous"})
    );
    until(&mut h, "agent result", |a| a.state.transfer.result.as_ref().is_some_and(|r| r.task.id == "pr0002"));
    h.get_by_label("An agent does it: a transfer with an agent was chosen.");

    // Into PhotoCraft, which cannot place without AI: it says so.
    h.state_mut().state.transfer.with_agent = false;
    h.state_mut().state.transfer.to = Some(CraftApp::PhotoCraft);
    h.state_mut().state.transfer.as_ = Some(TransferAs::Place);
    h.run_steps(3);
    contains(&h, "an agent will do the transfer");
    h.get_by_label("Needs an agent");

    // "Open task".
    h.get_by_role_and_label(Role::Button, "Open task").click();
    h.run_steps(2);
    assert_eq!((h.state().state.screen, h.state().state.open_task.as_deref()), (Screen::Tasks, Some("pr0002")));
    handle.stop();
}

#[test]
fn a_tasks_file_as_the_source() {
    let dir = tempfile::tempdir().unwrap();
    let logo = dir.path().join("logo.svg");
    std::fs::write(&logo, "<svg/>").unwrap();
    let mut app = CraftCrewApp::new(craftcrew_ui_egui::demo::state());
    craftcrew_ui_egui::transfer_screen::open_with_file(&mut app.state, &logo.display().to_string());
    let mut h = harness(app);
    h.run_steps(3);
    assert_eq!(h.state().state.screen, Screen::Transfer);
    h.get_by_label("File from a task");
    h.get_by_role_and_label(Role::RadioButton, "logo.svg");
    // The format is the file's.
    let svg = h.get_by_role_and_label(Role::Button, "SVG");
    assert!(svg.accesskit_node().is_disabled());
    assert!(h.query_by_role_and_label(Role::RadioButton, "concert.jpg").is_none(), "no app documents");
    let params = craftcrew_ui_egui::transfer_screen::request(&h.state().state).unwrap();
    assert_eq!(params, json!({"file": logo.display().to_string(), "to": "vectorcraft", "as": "place", "with_agent": false}));
    // In the demo nothing runs: it says why.
    h.get_by_role_and_label(Role::Button, "Transfer").click();
    h.run_steps(3);
    contains(&h, "sample state");
    // Back to an app's document.
    h.get_by_role_and_label(Role::Button, "Transfer from an app").click();
    h.run_steps(2);
    assert_eq!(h.state().state.transfer.file, None);
    h.get_by_role_and_label(Role::RadioButton, "concert.jpg");
}

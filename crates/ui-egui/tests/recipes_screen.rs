//! The Recipes screen with `egui_kittest`, linked to a fake daemon: the list with what each recipe
//! needs (the apps not installed stand out), the variables, a mode for the whole recipe and one
//! per step ("Dangerously skip permissions" asked first), "Dry run", "Run", and
//! the editor of a user's recipe with the daemon's errors by line and column.

// Tests: unwrapping and panicking on failure is fine here (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use craftcrew_ipc::{Ctx, Handler, Server};
use craftcrew_proto::ipc::PROTOCOL_VERSION;
use craftcrew_ui_egui::CraftCrewApp;
use craftcrew_ui_egui::link::{DaemonLink, LinkConfig};
use craftcrew_ui_egui::state::{Screen, UiState};
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use serde_json::{Value, json};

fn harness(app: CraftCrewApp) -> Harness<'static, CraftCrewApp> {
    Harness::builder().with_size(egui::vec2(1280.0, 1600.0)).build_ui_state(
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

const SOURCE: &str = "name = \"Two steps\"\n";

fn recipes() -> Value {
    json!([
        {"key": "two", "name": "Two steps", "description": "A logo in VectorCraft, then developing in LightCraft.", "builtin": true,
         "origin": "built-in", "source": SOURCE, "apps": ["vectorcraft", "lightcraft"], "missing": ["lightcraft"],
         "vars": [{"name": "topic", "description": "What the logo is about"}, {"name": "format", "default": "svg"}],
         "steps": [{"id": "a", "kind": "agent", "apps": ["vectorcraft"]}, {"id": "b", "kind": "app", "apps": ["lightcraft"], "needs": ["a"]}]},
        {"key": "mine", "name": "My broken one", "builtin": false, "origin": "/home/.craftcrew/recipes/mine.toml", "source": "name = 1\n",
         "errors": [{"message": "`name` must be text", "line": 1, "column": 8}]}
    ])
}

#[derive(Clone, Default)]
struct FakeDaemon {
    calls: Arc<Mutex<Vec<(String, Value)>>>,
}

impl FakeDaemon {
    fn last(&self, method: &str) -> Option<Value> {
        self.calls.lock().unwrap().iter().rev().find(|(m, _)| m == method).map(|(_, p)| p.clone())
    }

    fn count(&self, method: &str) -> usize {
        self.calls.lock().unwrap().iter().filter(|(m, _)| m == method).count()
    }
}

impl Handler for FakeDaemon {
    fn handle(&self, _: &mut Ctx, method: &str, params: Value) -> Result<Value, String> {
        if method.starts_with("recipes.") {
            self.calls.lock().unwrap().push((method.to_owned(), params.clone()));
        }
        match method {
            "hello" => Ok(json!({"protocol": PROTOCOL_VERSION, "version": "test", "pid": 1})),
            "tasks.list" => Ok(json!([])),
            "apps.list" => Ok(json!([status("vectorcraft")])),
            "doctor" => Ok(json!({"agents": [], "apps": [], "updates": [], "shell_api_vars": [], "daemon_api_vars": []})),
            "config.get" => Err("none".into()),
            "recipes.list" => Ok(recipes()),
            "recipes.preview" => Ok(json!({"warnings": ["LightCraft is not installed"], "steps": [
                {"id": "a", "kind": "agent", "instances": [{"apps": ["vectorcraft"], "permission": params["step_permissions"]["a"],
                    "permission_source": "recipe step", "agent": "claude", "text": format!("Logo: {}", params["vars"]["topic"].as_str().unwrap_or("?"))}]},
                {"id": "b", "kind": "app", "needs": ["a"], "skipped": "LightCraft is not installed"}
            ]})),
            "recipes.run" => Ok(json!({"id": "r0001", "name": "Two steps", "state": "running", "created_at": 0, "steps": []})),
            "recipes.validate" => Ok(json!({"errors": [{"message": "unknown key `nme`", "line": 2, "column": 1}], "warnings": []})),
            "recipes.save" => Ok(json!({"errors": [], "warnings": [], "saved": "/home/.craftcrew/recipes/new.toml"})),
            other => Err(format!("unknown method \"{other}\"")),
        }
    }
}

/// The permission buttons showing `label`, top to bottom (the whole recipe's first, then the
/// steps', the prompt bar's last); not the top bar's permission chip.
fn selects(h: &Harness<'static, CraftCrewApp>, label: &str) -> Vec<egui::Rect> {
    let top_bar = craftcrew_ui_egui::shell::TOP_BAR_HEIGHT;
    let mut rects: Vec<egui::Rect> = h.query_all_by_role_and_label(Role::Button, label).map(|n| n.rect()).filter(|r| r.min.y > top_bar).collect();
    rects.sort_by(|a, b| a.min.y.total_cmp(&b.min.y));
    rects
}

fn click_select(h: &mut Harness<'static, CraftCrewApp>, label: &str, index: usize, choose: &str) {
    let rect = selects(h, label)[index];
    let text = label.to_owned();
    h.query_all_by_role_and_label(Role::Button, &text).find(|n| n.rect() == rect).unwrap().click();
    h.run_steps(2);
    h.get_by_role_and_label(Role::Button, choose).click();
    h.run_steps(2);
}

fn contains(h: &Harness<'static, CraftCrewApp>, text: &str) {
    assert!(h.query_all(egui_kittest::kittest::By::new().label_contains(text)).next().is_some(), "no label with \"{text}\"");
}

#[test]
fn list_choose_preview_and_run() {
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("craftcrew.sock");
    let server = Server::bind(&socket).unwrap();
    let handle = server.handle();
    let daemon = FakeDaemon::default();
    let served = daemon.clone();
    std::thread::spawn(move || server.run(served));
    let link =
        DaemonLink::spawn(LinkConfig { socket, client: "test".into(), starter: None, retry: Duration::from_millis(50) }, egui::Context::default());
    let mut h = harness(CraftCrewApp::new(UiState::default()).with_link(link));
    until(&mut h, "connected", |a| a.state.connection.is_connected());
    h.state_mut().state.screen = Screen::Recipes;
    until(&mut h, "list", |a| a.state.recipes.list.is_some());

    // The list: built-in and the user's, what they need, the apps not installed.
    h.get_by_role_and_label(Role::RadioButton, "Two steps");
    h.get_by_role_and_label(Role::RadioButton, "My broken one");
    h.get_by_label("2 apps · built-in");
    h.get_by_label("not installed: LightCraft");
    h.get_by_label("LightCraft · not installed");
    assert_eq!(h.query_all_by_label("VectorCraft").count(), 1, "the recipe's; the prompt bar is on the Sessions screen only");
    h.get_by_label("A logo in VectorCraft, then developing in LightCraft.");
    // The variables: the one without a default must be given.
    h.get_by_label("topic *");
    h.get_by_label("format");
    h.get_by_role_and_label(Role::Button, "Run").click();
    h.run_steps(2);
    h.get_by_label("Fill in the variable \"topic\".");
    assert_eq!(daemon.count("recipes.run"), 0);
    h.state_mut().state.recipes.vars.insert("topic".into(), "Sarajevo Jazz".into());

    // The whole recipe in read-only mode: every step follows; then step b dangerous on its own.
    assert_eq!(selects(&h, "Standard").len(), 3, "the whole recipe and its two steps");
    click_select(&mut h, "Standard", 0, "Read only");
    assert_eq!(selects(&h, "Read only").len(), 3);
    h.get_by_role_and_label(Role::Button, "Dry run").click();
    until(&mut h, "preview", |a| a.state.recipes.preview.is_some());
    assert_eq!(
        daemon.last("recipes.preview").unwrap(),
        json!({"source": SOURCE, "path": "built-in: two.toml", "vars": {"topic": "Sarajevo Jazz"}, "step_permissions": {"a": "read", "b": "read"}})
    );
    h.get_by_label("Dry run (nothing runs)".to_uppercase().as_str());
    h.get_by_label("1. a · agent");
    h.get_by_label("2. b · command (after: a)");
    h.get_by_label("skipped: LightCraft is not installed");
    h.get_by_label("VectorCraft · Claude");
    h.get_by_label("Read only (recipe step)");
    h.get_by_label("Logo: Sarajevo Jazz");
    assert_eq!(daemon.count("recipes.run"), 0, "a dry run runs nothing");

    click_select(&mut h, "Read only", 2, "Dangerously skip permissions");
    assert_eq!(selects(&h, "Dangerously skip permissions").len(), 1, "only step b");
    contains(&h, "Claude gets --dangerously-skip-permissions");
    h.get_by_role_and_label(Role::Button, "Run").click();
    h.run_steps(2);
    h.get_by_label("Run without asking anything?");
    assert_eq!(daemon.count("recipes.run"), 0, "not yet");
    h.get_by_role_and_label(Role::Button, "Run without asking").click();
    until(&mut h, "run", |a| a.state.recipes.started.is_some());
    assert_eq!(
        daemon.last("recipes.run").unwrap(),
        json!({"source": SOURCE, "path": "built-in: two.toml", "vars": {"topic": "Sarajevo Jazz"}, "step_permissions": {"a": "read", "b": "dangerous"}})
    );
    // Watched as it goes.
    assert_eq!(h.state().state.recipes.run.as_ref().unwrap().id(), "r0001");
    h.get_by_label("Two steps");
    h.get_by_label("r0001");
    h.get_by_label("running");
    handle.stop();
}

#[test]
fn the_editor_shows_errors_and_saves() {
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("craftcrew.sock");
    let server = Server::bind(&socket).unwrap();
    let handle = server.handle();
    let daemon = FakeDaemon::default();
    let served = daemon.clone();
    std::thread::spawn(move || server.run(served));
    let link =
        DaemonLink::spawn(LinkConfig { socket, client: "test".into(), starter: None, retry: Duration::from_millis(50) }, egui::Context::default());
    let mut h = harness(CraftCrewApp::new(UiState::default()).with_link(link));
    until(&mut h, "connected", |a| a.state.connection.is_connected());
    h.state_mut().state.screen = Screen::Recipes;
    until(&mut h, "list", |a| a.state.recipes.list.is_some());

    // A user's recipe with an error: where it is; it cannot run.
    h.get_by_role_and_label(Role::RadioButton, "My broken one").click();
    h.run_steps(2);
    h.get_by_label("not valid");
    h.get_by_label("line 1, column 8: `name` must be text");
    assert!(h.query_by_role_and_label(Role::Button, "Run").is_none());
    h.get_by_role_and_label(Role::Button, "Edit").click();
    h.run_steps(2);
    assert_eq!(h.state().state.recipes.editor.as_ref().unwrap().key, "mine");
    assert_eq!(h.state().state.recipes.editor.as_ref().unwrap().source, "name = 1\n");
    h.get_by_role_and_label(Role::Button, "Close").click();
    h.run_steps(2);
    assert!(h.state().state.recipes.editor.is_none());

    // A new one: the template, checked by the daemon, its errors by line and column, then saved.
    h.get_by_role_and_label(Role::Button, "New recipe").click();
    h.run_steps(2);
    assert_eq!(h.state().state.recipes.editor.as_ref().unwrap().source, craftcrew_ui_egui::recipes_screen::NEW_RECIPE);
    h.state_mut().state.recipes.editor.as_mut().unwrap().key = "new".into();
    h.get_by_role_and_label(Role::Button, "Check").click();
    until(&mut h, "checked", |a| a.state.recipes.editor.as_ref().is_some_and(|e| e.check.is_some()));
    assert_eq!(daemon.last("recipes.validate").unwrap(), json!({"source": craftcrew_ui_egui::recipes_screen::NEW_RECIPE}));
    h.get_by_label("line 2, column 1: unknown key `nme`");
    let lists = daemon.count("recipes.list");
    h.get_by_role_and_label(Role::Button, "Save").click();
    until(&mut h, "saved", |a| a.state.recipes.editor.as_ref().is_some_and(|e| e.check.as_ref().is_some_and(|c| c.saved.is_some())));
    assert_eq!(daemon.last("recipes.save").unwrap(), json!({"key": "new", "source": craftcrew_ui_egui::recipes_screen::NEW_RECIPE}));
    h.get_by_label("Saved: /home/.craftcrew/recipes/new.toml");
    // The list is asked for again, with the saved one chosen.
    until(&mut h, "list again", |_| daemon.count("recipes.list") > lists);
    assert_eq!(h.state().state.recipes.selected.as_deref(), Some("new"));
    handle.stop();
}

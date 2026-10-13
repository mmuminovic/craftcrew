//! The Recipes screen with `egui_kittest`, linked to a fake daemon: the list with what each recipe
//! needs (the apps not installed stand out), the variables, a mode for the whole recipe and one
//! per step („Dangerously skip permissions“ asked first), „Probaj bez pokretanja“, „Pokreni“, and
//! the editor of a user's recipe with the daemon's errors by line and column.

// Tests: unwrapping and panicking on failure is fine here (AGENTS.md › Pravila).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use orkestar_ipc::{Ctx, Handler, Server};
use orkestar_proto::ipc::PROTOCOL_VERSION;
use orkestar_ui_egui::OrkestarApp;
use orkestar_ui_egui::link::{DaemonLink, LinkConfig};
use orkestar_ui_egui::state::{Screen, UiState};
use serde_json::{Value, json};

fn harness(app: OrkestarApp) -> Harness<'static, OrkestarApp> {
    Harness::builder().with_size(egui::vec2(1280.0, 1000.0)).build_ui_state(
        |ui, app: &mut OrkestarApp| {
            app.logic(ui.ctx());
            app.ui(ui);
        },
        app,
    )
}

fn until(h: &mut Harness<'static, OrkestarApp>, what: &str, done: impl Fn(&OrkestarApp) -> bool) {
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

const SOURCE: &str = "name = \"Dva koraka\"\n";

fn recipes() -> Value {
    json!([
        {"key": "dva", "name": "Dva koraka", "description": "Logo u VectorCraft-u, pa razvijanje u LightCraft-u.", "builtin": true,
         "origin": "ugrađen", "source": SOURCE, "apps": ["vectorcraft", "lightcraft"], "missing": ["lightcraft"],
         "vars": [{"name": "tema", "description": "O čemu je logo"}, {"name": "format", "default": "svg"}],
         "steps": [{"id": "a", "kind": "agent", "apps": ["vectorcraft"]}, {"id": "b", "kind": "app", "apps": ["lightcraft"], "needs": ["a"]}]},
        {"key": "moj", "name": "Moj pokvaren", "builtin": false, "origin": "/home/.orkestar/recipes/moj.toml", "source": "name = 1\n",
         "errors": [{"message": "`name` mora biti tekst", "line": 1, "column": 8}]}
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
            "config.get" => Err("nema".into()),
            "recipes.list" => Ok(recipes()),
            "recipes.preview" => Ok(json!({"warnings": ["LightCraft nije instaliran"], "steps": [
                {"id": "a", "kind": "agent", "instances": [{"apps": ["vectorcraft"], "permission": params["step_permissions"]["a"],
                    "permission_source": "korak recepta", "agent": "claude", "text": format!("Logo: {}", params["vars"]["tema"].as_str().unwrap_or("?"))}]},
                {"id": "b", "kind": "app", "needs": ["a"], "skipped": "LightCraft nije instaliran"}
            ]})),
            "recipes.run" => Ok(json!({"id": "r0001", "name": "Dva koraka", "state": "running", "created_at": 0, "steps": []})),
            "recipes.validate" => Ok(json!({"errors": [{"message": "nepoznat ključ `nme`", "line": 2, "column": 1}], "warnings": []})),
            "recipes.save" => Ok(json!({"errors": [], "warnings": [], "saved": "/home/.orkestar/recipes/novi.toml"})),
            other => Err(format!("nepoznata metoda „{other}“")),
        }
    }
}

/// The permission buttons showing `label`, top to bottom (the whole recipe's first, then the
/// steps', the prompt bar's last).
fn selects(h: &Harness<'static, OrkestarApp>, label: &str) -> Vec<egui::Rect> {
    let mut rects: Vec<egui::Rect> = h.query_all_by_role_and_label(Role::Button, &format!("{label}  ⏷")).map(|n| n.rect()).collect();
    rects.sort_by(|a, b| a.min.y.total_cmp(&b.min.y));
    rects
}

fn click_select(h: &mut Harness<'static, OrkestarApp>, label: &str, index: usize, choose: &str) {
    let rect = selects(h, label)[index];
    let text = format!("{label}  ⏷");
    h.query_all_by_role_and_label(Role::Button, &text).find(|n| n.rect() == rect).unwrap().click();
    h.run_steps(2);
    h.get_by_role_and_label(Role::Button, choose).click();
    h.run_steps(2);
}

fn contains(h: &Harness<'static, OrkestarApp>, text: &str) {
    assert!(h.query_all(egui_kittest::kittest::By::new().label_contains(text)).next().is_some(), "no label with „{text}“");
}

#[test]
fn list_choose_preview_and_run() {
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("ork.sock");
    let server = Server::bind(&socket).unwrap();
    let handle = server.handle();
    let daemon = FakeDaemon::default();
    let served = daemon.clone();
    std::thread::spawn(move || server.run(served));
    let link =
        DaemonLink::spawn(LinkConfig { socket, client: "test".into(), starter: None, retry: Duration::from_millis(50) }, egui::Context::default());
    let mut h = harness(OrkestarApp::new(UiState::default()).with_link(link));
    until(&mut h, "connected", |a| a.state.connection.is_connected());
    h.state_mut().state.screen = Screen::Recipes;
    until(&mut h, "list", |a| a.state.recipes.list.is_some());

    // The list: built-in and the user's, what they need, the apps not installed.
    h.get_by_role_and_label(Role::RadioButton, "Dva koraka");
    h.get_by_role_and_label(Role::RadioButton, "Moj pokvaren");
    h.get_by_label("2 aplikacije · ugrađen");
    h.get_by_label("treba instalirati: LightCraft");
    h.get_by_label("LightCraft · treba instalirati");
    assert!(h.query_all_by_label("VectorCraft").count() >= 2, "the recipe's and the prompt bar's");
    h.get_by_label("Logo u VectorCraft-u, pa razvijanje u LightCraft-u.");
    // The variables: the one without a default must be given.
    h.get_by_label("tema *");
    h.get_by_label("format");
    h.get_by_role_and_label(Role::Button, "Pokreni").click();
    h.run_steps(2);
    h.get_by_label("Popuni promenljivu „tema“.");
    assert_eq!(daemon.count("recipes.run"), 0);
    h.state_mut().state.recipes.vars.insert("tema".into(), "Sarajevo Jazz".into());

    // The whole recipe in read-only mode: every step follows; then step b dangerous on its own.
    assert_eq!(selects(&h, "Standardno").len(), 4, "the whole recipe, two steps, the prompt bar");
    click_select(&mut h, "Standardno", 0, "Samo čitanje");
    assert_eq!(selects(&h, "Samo čitanje").len(), 3);
    h.get_by_role_and_label(Role::Button, "Probaj bez pokretanja").click();
    until(&mut h, "preview", |a| a.state.recipes.preview.is_some());
    assert_eq!(
        daemon.last("recipes.preview").unwrap(),
        json!({"source": SOURCE, "path": "ugrađen: dva.toml", "vars": {"tema": "Sarajevo Jazz"}, "step_permissions": {"a": "read", "b": "read"}})
    );
    h.get_by_label("Probno pokretanje (ništa se ne pokreće)".to_uppercase().as_str());
    h.get_by_label("1. a · agent");
    h.get_by_label("2. b · komanda (posle: a)");
    h.get_by_label("preskače se: LightCraft nije instaliran");
    h.get_by_label("VectorCraft · Claude");
    h.get_by_label("Samo čitanje (korak recepta)");
    h.get_by_label("Logo: Sarajevo Jazz");
    assert_eq!(daemon.count("recipes.run"), 0, "a dry run runs nothing");

    click_select(&mut h, "Samo čitanje", 2, "Dangerously skip permissions");
    assert_eq!(selects(&h, "Dangerously skip permissions").len(), 1, "only step b");
    contains(&h, "Claude dobija --dangerously-skip-permissions");
    h.get_by_role_and_label(Role::Button, "Pokreni").click();
    h.run_steps(2);
    h.get_by_label("Pokrenuti bez ikakvih pitanja?");
    assert_eq!(daemon.count("recipes.run"), 0, "not yet");
    h.get_by_role_and_label(Role::Button, "Pokreni bez pitanja").click();
    until(&mut h, "run", |a| a.state.recipes.started.is_some());
    assert_eq!(
        daemon.last("recipes.run").unwrap(),
        json!({"source": SOURCE, "path": "ugrađen: dva.toml", "vars": {"tema": "Sarajevo Jazz"}, "step_permissions": {"a": "read", "b": "dangerous"}})
    );
    // Watched as it goes.
    assert_eq!(h.state().state.recipes.run.as_ref().unwrap().id(), "r0001");
    h.get_by_label("Dva koraka");
    h.get_by_label("r0001");
    h.get_by_label("radi");
    handle.stop();
}

#[test]
fn the_editor_shows_errors_and_saves() {
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("ork.sock");
    let server = Server::bind(&socket).unwrap();
    let handle = server.handle();
    let daemon = FakeDaemon::default();
    let served = daemon.clone();
    std::thread::spawn(move || server.run(served));
    let link =
        DaemonLink::spawn(LinkConfig { socket, client: "test".into(), starter: None, retry: Duration::from_millis(50) }, egui::Context::default());
    let mut h = harness(OrkestarApp::new(UiState::default()).with_link(link));
    until(&mut h, "connected", |a| a.state.connection.is_connected());
    h.state_mut().state.screen = Screen::Recipes;
    until(&mut h, "list", |a| a.state.recipes.list.is_some());

    // A user's recipe with an error: where it is; it cannot run.
    h.get_by_role_and_label(Role::RadioButton, "Moj pokvaren").click();
    h.run_steps(2);
    h.get_by_label("neispravan");
    h.get_by_label("red 1, kolona 8: `name` mora biti tekst");
    assert!(h.query_by_role_and_label(Role::Button, "Pokreni").is_none());
    h.get_by_role_and_label(Role::Button, "Uredi").click();
    h.run_steps(2);
    assert_eq!(h.state().state.recipes.editor.as_ref().unwrap().key, "moj");
    assert_eq!(h.state().state.recipes.editor.as_ref().unwrap().source, "name = 1\n");
    h.get_by_role_and_label(Role::Button, "Zatvori").click();
    h.run_steps(2);
    assert!(h.state().state.recipes.editor.is_none());

    // A new one: the template, checked by the daemon, its errors by line and column, then saved.
    h.get_by_role_and_label(Role::Button, "Novi recept").click();
    h.run_steps(2);
    assert_eq!(h.state().state.recipes.editor.as_ref().unwrap().source, orkestar_ui_egui::recipes_screen::NEW_RECIPE);
    h.state_mut().state.recipes.editor.as_mut().unwrap().key = "novi".into();
    h.get_by_role_and_label(Role::Button, "Proveri").click();
    until(&mut h, "checked", |a| a.state.recipes.editor.as_ref().is_some_and(|e| e.check.is_some()));
    assert_eq!(daemon.last("recipes.validate").unwrap(), json!({"source": orkestar_ui_egui::recipes_screen::NEW_RECIPE}));
    h.get_by_label("red 2, kolona 1: nepoznat ključ `nme`");
    let lists = daemon.count("recipes.list");
    h.get_by_role_and_label(Role::Button, "Sačuvaj").click();
    until(&mut h, "saved", |a| a.state.recipes.editor.as_ref().is_some_and(|e| e.check.as_ref().is_some_and(|c| c.saved.is_some())));
    assert_eq!(daemon.last("recipes.save").unwrap(), json!({"key": "novi", "source": orkestar_ui_egui::recipes_screen::NEW_RECIPE}));
    h.get_by_label("Sačuvano: /home/.orkestar/recipes/novi.toml");
    // The list is asked for again, with the saved one chosen.
    until(&mut h, "list again", |_| daemon.count("recipes.list") > lists);
    assert_eq!(h.state().state.recipes.selected.as_deref(), Some("novi"));
    handle.stop();
}

//! A recipe run on the Recipes screen with `egui_kittest`, linked to a fake daemon: the graph of
//! its steps in layers, the state colors changing as steps are pushed, the red frame of a step in
//! „Dangerously skip permissions“, a step's details and its task; and for „bolji od dva“ the
//! judge's decision with „Izaberi A“ / „Izaberi B“ (`recipes.pick`).

// Tests: unwrapping and panicking on failure is fine here (AGENTS.md › Pravila).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use egui::accesskit::Role;
use egui::{Color32, Rect};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use orkestar_ipc::{Ctx, Handler, Server, ServerHandle};
use orkestar_proto::ipc::{PROTOCOL_VERSION, Push, RecipeRunSummary, RecipeStepInfo};
use orkestar_ui_egui::OrkestarApp;
use orkestar_ui_egui::link::{DaemonLink, LinkConfig};
use orkestar_ui_egui::state::{Screen, UiState};
use orkestar_ui_egui::theme::TOKENS;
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

fn step(id: &str, kind: &str, state: &str, tasks: &[&str], output: Option<&str>) -> Value {
    json!({"id": id, "kind": kind, "state": state, "tasks": tasks, "output": output})
}

fn plan(id: &str, kind: &str, needs: &[&str], apps: &[&str], what: &str, permission: Option<&str>, agent: Option<&str>) -> Value {
    json!({"id": id, "kind": kind, "needs": needs, "apps": apps, "what": what, "permission": permission,
        "permission_source": permission.map(|_| "korak recepta"), "agent": agent})
}

fn summary(id: &str, name: &str, state: &str) -> Value {
    json!({"id": id, "name": name, "state": state, "created_at": 0})
}

/// RAW → retouch (dangerous) → onto a new page; the page made beside the retouching.
fn raw_run() -> Value {
    let mut run = summary("rp0002", "Od RAW-a do strane", "running");
    run["plan"] = json!([
        plan("razvij", "agent", &[], &["lightcraft"], "Razvij RAW.", Some("standard"), Some("claude")),
        plan("retus", "agent", &["razvij"], &["photocraft"], "Retuširaj fotografiju.", Some("dangerous"), Some("codex")),
        plan("nova", "app", &[], &["designcraft"], "file.new", Some("standard"), None),
        plan("slozi", "transfer", &["retus", "nova"], &["photocraft", "designcraft"], "PhotoCraft → DesignCraft", Some("standard"), None),
    ]);
    run["steps"] = json!([
        step("razvij", "agent", "running", &["t1"], None),
        step("retus", "agent", "pending", &[], None),
        step("nova", "app", "pending", &[], None),
        step("slozi", "transfer", "pending", &[], None),
    ]);
    run
}

fn better_of_two() -> Value {
    let mut run = summary("rp0001", "Bolji od dva", "done");
    run["plan"] = json!([
        plan("a", "agent", &[], &["vectorcraft"], "Pojednostavi logo.", Some("standard"), Some("claude")),
        plan("b", "agent", &[], &["vectorcraft"], "Pojednostavi logo.", Some("standard"), Some("codex")),
        plan("sudija", "agent", &["a", "b"], &["vectorcraft"], "Uporedi dva rešenja.", Some("read"), Some("claude")),
    ]);
    run["steps"] = json!([
        step("a", "agent", "done", &["ta"], Some("Uklonio sam senke.")),
        step("b", "agent", "done", &["tb"], Some("Spojio sam oblike.")),
        step("sudija", "agent", "done", &["tj"], Some("Evo:\n{\"winner\": \"b\", \"reasons\": [\"Čistije putanje\", \"Manje čvorova\"]}")),
    ]);
    run
}

#[derive(Clone, Default)]
struct FakeDaemon {
    picks: Arc<Mutex<Vec<Value>>>,
}

impl Handler for FakeDaemon {
    fn handle(&self, _: &mut Ctx, method: &str, params: Value) -> Result<Value, String> {
        match method {
            "hello" => Ok(json!({"protocol": PROTOCOL_VERSION, "version": "test", "pid": 1})),
            "tasks.list" | "recipes.list" => Ok(json!([])),
            "apps.list" => Ok(json!([])),
            "doctor" => Ok(json!({"agents": [], "apps": [], "updates": [], "shell_api_vars": [], "daemon_api_vars": []})),
            "recipes.runs" => Ok(json!([summary("rp0002", "Od RAW-a do strane", "running"), summary("rp0001", "Bolji od dva", "done")])),
            "recipes.get" => match params["id"].as_str() {
                Some("rp0002") => Ok(raw_run()),
                Some("rp0001") => Ok(better_of_two()),
                _ => Err("nema".into()),
            },
            "recipes.pick" => {
                self.picks.lock().unwrap().push(params);
                Ok(json!({"task": {"id": "pr0009", "kind": "transfer", "state": "running", "apps": ["vectorcraft"], "agent": null,
                    "permission": "standard", "title": "Izbor: b", "created_at": 0, "started_at": 0, "finished_at": null}}))
            }
            _ => Err("nema".into()),
        }
    }
}

fn start() -> (tempfile::TempDir, ServerHandle, FakeDaemon, Harness<'static, OrkestarApp>) {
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
    until(&mut h, "runs", |a| a.state.recipes.runs.is_some());
    (dir, handle, daemon, h)
}

fn node(h: &Harness<'static, OrkestarApp>, id: &str) -> Rect {
    h.get_by_role_and_label(Role::Button, &format!("Korak {id}")).rect()
}

/// The painted rectangles: where, filled with, framed with.
fn rects(h: &Harness<'static, OrkestarApp>) -> Vec<(Rect, Color32, egui::Stroke)> {
    h.output()
        .shapes
        .iter()
        .filter_map(|c| match &c.shape {
            egui::Shape::Rect(r) => Some((r.rect, r.fill, r.stroke)),
            _ => None,
        })
        .collect()
}

/// A node's frame.
fn frame(h: &Harness<'static, OrkestarApp>, id: &str) -> egui::Stroke {
    let at = node(h, id);
    rects(h).into_iter().find(|(r, _, _)| (r.min - at.min).length() < 1.0 && (r.max - at.max).length() < 1.0).unwrap().2
}

/// The color of a node's state bar (the thin rectangle on its left).
fn state_bar(h: &Harness<'static, OrkestarApp>, id: &str) -> Color32 {
    let at = node(h, id);
    rects(h)
        .into_iter()
        .find(|(r, _, _)| at.contains_rect(*r) && r.width() < 5.0 && r.height() > 40.0)
        .unwrap_or_else(|| panic!("no state bar in {id}"))
        .1
}

fn push_step(handle: &ServerHandle, run_id: &str, step: Value) {
    let step: RecipeStepInfo = serde_json::from_value(step).unwrap();
    handle.push(&Push::RecipeStep { run_id: run_id.into(), step });
}

#[test]
fn a_run_drawn_in_layers_and_live() {
    let (_dir, handle, _daemon, mut h) = start();
    h.get_by_role_and_label(Role::RadioButton, "Pokretanje rp0002").click();
    until(&mut h, "opened", |a| a.state.recipes.run.is_some());
    h.get_by_label("Od RAW-a do strane");
    h.get_by_label("rp0002");

    // In layers by `needs`: RAW, then retouching with the new page beside it, then the page.
    let (razvij, retus, nova, slozi) = (node(&h, "razvij"), node(&h, "retus"), node(&h, "nova"), node(&h, "slozi"));
    assert!(razvij.right() < retus.left() && retus.right() < slozi.left(), "{razvij:?} {retus:?} {slozi:?}");
    assert_eq!(nova.left(), retus.left(), "made beside the retouching");
    assert!(nova.top() > retus.bottom() || nova.bottom() < retus.top());
    // „Dangerously skip permissions“: a red frame, on that step only.
    assert_eq!(frame(&h, "retus").color, TOKENS.danger);
    assert!(["razvij", "nova", "slozi"].iter().all(|id| frame(&h, id).color != TOKENS.danger));
    assert_eq!(state_bar(&h, "nova"), TOKENS.muted, "pending");

    // Live: the states as the daemon pushes them.
    push_step(&handle, "rp0002", step("razvij", "agent", "done", &["t1"], Some("JPG je izvezen.")));
    push_step(&handle, "rp0002", step("nova", "app", "done", &["t2"], None));
    push_step(&handle, "rp0002", json!({"id": "retus", "kind": "agent", "state": "failed", "tasks": ["t3"], "error": "PhotoCraft nije odgovorio"}));
    until(&mut h, "pushed", |a| a.state.recipes.run.as_ref().unwrap().info.steps.iter().any(|s| s.id == "retus" && !s.tasks.is_empty()));
    assert_eq!(state_bar(&h, "razvij"), TOKENS.ok);
    assert_eq!(state_bar(&h, "nova"), TOKENS.ok);
    assert_eq!(state_bar(&h, "retus"), TOKENS.danger);
    let run: RecipeRunSummary = serde_json::from_value(summary("rp0002", "Od RAW-a do strane", "failed")).unwrap();
    handle.push(&Push::Recipe(run));
    until(&mut h, "failed", |a| a.state.recipes.run.as_ref().unwrap().info.summary.state.is_terminal());
    h.get_by_role_and_label(Role::Button, "Nastavi");
    assert!(h.query_by_role_and_label(Role::Button, "Otkaži").is_none());

    // A step's details, and its task.
    h.get_by_role_and_label(Role::Button, "Korak retus").click();
    h.run_steps(2);
    h.get_by_role_and_label(Role::Label, "Korak retus");
    h.get_by_label("Dangerously skip permissions (korak recepta)");
    h.get_by_label("Retuširaj fotografiju.");
    h.get_by_label("PhotoCraft nije odgovorio");
    h.get_by_role_and_label(Role::Button, "Otvori zadatak t3").click();
    h.run_steps(2);
    assert_eq!((h.state().state.screen, h.state().state.open_task.as_deref()), (Screen::Tasks, Some("t3")));
    // Back on the Recipes screen the run is still watched; „← Recepti“ leaves it.
    h.state_mut().state.screen = Screen::Recipes;
    h.run_steps(2);
    h.get_by_role_and_label(Role::Button, "← Recepti").click();
    h.run_steps(2);
    assert!(h.state().state.recipes.run.is_none());
    handle.stop();
}

#[test]
fn the_judges_decision_and_the_pick() {
    let (_dir, handle, daemon, mut h) = start();
    h.get_by_role_and_label(Role::RadioButton, "Pokretanje rp0001").click();
    until(&mut h, "opened", |a| a.state.recipes.run.is_some());
    assert!(node(&h, "a").right() < node(&h, "sudija").left() && node(&h, "b").right() < node(&h, "sudija").left());
    h.get_by_label("ODLUKA SUDIJE · korak sudija");
    h.get_by_label("Sudija predlaže: B");
    h.get_by_label("• Čistije putanje");
    h.get_by_label("• Manje čvorova");
    h.get_by_role_and_label(Role::Button, "Izaberi A");
    h.get_by_role_and_label(Role::Button, "Izaberi B").click();
    until(&mut h, "picked", |a| a.state.recipes.run.as_ref().unwrap().picked.is_some());
    assert_eq!(daemon.picks.lock().unwrap().clone(), [json!({"id": "rp0001", "step": "b"})]);
    h.get_by_label("Rezultat se otvara u VectorCraft.");
    h.get_by_role_and_label(Role::Button, "Otvori zadatak").click();
    h.run_steps(2);
    assert_eq!((h.state().state.screen, h.state().state.open_task.as_deref()), (Screen::Tasks, Some("pr0009")));
    handle.stop();
}

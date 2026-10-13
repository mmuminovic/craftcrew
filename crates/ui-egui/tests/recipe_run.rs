//! A recipe run on the Recipes screen with `egui_kittest`, linked to a fake daemon: the graph of
//! its steps in layers, the state colors changing as steps are pushed, the red frame of a step in
//! "Dangerously skip permissions", a step's details and its task; and for "better of two" the
//! judge's decision with "Pick A" / "Pick B" (`recipes.pick`).

// Tests: unwrapping and panicking on failure is fine here (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use craftcrew_ipc::{Ctx, Handler, Server, ServerHandle};
use craftcrew_proto::ipc::{PROTOCOL_VERSION, Push, RecipeRunSummary, RecipeStepInfo};
use craftcrew_ui_egui::CraftCrewApp;
use craftcrew_ui_egui::link::{DaemonLink, LinkConfig};
use craftcrew_ui_egui::state::{Screen, UiState};
use craftcrew_ui_egui::theme::TOKENS;
use egui::accesskit::Role;
use egui::{Color32, Rect};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use serde_json::{Value, json};

fn harness(app: CraftCrewApp) -> Harness<'static, CraftCrewApp> {
    Harness::builder().with_size(egui::vec2(1280.0, 1000.0)).build_ui_state(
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

fn step(id: &str, kind: &str, state: &str, tasks: &[&str], output: Option<&str>) -> Value {
    json!({"id": id, "kind": kind, "state": state, "tasks": tasks, "output": output})
}

fn plan(id: &str, kind: &str, needs: &[&str], apps: &[&str], what: &str, permission: Option<&str>, agent: Option<&str>) -> Value {
    json!({"id": id, "kind": kind, "needs": needs, "apps": apps, "what": what, "permission": permission,
        "permission_source": permission.map(|_| "recipe step"), "agent": agent})
}

fn summary(id: &str, name: &str, state: &str) -> Value {
    json!({"id": id, "name": name, "state": state, "created_at": 0})
}

/// RAW → retouch (dangerous) → onto a new page; the page made beside the retouching.
fn raw_run() -> Value {
    let mut run = summary("rp0002", "From RAW to a page", "running");
    run["plan"] = json!([
        plan("develop", "agent", &[], &["lightcraft"], "Develop the RAW.", Some("standard"), Some("claude")),
        plan("retouch", "agent", &["develop"], &["photocraft"], "Retouch the photo.", Some("dangerous"), Some("codex")),
        plan("page", "app", &[], &["designcraft"], "file.new", Some("standard"), None),
        plan("compose", "transfer", &["retouch", "page"], &["photocraft", "designcraft"], "PhotoCraft → DesignCraft", Some("standard"), None),
    ]);
    run["steps"] = json!([
        step("develop", "agent", "running", &["t1"], None),
        step("retouch", "agent", "pending", &[], None),
        step("page", "app", "pending", &[], None),
        step("compose", "transfer", "pending", &[], None),
    ]);
    run
}

fn better_of_two() -> Value {
    let mut run = summary("rp0001", "Better of two", "done");
    run["plan"] = json!([
        plan("a", "agent", &[], &["vectorcraft"], "Simplify the logo.", Some("standard"), Some("claude")),
        plan("b", "agent", &[], &["vectorcraft"], "Simplify the logo.", Some("standard"), Some("codex")),
        plan("judge", "agent", &["a", "b"], &["vectorcraft"], "Compare the two solutions.", Some("read"), Some("claude")),
    ]);
    run["steps"] = json!([
        step("a", "agent", "done", &["ta"], Some("I removed the shadows.")),
        step("b", "agent", "done", &["tb"], Some("I merged the shapes.")),
        step("judge", "agent", "done", &["tj"], Some("Here:\n{\"winner\": \"b\", \"reasons\": [\"Cleaner paths\", \"Fewer nodes\"]}")),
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
            "recipes.runs" => Ok(json!([summary("rp0002", "From RAW to a page", "running"), summary("rp0001", "Better of two", "done")])),
            "recipes.get" => match params["id"].as_str() {
                Some("rp0002") => Ok(raw_run()),
                Some("rp0001") => Ok(better_of_two()),
                _ => Err("none".into()),
            },
            "recipes.pick" => {
                self.picks.lock().unwrap().push(params);
                Ok(json!({"task": {"id": "pr0009", "kind": "transfer", "state": "running", "apps": ["vectorcraft"], "agent": null,
                    "permission": "standard", "title": "Pick: b", "created_at": 0, "started_at": 0, "finished_at": null}}))
            }
            _ => Err("none".into()),
        }
    }
}

fn start() -> (tempfile::TempDir, ServerHandle, FakeDaemon, Harness<'static, CraftCrewApp>) {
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
    until(&mut h, "runs", |a| a.state.recipes.runs.is_some());
    (dir, handle, daemon, h)
}

fn node(h: &Harness<'static, CraftCrewApp>, id: &str) -> Rect {
    h.get_by_role_and_label(Role::Button, &format!("Step {id}")).rect()
}

/// The painted rectangles: where, filled with, framed with.
fn rects(h: &Harness<'static, CraftCrewApp>) -> Vec<(Rect, Color32, egui::Stroke)> {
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
fn frame(h: &Harness<'static, CraftCrewApp>, id: &str) -> egui::Stroke {
    let at = node(h, id);
    rects(h).into_iter().find(|(r, _, _)| (r.min - at.min).length() < 1.0 && (r.max - at.max).length() < 1.0).unwrap().2
}

/// The color of a node's state bar (the thin rectangle on its left).
fn state_bar(h: &Harness<'static, CraftCrewApp>, id: &str) -> Color32 {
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
    h.get_by_role_and_label(Role::RadioButton, "Run rp0002").click();
    until(&mut h, "opened", |a| a.state.recipes.run.is_some());
    h.get_by_label("From RAW to a page");
    h.get_by_label("rp0002");

    // In layers by `needs`: RAW, then retouching with the new page beside it, then the page.
    let (develop, retouch, page, compose) = (node(&h, "develop"), node(&h, "retouch"), node(&h, "page"), node(&h, "compose"));
    assert!(develop.right() < retouch.left() && retouch.right() < compose.left(), "{develop:?} {retouch:?} {compose:?}");
    assert_eq!(page.left(), retouch.left(), "made beside the retouching");
    assert!(page.top() > retouch.bottom() || page.bottom() < retouch.top());
    // "Dangerously skip permissions": a red frame, on that step only.
    assert_eq!(frame(&h, "retouch").color, TOKENS.danger);
    assert!(["develop", "page", "compose"].iter().all(|id| frame(&h, id).color != TOKENS.danger));
    assert_eq!(state_bar(&h, "page"), TOKENS.muted, "pending");

    // Live: the states as the daemon pushes them.
    push_step(&handle, "rp0002", step("develop", "agent", "done", &["t1"], Some("The JPG is exported.")));
    push_step(&handle, "rp0002", step("page", "app", "done", &["t2"], None));
    push_step(&handle, "rp0002", json!({"id": "retouch", "kind": "agent", "state": "failed", "tasks": ["t3"], "error": "PhotoCraft did not answer"}));
    until(&mut h, "pushed", |a| a.state.recipes.run.as_ref().unwrap().info.steps.iter().any(|s| s.id == "retouch" && !s.tasks.is_empty()));
    assert_eq!(state_bar(&h, "develop"), TOKENS.ok);
    assert_eq!(state_bar(&h, "page"), TOKENS.ok);
    assert_eq!(state_bar(&h, "retouch"), TOKENS.danger);
    let run: RecipeRunSummary = serde_json::from_value(summary("rp0002", "From RAW to a page", "failed")).unwrap();
    handle.push(&Push::Recipe(run));
    until(&mut h, "failed", |a| a.state.recipes.run.as_ref().unwrap().info.summary.state.is_terminal());
    h.get_by_role_and_label(Role::Button, "Resume");
    assert!(h.query_by_role_and_label(Role::Button, "Cancel").is_none());

    // A step's details, and its task.
    h.get_by_role_and_label(Role::Button, "Step retouch").click();
    h.run_steps(2);
    h.get_by_role_and_label(Role::Label, "Step retouch");
    h.get_by_label("Dangerously skip permissions (recipe step)");
    h.get_by_label("Retouch the photo.");
    h.get_by_label("PhotoCraft did not answer");
    h.get_by_role_and_label(Role::Button, "Open task t3").click();
    h.run_steps(2);
    assert_eq!((h.state().state.screen, h.state().state.open_task.as_deref()), (Screen::Tasks, Some("t3")));
    // Back on the Recipes screen the run is still watched; "← Recipes" leaves it.
    h.state_mut().state.screen = Screen::Recipes;
    h.run_steps(2);
    h.get_by_role_and_label(Role::Button, "← Recipes").click();
    h.run_steps(2);
    assert!(h.state().state.recipes.run.is_none());
    handle.stop();
}

#[test]
fn the_judges_decision_and_the_pick() {
    let (_dir, handle, daemon, mut h) = start();
    h.get_by_role_and_label(Role::RadioButton, "Run rp0001").click();
    until(&mut h, "opened", |a| a.state.recipes.run.is_some());
    assert!(node(&h, "a").right() < node(&h, "judge").left() && node(&h, "b").right() < node(&h, "judge").left());
    h.get_by_label("JUDGE'S DECISION · step judge");
    h.get_by_label("The judge suggests: B");
    h.get_by_label("• Cleaner paths");
    h.get_by_label("• Fewer nodes");
    h.get_by_role_and_label(Role::Button, "Pick A");
    h.get_by_role_and_label(Role::Button, "Pick B").click();
    until(&mut h, "picked", |a| a.state.recipes.run.as_ref().unwrap().picked.is_some());
    assert_eq!(daemon.picks.lock().unwrap().clone(), [json!({"id": "rp0001", "step": "b"})]);
    h.get_by_label("The result opens in VectorCraft.");
    h.get_by_role_and_label(Role::Button, "Open task").click();
    h.run_steps(2);
    assert_eq!((h.state().state.screen, h.state().state.open_task.as_deref()), (Screen::Tasks, Some("pr0009")));
    handle.stop();
}

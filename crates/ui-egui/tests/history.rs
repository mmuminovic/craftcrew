//! The history of the Tasks screen with `egui_kittest`, linked to a fake daemon: today's numbers,
//! the table (no money anywhere), filters, search, pages.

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
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use serde_json::{Value, json};

fn harness(app: CraftCrewApp) -> Harness<'static, CraftCrewApp> {
    Harness::builder().with_size(egui::vec2(1500.0, 1400.0)).build_ui_state(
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

#[derive(Clone, Default)]
struct FakeDaemon {
    asked: Arc<Mutex<Vec<Value>>>,
}

impl Handler for FakeDaemon {
    fn handle(&self, _: &mut Ctx, method: &str, params: Value) -> Result<Value, String> {
        match method {
            "hello" => Ok(json!({"protocol": PROTOCOL_VERSION, "version": "test", "pid": 1})),
            "tasks.list" | "apps.list" => Ok(json!([])),
            "doctor" => Ok(json!({"agents": [], "apps": [], "updates": [], "shell_api_vars": [], "daemon_api_vars": []})),
            "config.get" => Err("none".into()),
            "tasks.stats" => Ok(json!({"since": 0, "total": 13, "by_agent": [["claude", 8], ["codex", 5]],
                "by_app": [["vectorcraft", 9], ["photocraft", 4]], "done": 11, "failed": 1, "cancelled": 0, "active": 1, "limit_hits": 2})),
            "tasks.history" => {
                self.asked.lock().unwrap().push(params.clone());
                let offset = params["offset"].as_u64().unwrap_or(0);
                let rows: Vec<Value> = (0..25)
                    .map(|i| {
                        let n = offset + i;
                        json!({"id": format!("t{n:05}"), "kind": "agent", "state": if n == 1 { "failed" } else { "done" },
                            "apps": ["vectorcraft"], "agent": if n.is_multiple_of(2) { "claude" } else { "codex" },
                            "permission": if n == 2 { "dangerous" } else { "standard" }, "title": format!("Task number {n}"),
                            // The first row has a moment (2026-10-12 18:34 UTC); the rest only the daemon's text.
                            "created_at": if n == 0 { 1_791_830_051_000_i64 } else { 0 }, "started_at": 0, "finished_at": 65_000,
                            "usage": if n == 0 { json!({"input_tokens": 12_400, "output_tokens": 830, "turns": 3}) } else { json!(null) },
                            "when": "12.10. 20:34"})
                    })
                    .collect();
                Ok(json!({"total": 60, "offset": offset, "tasks": rows}))
            }
            other => Err(format!("unknown method \"{other}\"")),
        }
    }
}

#[test]
fn the_history_its_numbers_filters_and_pages() {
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
    h.state_mut().state.screen = Screen::Tasks;
    until(&mut h, "history", |a| a.state.history.result.is_some() && a.state.history.stats.is_some());
    let last = || daemon.asked.lock().unwrap().last().cloned().unwrap();
    assert_eq!(last(), json!({"offset": 0, "limit": 25}));

    // Today's numbers.
    h.get_by_role_and_label(Role::Label, "Today");
    h.get_by_label("13");
    h.get_by_label("done 11 · failed 1 · running 1");
    h.get_by_label("Claude 8 · Codex 5");
    h.get_by_label("VectorCraft 9 · PhotoCraft 4");
    h.get_by_label("92 %");
    h.get_by_label("2×");

    // When: the computer's own time, written as in the rest of the window (18:34 UTC is 20:34
    // two hours east, and the next day nine hours east); a row without a moment keeps the
    // daemon's text.
    h.state_mut().state.clock = craftcrew_ui_egui::clock::Clock::fixed(2);
    h.run_steps(2);
    h.get_by_label("12 Oct 20:34");
    assert!(h.query_all_by_label("12.10. 20:34").count() >= 20);
    h.state_mut().state.clock = craftcrew_ui_egui::clock::Clock::fixed(9);
    h.run_steps(2);
    h.get_by_label("13 Oct 03:34");
    assert!(h.query_by_label("12 Oct 20:34").is_none());

    // The table: duration, turns and tokens as reported; a dangerous row's badge; no money.
    h.get_by_label("Task number 0");
    h.get_by_label("12,400 / 830");
    h.get_by_label("3");
    assert!(h.query_all_by_label("1 min 05 s").count() >= 25);
    h.get_by_label("Skip permissions");
    assert!(h.query_all(egui_kittest::kittest::By::new().label_contains("$")).next().is_none());
    assert!(h.query_all(egui_kittest::kittest::By::new().label_contains("USD")).next().is_none());
    h.get_by_label("1–25 of 60");

    // Pages.
    h.get_by_role_and_label(Role::Button, "Next").click();
    until(&mut h, "page 2", |_| last()["offset"] == 25);
    h.get_by_label("Task number 25");
    h.get_by_label("26–50 of 60");
    h.get_by_role_and_label(Role::Button, "Next").click();
    until(&mut h, "page 3", |_| last()["offset"] == 50);
    assert!(h.get_by_role_and_label(Role::Button, "Next").accesskit_node().is_disabled(), "the last page");

    // Filters start from the first page again.
    // The first combo box is the app's.
    h.query_all_by_role(Role::ComboBox).next().unwrap().click();
    h.run_steps(2);
    h.get_by_label("PhotoCraft").click();
    until(&mut h, "app", |_| last().get("app").is_some());
    assert_eq!(last(), json!({"offset": 0, "limit": 25, "app": "photocraft"}));
    h.get_by_role_and_label(Role::Button, "Today").click();
    until(&mut h, "today", |_| last().get("days").is_some());
    assert_eq!(last()["days"], 1);
    // The last text field: the first is the top bar's search.
    h.query_all_by_role(Role::TextInput).last().unwrap().focus();
    h.run_steps(1);
    h.query_all_by_role(Role::TextInput).last().unwrap().type_text("logo");
    until(&mut h, "search", |_| last().get("query").is_some());
    assert_eq!(last()["query"], "logo");

    // A row opens its task; "All tasks" goes back.
    h.get_by_label("Task number 0").click();
    h.run_steps(2);
    assert_eq!(h.state().state.open_task.as_deref(), Some("t00000"));
    h.get_by_role_and_label(Role::Button, "All tasks").click();
    h.run_steps(2);
    assert_eq!(h.state().state.open_task, None);
    handle.stop();
}

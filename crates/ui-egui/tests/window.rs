//! The main window rendered with `egui_kittest`, without a daemon.

// Tests: unwrapping and panicking on failure is fine here (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use craftcrew_proto::ipc::{AgentLogin, AgentStatus, DoctorReport, HelloReply};
use craftcrew_proto::{AgentKind, PermissionMode, TaskKind, TaskState};
use craftcrew_ui_egui::CraftCrewApp;
use craftcrew_ui_egui::state::{LinkEvent, Screen, UiState};
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};

fn harness(state: UiState) -> Harness<'static, CraftCrewApp> {
    let mut h = Harness::builder().with_size(egui::vec2(1280.0, 800.0)).build_ui_state(
        |ui, app: &mut CraftCrewApp| {
            app.logic(ui.ctx());
            app.ui(ui);
        },
        CraftCrewApp::new(state),
    );
    h.run();
    h
}

#[test]
fn without_a_daemon_the_window_says_why() {
    let h = harness(UiState::unavailable("cannot connect to /tmp/craftcrew.sock"));
    // The sidebar's name; the top bar's one agents indicator (not known yet: each agent's state is
    // in its name and its menu) and the place for "Stop all".
    h.get_by_label("CraftCrew");
    h.get_by_role_and_label(Role::Button, "Agents: Claude · …, Codex · …");
    let stop = h.get_by_label("Stop all");
    assert!(stop.accesskit_node().is_disabled(), "nothing to stop without a daemon");
    // The left menu (the first item's text is also the screen's title).
    for screen in Screen::ALL {
        h.get_by_role_and_label(Role::Tab, screen.label());
    }
    h.get_by_role_and_label(Role::Label, "Apps");
    // The message in the screen says why; the sidebar's quiet line says it is not there.
    h.get_by_label("CraftCrew does not work without the daemon");
    h.get_by_label("The daemon is not available: cannot connect to /tmp/craftcrew.sock");
    h.get_by_label("Daemon not available");
}

#[test]
fn the_menu_switches_screens() {
    let mut h = harness(UiState::unavailable("x"));
    h.get_by_role_and_label(Role::Tab, "Updates").click();
    h.run();
    assert_eq!(h.state().state.screen, Screen::Updates);
    // The screen's title (the menu item has the same text).
    assert_eq!(h.query_all_by_label("Updates").count(), 2);
}

#[test]
fn connected_with_badges_and_running_tasks() {
    let mut state = UiState::default();
    state.apply(LinkEvent::Connected(HelloReply { protocol: 1, version: "0.1.0".into(), pid: 42, ..Default::default() }));
    let agent = |agent, login, method: &str| AgentStatus {
        agent,
        path: None,
        version: None,
        login,
        auth_method: Some(method.into()),
        subscription_type: None,
        problem: (login != AgentLogin::Subscription).then(|| "Log in.".into()),
    };
    state.apply(LinkEvent::Doctor(DoctorReport {
        agents: vec![agent(AgentKind::Claude, AgentLogin::Subscription, "claude.ai"), agent(AgentKind::Codex, AgentLogin::ApiKey, "API key")],
        apps: vec![],
        updates: vec![],
        shell_api_vars: vec![],
        daemon_api_vars: vec![],
        narration: Default::default(),
        gemini_user_mcp_servers: vec![],
        deps: vec![],
        codex_user: Default::default(),
        cli_checks: vec![],
        capabilities: vec![],
        settings: Default::default(),
    }));
    state.apply(LinkEvent::Tasks(vec![craftcrew_proto::ipc::TaskSummary {
        id: "abc123".into(),
        kind: TaskKind::Agent,
        state: TaskState::Running,
        apps: vec![],
        agent: Some(AgentKind::Codex),
        permission: PermissionMode::Dangerous,
        title: "x".into(),
        created_at: 0,
        started_at: Some(0),
        finished_at: None,
        session: None,
        fresh_reason: None,
        crew_role: None,
        crew_step: None,
        intent: None,
        phase: None,
        template: None,
        end_reason: None,
    }]));
    let mut h = harness(state);
    h.get_by_role_and_label(Role::Button, "Agents: Claude · claude.ai, Codex · no subscription");
    // The permission chip: the default mode, and the one task that skips permissions.
    h.get_by_label("Standard · 1 skip");
    h.get_by_label("Daemon connected");
    let stop = h.get_by_label("Stop all");
    assert!(!stop.accesskit_node().is_disabled());
    // First the question, with the tasks it stops; nothing before the answer.
    stop.click();
    h.run();
    assert_eq!(h.state().state.dialog, Some(craftcrew_ui_egui::state::Dialog::StopAll));
    h.get_by_label("Stop all tasks (1)?");
    assert!(h.state().state.notices.is_empty());
    h.get_by_role_and_label(Role::Button, "Cancel").click();
    h.run();
    assert_eq!(h.state().state.dialog, None);
    // Answered: without a link the request cannot go out, and the window says so.
    h.get_by_label("Stop all").click();
    h.run();
    h.get_by_role_and_label(Role::Button, "Stop all (1)").click();
    h.run();
    assert_eq!(h.state().state.notices.last_text(), Some("The daemon is not connected."));
    h.get_by_label("The daemon is not connected.");
}

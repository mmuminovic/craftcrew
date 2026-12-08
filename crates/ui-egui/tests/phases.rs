//! Work in phases on the Sessions screen with `egui_kittest`: the composer's Plan first,
//! Auto-accept and Auto-next (and what `sessions.send` gets), the big-request hint; the plan's
//! card and its decisions; the phase strip in every state with the project's auto modes and
//! "Cancel project"; a phase's card (Not done, files, previews, notes) and its decisions, Improve
//! needing a comment; the later look at a phase approved automatically; "Send" while a decision
//! waits (a plain message: talk about what waits, never a decision); a change the agent offers in
//! such talk as "Improve with this"; why an automatic run stopped; the summary once it is done.

// Tests: unwrapping and panicking on failure is fine here (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use craftcrew_ipc::{Ctx, Handler, Server};
use craftcrew_proto::ipc::PROTOCOL_VERSION;
use craftcrew_ui_egui::CraftCrewApp;
use craftcrew_ui_egui::link::{DaemonLink, LinkConfig};
use craftcrew_ui_egui::phases_view::{AUTO_ACCEPT_HINT, PLAN_FIRST_HINT};
use craftcrew_ui_egui::prompt_bar::{MODE_HINTS, Mode, SEND_KEYS};
use craftcrew_ui_egui::state::{Screen, UiState};
use egui::accesskit::{Role, Toggled};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use serde_json::{Value, json};

fn harness(app: CraftCrewApp) -> Harness<'static, CraftCrewApp> {
    Harness::builder().with_size(egui::vec2(1400.0, 1000.0)).build_ui_state(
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
        assert!(started.elapsed() < Duration::from_secs(10), "{what}: {:#?}", h.state().state.prompt);
        std::thread::sleep(Duration::from_millis(10));
    }
}

const PLAN: &str = "I would do it in two phases.\n\n```craftcrew-plan\n{\"brief\": \"A fox logo and a poster\", \"phases\": [\
    {\"id\": \"logo\", \"title\": \"The logo\", \"deliverable\": \"logo.svg\", \"review\": \"Look at the logo\", \"done\": [\"One logo\"], \"apps\": [\"vectorcraft\"]},\
    {\"id\": \"poster\", \"title\": \"The poster\", \"deliverable\": \"poster.png\", \"review\": \"Look at the poster\", \"done\": [\"A4\"], \"apps\": [\"photocraft\"]}],\
    \"missing\": [\"The real logo file\"], \"assumptions\": [\"Orange fox\"]}\n```";

fn plan_json() -> Value {
    json!({"brief": "A fox logo and a poster", "phases": [
        {"id": "logo", "title": "The logo", "deliverable": "logo.svg", "review": "Look at the logo", "done": ["One logo"], "apps": ["vectorcraft"]},
        {"id": "poster", "title": "The poster", "deliverable": "poster.png", "review": "Look at the poster", "done": ["A4"], "apps": ["photocraft"]}],
        "missing": ["The real logo file"], "assumptions": ["Orange fox"]})
}

fn report(summary: &str, not_done: &[&str], notes: &[&str]) -> Value {
    json!({"summary": summary, "done": ["One logo"], "not_done": not_done, "files": ["vectorcraft/v1/logo.svg"],
        "previews": ["work/previews/phase-01/frame.png"], "notes": notes})
}

fn phase(n: u32, id: &str, state: &str, iteration: u32, auto: bool, report: Option<Value>) -> Value {
    json!({"n": n, "id": id, "title": format!("The {id}"), "state": state, "iteration": iteration, "task": format!("p{n}v{iteration}"),
        "report": report, "auto_approved": auto, "updated_at": 0})
}

fn project(state: &str, phases: Vec<Value>, extra: Value) -> Value {
    let mut p = json!({"id": "pr1", "session": "s1", "state": state, "plan_task": "t1", "plan_version": 1, "plan": plan_json(),
        "asking": false, "auto_accept": false, "auto_next": false, "phases": phases, "created_at": 0, "updated_at": 0});
    if let (Some(p), Some(extra)) = (p.as_object_mut(), extra.as_object()) {
        for (k, v) in extra {
            p.insert(k.clone(), v.clone());
        }
    }
    p
}

/// A message of session `s1`.
fn message(id: &str, prompt: &str, answer: Option<&str>) -> Value {
    json!({
        "task": {"id": id, "kind": "agent", "state": "done", "apps": ["vectorcraft"], "agent": "claude", "permission": "standard",
            "title": prompt, "created_at": 0, "started_at": 0, "finished_at": 1_000, "session": "s1",
            "batch_id": null, "prompt": prompt, "permission_source": null, "session_id": "abc", "workdir": "/tmp/none/sessions/s1",
            "final_text": answer, "error": null, "model": null, "max_turns": null, "usage": null},
        "events": [],
        "approvals": []
    })
}

fn info(project: Value, messages: Vec<Value>) -> Value {
    json!({"id": "s1", "title": "Fox poster", "workdir": "/tmp/none/sessions/s1", "created_at": 0, "updated_at": 1_000,
        "message_count": messages.len(), "state": "done", "agent": "claude", "mode": "single", "project": project, "messages": messages})
}

#[derive(Clone)]
struct FakeDaemon {
    calls: Arc<Mutex<Vec<(String, Value)>>>,
    /// The open session (`sessions.get`); `phases.*` answer with its project.
    session: Arc<Mutex<Value>>,
    /// `sessions.auto_accept` in config.toml.
    auto_accept: bool,
}

impl FakeDaemon {
    fn new(session: Value, auto_accept: bool) -> Self {
        Self { calls: Arc::default(), session: Arc::new(Mutex::new(session)), auto_accept }
    }

    fn calls(&self, method: &str) -> Vec<Value> {
        self.calls.lock().unwrap().iter().filter(|(m, _)| m == method).map(|(_, p)| p.clone()).collect()
    }
}

impl Handler for FakeDaemon {
    fn handle(&self, _: &mut Ctx, method: &str, params: Value) -> Result<Value, String> {
        self.calls.lock().unwrap().push((method.to_owned(), params.clone()));
        let session = self.session.lock().unwrap().clone();
        match method {
            "hello" => Ok(json!({"protocol": PROTOCOL_VERSION, "version": "test", "pid": 1})),
            "tasks.list" | "approvals.list" | "tasks.events" | "skills.list" => Ok(json!([])),
            "apps.list" => Ok(json!([
                {"app": "vectorcraft", "state": "not_running", "installed": true, "path": "/Applications/VectorCraft.app",
                    "version": "0.9.0", "running": false, "pid": null, "control_port": null, "channel": "no_answer"},
                {"app": "photocraft", "state": "not_running", "installed": true, "path": "/Applications/PhotoCraft.app",
                    "version": "0.7.0", "running": false, "pid": null, "control_port": null, "channel": "no_answer"}
            ])),
            "doctor" => Ok(json!({"agents": [], "apps": [], "updates": [], "shell_api_vars": [], "daemon_api_vars": []})),
            "config.get" => Ok(json!({"value": match params["key"].as_str() {
                Some("default_agent") => "claude",
                Some("default_permission") => "standard",
                Some("confirm_dangerous") => "true",
                Some("sessions.default_mode") => "single",
                Some("sessions.auto_accept") => if self.auto_accept { "true" } else { "false" },
                _ => return Err("unknown key".into()),
            }})),
            "sessions.list" => {
                let mut s = session.clone();
                if let Some(s) = s.as_object_mut() {
                    s.remove("messages");
                }
                Ok(json!([s]))
            }
            "sessions.get" => Ok(session),
            "sessions.send" => {
                Ok(json!({"session": {"id": "s9", "title": "New", "workdir": "/tmp/none/sessions/s9", "created_at": 0, "updated_at": 1,
                    "message_count": 1, "state": "queued", "agent": "claude"},
                "task": {"id": "t9", "kind": "agent", "state": "queued", "apps": [], "agent": "claude", "permission": "read",
                    "title": "x", "created_at": 0, "started_at": null, "finished_at": null, "session": "s9"}}))
            }
            m if m.starts_with("phases.") => Ok(session["project"].clone()),
            _ => Err(format!("unknown method {method}")),
        }
    }
}

/// The app on the Sessions screen with `daemon`; `open`: the session open (loaded).
fn start(daemon: &FakeDaemon, open: bool) -> Harness<'static, CraftCrewApp> {
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("craftcrew.sock");
    let server = Server::bind(&socket).unwrap();
    let served = daemon.clone();
    std::thread::spawn(move || server.run(served));
    // The socket's folder stays while the test runs.
    std::mem::forget(dir);
    let link =
        DaemonLink::spawn(LinkConfig { socket, client: "test".into(), starter: None, retry: Duration::from_millis(50) }, egui::Context::default());
    let mut state = UiState { screen: Screen::Sessions, ..UiState::default() };
    if open {
        state.sessions.open = Some("s1".into());
    }
    let mut h = harness(CraftCrewApp::new(state).with_link(link));
    h.ctx.global_style_mut(|s| s.interaction.tooltip_delay = 0.0);
    until(&mut h, "ready", |a| a.state.prompt.seeded && (!open || a.state.sessions.view.as_ref().is_some_and(|v| v.id() == "s1")));
    h
}

fn write(h: &mut Harness<'static, CraftCrewApp>, text: &str) {
    h.state_mut().state.prompt.text = text.into();
    h.run_steps(3);
}

fn toggled(h: &Harness<'static, CraftCrewApp>, label: &str) -> bool {
    h.get_by_role_and_label(Role::CheckBox, label).accesskit_node().toggled() == Some(Toggled::True)
}

fn disabled(h: &Harness<'static, CraftCrewApp>, role: Role, label: &str) -> bool {
    h.get_by_role_and_label(role, label).accesskit_node().is_disabled()
}

/// The composer's mode now.
fn mode(h: &Harness<'static, CraftCrewApp>) -> Mode {
    craftcrew_ui_egui::prompt_bar::mode(&h.state().state)
}

/// Opens the composer's Options (the lowest "Options").
fn options(h: &mut Harness<'static, CraftCrewApp>) {
    h.get_all_by_role_and_label(Role::Button, "Options").max_by(|a, b| a.rect().min.y.total_cmp(&b.rect().min.y)).unwrap().click();
    h.run_steps(4);
}

#[test]
fn plan_first_and_the_auto_modes_go_with_the_message() {
    let daemon = FakeDaemon::new(info(json!(null), vec![]), true);
    let mut h = start(&daemon, false);
    // Work by default; the auto modes (in Options) only with Plan first, Auto-accept from the
    // settings.
    assert_eq!(mode(&h), Mode::Work);
    h.get_by_role_and_label(Role::Button, "Plan first").hover();
    h.run_steps(2);
    h.get_by_label(MODE_HINTS[1]);
    options(&mut h);
    assert!(disabled(&h, Role::CheckBox, "Auto-accept") && disabled(&h, Role::CheckBox, "Auto-next"));
    assert!(toggled(&h, "Auto-accept") && !toggled(&h, "Auto-next"), "Auto-accept comes from sessions.auto_accept");
    h.key_press(egui::Key::Escape);
    h.run_steps(2);

    // A big request: more than 40 words, or two apps. The hint turns Plan first on.
    write(&mut h, "Draw a fox");
    assert!(h.query_by_label("Big request — work in phases?").is_some(), "two apps chosen");
    h.state_mut().state.prompt.apps.remove(&craftcrew_proto::CraftApp::PhotoCraft);
    h.run_steps(3);
    assert!(h.query_by_label("Big request — work in phases?").is_none(), "one app, few words");
    write(&mut h, &"word ".repeat(41));
    h.get_by_role_and_label(Role::Button, "Use Plan first").hover();
    h.run_steps(2);
    h.get_by_label(PLAN_FIRST_HINT);
    h.get_by_role_and_label(Role::Button, "Use Plan first").click();
    h.run_steps(3);
    assert!(mode(&h) == Mode::PlanFirst && h.query_by_label("Big request — work in phases?").is_none());
    options(&mut h);
    assert!(!disabled(&h, Role::CheckBox, "Auto-accept"));
    h.get_by_role_and_label(Role::CheckBox, "Auto-accept").hover();
    h.run_steps(2);
    h.get_by_label(AUTO_ACCEPT_HINT);
    h.get_by_role_and_label(Role::CheckBox, "Auto-next").click();
    h.run_steps(2);
    h.key_press(egui::Key::Escape);
    h.run_steps(2);

    write(&mut h, "A promo video in phases");
    h.get_by_role_and_label(Role::Button, &format!("Send  {SEND_KEYS}")).click();
    until(&mut h, "sent", |_| !daemon.calls("sessions.send").is_empty());
    let sent = daemon.calls("sessions.send").remove(0);
    assert_eq!(
        (sent["plan_first"].clone(), sent["auto_accept"].clone(), sent["auto_next"].clone()),
        (json!(true), json!(true), json!(true)),
        "{sent}"
    );
    // Once sent, the session's next messages go the same way until the user changes it.
    until(&mut h, "sent", |a| !a.state.prompt.sending);
    assert!(h.state().state.prompt.plan_first);
    assert_eq!(h.state().state.prompt.auto_next, Some(true));
}

#[test]
fn the_plan_card_and_its_three_decisions() {
    let p = project("plan_review", vec![phase(1, "logo", "pending", 0, false, None), phase(2, "poster", "pending", 0, false, None)], json!({}));
    let daemon = FakeDaemon::new(info(p, vec![message("t1", "A fox logo and a poster", Some(PLAN))]), false);
    let mut h = start(&daemon, true);
    assert_eq!(h.query_all_by_label("A fox logo and a poster").count(), 2, "the message, and the plan's brief");
    h.get_by_label("I would do it in two phases.");
    h.get_by_label("Plan · 2 phases");
    h.get_by_label("The logo");
    h.get_by_label("Delivers: poster.png");
    h.get_by_label("You review: Look at the logo");
    h.get_by_label("Missing material");
    h.get_by_label("The real logo file");
    h.get_by_label("Assumptions");
    h.get_by_label("Orange fox");
    assert!(h.query_by_label_contains("```craftcrew-plan").is_none(), "the block is the card");
    // The strip: both phases pending, the plan waits.
    h.get_by_role_and_label(Role::Button, "Phase 1 logo: pending");
    h.get_by_label("The plan waits for your decision");
    // The plan's criteria, what it builds on and what to look at first are on the card too.
    h.get_by_label("Done when: One logo");
    // Send is a message like any other meanwhile (the daemon answers it as talk about the plan):
    // a question never reruns the plan. Templates and a new plan wait until this work is over.
    h.get_by_role_and_label(Role::Button, &format!("Send  {SEND_KEYS}"));
    assert!(h.query_by_role_and_label(Role::Button, "Improve the plan").is_none());
    assert!(h.query_by_role_and_label(Role::Button, "Plan first").is_none() && h.query_by_role_and_label(Role::Button, "Template").is_none());
    write(&mut h, "Why two phases?");
    h.get_by_role_and_label(Role::Button, &format!("Send  {SEND_KEYS}")).click();
    until(&mut h, "asked", |_| !daemon.calls("sessions.send").is_empty());
    let asked = daemon.calls("sessions.send").remove(0);
    assert_eq!((asked["id"].clone(), asked["prompt"].clone()), (json!("s1"), json!("Why two phases?")), "{asked}");
    assert!(asked["plan_first"] == json!(false) && daemon.calls("phases.decide").is_empty(), "nothing was decided: {asked}");
    until(&mut h, "sent", |a| !a.state.prompt.sending);
    h.state_mut().state.open_session("s1");
    until(&mut h, "back", |a| a.state.sessions.view.as_ref().is_some_and(|v| v.id() == "s1"));

    h.get_by_role_and_label(Role::Button, "Approve plan").click();
    until(&mut h, "approved", |_| !daemon.calls("phases.decide").is_empty());
    assert_eq!(daemon.calls("phases.decide")[0], json!({"session": "s1", "target": "plan", "decision": "approve"}));
    until(&mut h, "idle", |a| !a.state.sessions.phases.busy);
    // Improve needs a comment.
    h.get_by_role_and_label(Role::Button, "Improve").click();
    h.run_steps(2);
    assert!(disabled(&h, Role::Button, "Send improvement"), "no comment yet");
    assert_eq!(h.query_all_by_role(Role::MultilineTextInput).count(), 2, "the composer, and the comment");
    h.state_mut().state.sessions.phases.improve.as_mut().unwrap().text = "Add a banner".into();
    h.run_steps(2);
    h.get_by_role_and_label(Role::Button, "Send improvement").click();
    until(&mut h, "improve", |_| daemon.calls("phases.decide").len() == 2);
    assert_eq!(daemon.calls("phases.decide")[1], json!({"session": "s1", "target": "plan", "decision": "improve", "comment": "Add a banner"}));
    until(&mut h, "idle", |a| !a.state.sessions.phases.busy && a.state.sessions.phases.improve.is_none());
    h.get_by_role_and_label(Role::Button, "Decline").click();
    until(&mut h, "decline", |_| daemon.calls("phases.decide").len() == 3);
    assert_eq!(daemon.calls("phases.decide")[2]["decision"], json!("decline"));
}

#[test]
fn the_strip_shows_every_state_and_the_projects_controls() {
    let phases = vec![
        phase(1, "brief", "approved", 1, false, None),
        phase(2, "voice", "approved", 1, true, None),
        phase(3, "cut", "stale", 1, false, None),
        phase(4, "fixes", "declined", 2, false, None),
        phase(5, "music", "failed", 1, false, None),
        phase(6, "titles", "review", 1, false, None),
        phase(7, "preview", "running", 1, false, None),
        phase(8, "finals", "pending", 0, false, None),
    ];
    let p = project("phase_review", phases, json!({"stopped_reason": "phase 5 (music) failed: the agent stopped"}));
    let daemon = FakeDaemon::new(info(p, vec![]), false);
    let mut h = start(&daemon, true);
    for label in [
        "Phase 1 brief: approved",
        "Phase 2 voice: approved automatically",
        "Phase 3 cut: stale: runs again",
        "Phase 4 fixes: declined",
        "Phase 5 music: failed",
        "Phase 6 titles: waits for your review",
        "Phase 7 preview: running",
        "Phase 8 finals: pending",
    ] {
        h.get_by_role_and_label(Role::Button, label);
    }
    // Why the automatic run stopped, above the composer.
    h.get_by_label("The automatic run stopped: phase 5 (music) failed: the agent stopped");
    // The project's auto modes are in the composer's Options.
    options(&mut h);
    h.get_by_role_and_label(Role::CheckBox, "Auto-accept").click();
    until(&mut h, "set_auto", |_| !daemon.calls("phases.set_auto").is_empty());
    assert_eq!(daemon.calls("phases.set_auto")[0], json!({"session": "s1", "auto_accept": true}));
    until(&mut h, "idle", |a| !a.state.sessions.phases.busy);
    h.get_by_role_and_label(Role::CheckBox, "Auto-next").click();
    until(&mut h, "set_auto next", |_| daemon.calls("phases.set_auto").len() == 2);
    assert_eq!(daemon.calls("phases.set_auto")[1], json!({"session": "s1", "auto_next": true}));
    until(&mut h, "idle", |a| !a.state.sessions.phases.busy);
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    // Cancelling is in the session's More menu, and cannot be undone: it asks first.
    let cancel = |h: &mut Harness<'static, CraftCrewApp>| {
        h.get_by_role_and_label(Role::Button, "More").click();
        h.run_steps(3);
        h.get_by_role_and_label(Role::Button, "Cancel project…").click();
        h.run_steps(3);
    };
    cancel(&mut h);
    assert!(daemon.calls("phases.cancel").is_empty(), "not before the question is answered");
    h.get_by_role_and_label(Role::Button, "Keep working").click();
    h.run_steps(3);
    assert!(daemon.calls("phases.cancel").is_empty() && !h.state().state.sessions.phases.confirm_cancel);
    cancel(&mut h);
    h.get_by_role_and_label(Role::Button, "Cancel project").click();
    until(&mut h, "cancel", |_| !daemon.calls("phases.cancel").is_empty());
    assert_eq!(daemon.calls("phases.cancel")[0], json!({"session": "s1"}));
}

#[test]
fn a_phase_card_waits_for_its_decision_and_send_improves_it() {
    let rep = report("The logo is drawn.", &["The dark version"], &["Locked file changed: assets/brief.md"]);
    let p = project(
        "phase_review",
        vec![phase(1, "logo", "review", 1, false, Some(rep.clone())), phase(2, "poster", "pending", 0, false, None)],
        json!({}),
    );
    let answer = format!("Done.\n\n```craftcrew-phase\n{rep}\n```");
    let messages = vec![
        message("t1", "A fox logo and a poster", Some(PLAN)),
        message("p1v1", "This is phase 1 of 2 of work in phases the user approved: **The logo** (`logo`).", Some(&answer)),
    ];
    let daemon = FakeDaemon::new(info(p, messages), false);
    let mut h = start(&daemon, true);
    // The phase's prompt is CraftCrew's: a line names it instead.
    h.get_by_label("Phase 1 of 2 · The logo");
    assert!(h.query_by_label_contains("work in phases the user approved").is_none());
    h.get_by_label("Phase 1 · The logo (v1)");
    h.get_by_label("The logo is drawn.");
    assert_eq!(h.query_all_by_label("Done").count(), 3, "the two messages' states, and the report's list");
    h.get_by_label("One logo");
    h.get_by_label("Not done");
    h.get_by_label("• The dark version");
    h.get_by_label("Notes");
    h.get_by_label("Locked file changed: assets/brief.md");
    h.get_by_label("vectorcraft/v1/logo.svg");
    h.get_by_role_and_label(Role::Button, "Transfer to…");
    // The preview enlarges on a click.
    h.get_by_role_and_label(Role::Button, "frame.png").click();
    h.run_steps(2);
    assert_eq!(h.state().state.viewer.as_ref().and_then(|v| v.current()), Some("/tmp/none/sessions/s1/work/previews/phase-01/frame.png"));
    h.state_mut().state.viewer = None;
    h.run_steps(2);
    // Send is a plain message (talk about the phase), never a decision: Improve is on the card.
    assert!(h.query_by_role_and_label(Role::Button, "Improve phase 1").is_none());
    h.get_by_role_and_label(Role::Button, &format!("Send  {SEND_KEYS}"));
    // The card's own buttons: Improve with its comment, then Approve.
    h.get_by_role_and_label(Role::Button, "Improve").click();
    h.run_steps(2);
    h.state_mut().state.sessions.phases.improve.as_mut().unwrap().text = "Thicker lines".into();
    h.run_steps(2);
    h.get_by_role_and_label(Role::Button, "Send improvement").click();
    until(&mut h, "improved", |_| !daemon.calls("phases.decide").is_empty());
    assert_eq!(daemon.calls("phases.decide")[0], json!({"session": "s1", "target": 1, "decision": "improve", "comment": "Thicker lines"}));
    until(&mut h, "idle", |a| !a.state.sessions.phases.busy);
    h.get_by_role_and_label(Role::Button, "Approve").click();
    until(&mut h, "approved", |_| daemon.calls("phases.decide").len() == 2);
    assert_eq!(daemon.calls("phases.decide")[1], json!({"session": "s1", "target": 1, "decision": "approve"}));
}

#[test]
fn each_state_offers_only_what_can_be_decided_and_talk_can_hand_a_change_to_improve() {
    let offer = "Thicker lines would read better at small sizes.\n\n```craftcrew-proposal\n{\"work\": \"Thicker lines on the fox, 6 px.\"}\n```";
    let rep = report("The logo is drawn.", &[], &[]);
    let p = project(
        "phase_review",
        vec![phase(1, "logo", "failed", 2, false, Some(rep.clone())), phase(2, "poster", "pending", 0, false, None)],
        json!({}),
    );
    let answer = format!("Done.\n\n```craftcrew-phase\n{rep}\n```");
    // The parts are what the daemon keeps with each task, not what a prompt looks like: an
    // earlier project's run of "phase 1" is not this project's.
    let part = |m: Value, phase: Value| {
        let mut m = m;
        m["task"]["phase"] = phase;
        m
    };
    let messages = vec![
        part(
            message("old", "This is phase 1 of 1 of work in phases the user approved: **Old** (`old`).", Some(&answer)),
            json!({"project": "pr0", "kind": "phase", "n": 1, "run": 1}),
        ),
        part(message("t1", "A fox logo and a poster", Some(PLAN)), json!({"project": "pr1", "kind": "plan"})),
        part(message("p1v1", "This is phase 1 of 2 …", Some(&answer)), json!({"project": "pr1", "kind": "phase", "n": 1, "run": 1})),
        part(message("p1v2", "This is phase 1 of 2 …", None), json!({"project": "pr1", "kind": "phase", "n": 1, "run": 2})),
        part(message("talk", "Could the lines be thicker?", Some(offer)), json!({"project": "pr1", "kind": "talk"})),
    ];
    let daemon = FakeDaemon::new(info(p, messages), false);
    let mut h = start(&daemon, true);
    // The earlier project's report is shown as what was said, with no card of this project on it.
    assert_eq!(h.query_all_by_label("Phase 1 · The logo (v1)").count(), 1, "only this project's first run");
    h.get_by_label("Phase 1 · The logo (v2)");
    // A run that did not finish runs again as it was, or with what should change; it cannot be approved.
    assert!(h.query_by_role_and_label(Role::Button, "Approve").is_none());
    h.get_by_role_and_label(Role::Button, "Improve");
    h.get_by_role_and_label(Role::Button, "Decline");
    // Talk about the phase: a plain message with its answer; the change it offers is one click.
    h.get_by_label("Could the lines be thicker?");
    h.get_by_label("Thicker lines would read better at small sizes.");
    h.get_by_label("Thicker lines on the fox, 6 px.");
    assert!(h.query_by_role_and_label(Role::Button, craftcrew_ui_egui::proposal_card::START).is_none());
    h.get_by_role_and_label(Role::Button, craftcrew_ui_egui::proposal_card::IMPROVE).click_accesskit();
    until(&mut h, "said yes", |_| !daemon.calls("sessions.send").is_empty());
    let yes = daemon.calls("sessions.send").remove(0);
    assert_eq!(yes["reply_to"], json!("talk"), "{yes}");
    assert!(
        yes["prompt"].as_str().unwrap().starts_with(craftcrew_proto::proposal::GO)
            && yes["prompt"].as_str().unwrap().contains("Thicker lines on the fox, 6 px."),
        "{yes}"
    );
    until(&mut h, "sent", |a| !a.state.prompt.sending);
    h.state_mut().state.open_session("s1");
    until(&mut h, "back", |a| a.state.sessions.view.as_ref().is_some_and(|v| v.id() == "s1"));
    h.get_by_role_and_label(Role::Button, "Run again").click_accesskit();
    until(&mut h, "again", |_| !daemon.calls("phases.decide").is_empty());
    assert_eq!(daemon.calls("phases.decide")[0], json!({"session": "s1", "target": 1, "decision": "improve"}), "no comment: it runs again as it was");
}

#[test]
fn a_done_project_is_summed_up_and_an_automatic_approval_reviewed() {
    let rep = report("The logo is drawn.", &[], &[]);
    let phases = vec![phase(1, "logo", "approved", 1, true, Some(rep.clone())), phase(2, "poster", "approved", 1, false, None)];
    let p = project("done", phases, json!({"auto_accept": true, "auto_next": true, "auto_approved_count": 1}));
    let answer = format!("Done.\n\n```craftcrew-phase\n{rep}\n```");
    let messages = vec![
        message("t1", "A fox logo and a poster", Some(PLAN)),
        message("p1v1", "This is phase 1 of 2 of work in phases the user approved: **The logo** (`logo`).", Some(&answer)),
        message("p2v1", "This is phase 2 of 2 of work in phases the user approved: **The poster** (`poster`).", Some("No report.")),
    ];
    let daemon = FakeDaemon::new(info(p, messages), false);
    let mut h = start(&daemon, true);
    h.get_by_label("2 phases, 1 approved automatically — review them");
    h.get_by_role_and_label(Role::Button, "Review phase 1");
    h.get_by_role_and_label(Role::Button, "Phase 1 logo: approved automatically");
    h.get_by_label("Approved automatically — still yours to review: approve it, improve it or decline it.");
    h.get_by_label("Not done: nothing");
    // Approve stays on the automatic one only; Improve and Decline on both.
    assert_eq!(h.query_all_by_role_and_label(Role::Button, "Approve").count(), 1);
    assert_eq!(h.query_all_by_role_and_label(Role::Button, "Improve").count(), 2);
    assert_eq!(h.query_all_by_role_and_label(Role::Button, "Decline").count(), 2);
    // Done: Send is a plain message again.
    h.get_by_role_and_label(Role::Button, &format!("Send  {SEND_KEYS}"));
    // A later look: improve phase 1, with a comment.
    let first = h.query_all_by_role_and_label(Role::Button, "Improve").min_by(|a, b| a.rect().top().total_cmp(&b.rect().top())).unwrap();
    first.click();
    h.run_steps(2);
    assert!(disabled(&h, Role::Button, "Send improvement"));
    h.state_mut().state.sessions.phases.improve.as_mut().unwrap().text = "A rounder fox".into();
    h.run_steps(2);
    h.get_by_role_and_label(Role::Button, "Send improvement").click();
    until(&mut h, "improved", |_| !daemon.calls("phases.decide").is_empty());
    assert_eq!(daemon.calls("phases.decide")[0], json!({"session": "s1", "target": 1, "decision": "improve", "comment": "A rounder fox"}));
}

#[test]
fn start_next_phase_without_auto_next() {
    let rep = report("The logo is drawn.", &[], &[]);
    let p = project(
        "phase_review",
        vec![phase(1, "logo", "approved", 1, false, Some(rep.clone())), phase(2, "poster", "pending", 0, false, None)],
        json!({"next": 2}),
    );
    let answer = format!("Done.\n\n```craftcrew-phase\n{rep}\n```");
    let messages = vec![message("p1v1", "This is phase 1 of 2 of work in phases the user approved: **The logo** (`logo`).", Some(&answer))];
    let daemon = FakeDaemon::new(info(p, messages), false);
    let mut h = start(&daemon, true);
    h.get_by_label("Phase 2 is ready to start");
    h.get_by_role_and_label(Role::Button, "Start next phase").click();
    until(&mut h, "started", |_| !daemon.calls("phases.start_next").is_empty());
    assert_eq!(daemon.calls("phases.start_next")[0], json!({"session": "s1"}));
}

//! Settings › Media tools with `egui_kittest`: the rows in each state (missing, installing with a
//! step, installed, failed), the confirmation before anything runs, the whole install through a
//! fake daemon (an in-process `craftcrew-ipc` server), and the Install action above a session.

// Tests: unwrapping and panicking on failure is fine here (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use craftcrew_ipc::{Ctx, Handler, Server, ServerHandle};
use craftcrew_proto::deps::{DepId, DepInstallDone, DepInstalled, DepPlan, DepProgress, DepState, DepStatus};
use craftcrew_proto::ipc::{PROTOCOL_VERSION, Push};
use craftcrew_ui_egui::CraftCrewApp;
use craftcrew_ui_egui::link::{DaemonLink, LinkConfig};
use craftcrew_ui_egui::media_tools_view::{self, CONFIRM, Confirm, DepsEvent, EXACTLY, Installing, Outcome, SUBTITLE, TITLE};
use craftcrew_ui_egui::state::{Screen, UiState};
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use serde_json::{Value, json};

fn harness(app: CraftCrewApp) -> Harness<'static, CraftCrewApp> {
    // Tall enough for the whole Settings screen: nothing of the group is scrolled away.
    Harness::builder().with_size(egui::vec2(1400.0, 9000.0)).build_ui_state(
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
        assert!(started.elapsed() < Duration::from_secs(10), "{what}: {:?}", h.state().state.media_tools);
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// The sample state on the Settings screen.
fn settings() -> Harness<'static, CraftCrewApp> {
    let mut h = harness(CraftCrewApp::demo());
    h.state_mut().state.screen = Screen::Settings;
    h.run_steps(3);
    h
}

fn buttons(h: &Harness<'static, CraftCrewApp>, label: &str) -> usize {
    h.query_all_by_role_and_label(Role::Button, label).count()
}

/// The group's own "Check again": each agent's row in the Subscriptions panel above has one
/// too, and so has the Health card, which is the last thing on the screen. So it is the lowest
/// but one.
fn check_again<'a>(h: &'a Harness<'static, CraftCrewApp>) -> egui_kittest::Node<'a> {
    let mut all: Vec<_> = h.query_all_by_role_and_label(Role::Button, "Check again").collect();
    all.sort_by(|a, b| a.rect().top().total_cmp(&b.rect().top()));
    assert!(all.len() >= 2, "the group's and the Health card's");
    all.swap_remove(all.len() - 2)
}

fn rows() -> Vec<DepStatus> {
    media_tools_view::demo().rows.unwrap()
}

/// `row` as it is once installed.
fn installed(mut row: DepStatus, version: &str, path: &str) -> DepStatus {
    (row.state, row.version, row.path) = (DepState::Ok, Some(version.to_owned()), Some(path.to_owned()));
    (row.lacking, row.problem, row.recipe) = (Vec::new(), None, None);
    row
}

#[test]
fn the_rows_say_what_is_missing_and_what_installing_would_run() {
    let mut h = settings();
    h.get_by_label(TITLE);
    h.get_by_label(SUBTITLE);
    // A row per dependency: what it is for, its state, the version and the path found.
    for title in ["FFmpeg (full build)", "Python", "Media tool pack (ffmpeg-skill)", "Speech to text (whisper.cpp)", "Speech model", "Homebrew"] {
        h.get_by_label(title);
    }
    h.get_by_label("For every media tool: cutting, joining, captions, titles, audio, exports.");
    h.get_by_label("Version 7.1.1");
    h.get_by_label("ffmpeg");
    // Incomplete: what is not in it. Missing: required ones in red, optional ones quietly.
    h.get_by_label("Incomplete");
    h.get_by_label("It lacks: drawtext, subtitles, vidstabdetect, vidstabtransform");
    h.get_by_label("Missing");
    assert_eq!(h.query_all_by_label("Not installed").count(), 2);
    assert_eq!(h.query_all_by_label("Installed").count(), 3);
    assert_eq!(h.query_all_by_label("Optional").count(), 4);
    h.get_by_label("3 of 7 ready · 4 can be installed");
    // One Install per row that can be installed, and one for all of them.
    assert_eq!(buttons(&h, "Install"), 4);
    assert!(check_again(&h).rect().top() > h.get_by_label(TITLE).rect().top());
    assert!(h.query_by_label(EXACTLY).is_none(), "no question before it is asked for");

    // All missing: first the question, with every command, exactly.
    h.get_by_role_and_label(Role::Button, "Install all missing (4)").click();
    h.run_steps(3);
    h.get_by_label("Install FFmpeg (full build), Media tool pack (ffmpeg-skill), Speech to text (whisper.cpp) and Speech model?");
    h.get_by_label(EXACTLY);
    h.get_by_label("brew install ffmpeg-full");
    h.get_by_label("https://registry.npmjs.org/ffmpeg-skill/-/ffmpeg-skill-4.40.11.tgz");
    h.get_by_label("brew install whisper-cpp");
    assert!(h.query_by_label_contains("1.3 MB download, 3.9 MB on disk").is_some(), "the size of everything");
    h.get_by_role_and_label(Role::Button, CONFIRM);
    assert!(h.state().state.media_tools.installing.is_none(), "nothing runs before the answer");
    // Cancelled: nothing was asked of anyone.
    h.get_by_role_and_label(Role::Button, "Cancel").click();
    h.run_steps(3);
    assert!(h.state().state.media_tools.confirm.is_none() && h.query_by_label(EXACTLY).is_none());

    // One row: its own question. Agreed to in the sample state, it says that nothing runs here.
    h.query_all_by_role_and_label(Role::Button, "Install").nth(1).unwrap().click();
    h.run_steps(3);
    h.get_by_label("Install Media tool pack (ffmpeg-skill)?");
    assert!(h.query_by_label("brew install ffmpeg-full").is_none());
    h.get_by_role_and_label(Role::Button, CONFIRM).click();
    h.run_steps(3);
    h.get_by_label("This is the sample state: nothing is installed from here.");
    assert!(h.state().state.media_tools.installing.is_none() && h.state().state.media_tools.confirm.is_none());
}

#[test]
fn installing_shows_the_step_and_the_end_stays_on_the_row() {
    let mut h = settings();
    // Installing, with the installer's current step; nothing else can be started meanwhile.
    let ids = vec![DepId::Ffmpeg, DepId::FfmpegSkill];
    h.state_mut().state.media_tools.installing = Some(Installing { ids, progress: None });
    h.run_steps(2);
    h.get_by_label("Installing FFmpeg (full build) and Media tool pack (ffmpeg-skill): starting…");
    let step = DepProgress { id: DepId::Ffmpeg, step: "Pouring ffmpeg-full--8.0.arm64_sequoia.bottle.tar.gz".into(), done: 1, total: 3 };
    h.state_mut().state.apply(craftcrew_ui_egui::state::LinkEvent::Push(Push::Dep(step)));
    h.run_steps(2);
    h.get_by_label("Installing FFmpeg (full build): Pouring ffmpeg-full--8.0.arm64_sequoia.bottle.tar.gz (step 2 of 3)");
    h.get_by_label("This can take several minutes. You can keep working.");
    assert_eq!(buttons(&h, "Install"), 2, "the rows being installed show a spinner instead");
    assert!(h.query_all_by_role_and_label(Role::Button, "Install").all(|b| b.accesskit_node().is_disabled()));
    assert!(check_again(&h).accesskit_node().is_disabled());
    assert!(h.get_by_role_and_label(Role::Button, "Install all missing (4)").accesskit_node().is_disabled());

    // One installed, one failed: the first is a row like any that is there, the second keeps
    // the installer's words (they can be selected) and the log.
    let all = rows();
    let done = DepInstallDone {
        installed: vec![
            DepInstalled {
                id: DepId::Ffmpeg,
                ran: true,
                opened_terminal: false,
                log: Some("/Users/you/.craftcrew/logs/deps/ffmpeg-install.log".into()),
                error: None,
                status: installed(all[0].clone(), "8.0", "/opt/homebrew/opt/ffmpeg-full/bin/ffmpeg"),
            },
            DepInstalled {
                id: DepId::FfmpegSkill,
                ran: true,
                opened_terminal: false,
                log: Some("/Users/you/.craftcrew/logs/deps/ffmpeg-skill-install.log".into()),
                error: Some("the download's SHA-256 is not the pinned one (got 9f2c…); nothing was unpacked".into()),
                status: all[2].clone(),
            },
        ],
    };
    h.state_mut().state.media_tools.apply(DepsEvent::Installed(Ok(done)));
    h.run_steps(2);
    assert!(h.query_by_label_contains("Installing ").is_none());
    h.get_by_label("Installed.");
    h.get_by_label("Version 8.0");
    assert!(h.query_by_label("Incomplete").is_none() && h.query_by_label_contains("It lacks").is_none());
    assert_eq!(h.query_all_by_label("Installed").count(), 4);
    h.get_by_label("Not installed: the download's SHA-256 is not the pinned one (got 9f2c…); nothing was unpacked");
    h.get_by_label("ffmpeg-skill-install.log");
    assert!(matches!(h.state().state.media_tools.outcomes.get(&DepId::FfmpegSkill), Some(Outcome::Failed { .. })));
    // The failed row can be tried again; the installed one has no button.
    assert_eq!(buttons(&h, "Install"), 3);
    h.get_by_role_and_label(Role::Button, "Install all missing (3)");
    h.get_by_label("4 of 7 ready · 3 can be installed");

    // A step that went to a terminal window is finished there.
    h.state_mut().state.media_tools.outcomes.insert(DepId::Whisper, Outcome::Terminal);
    h.run_steps(2);
    h.get_by_label("A terminal window is open: finish the install there, then press Check again.");
    // A plan that cannot be read is said in the question, with a way out.
    h.state_mut().state.media_tools.confirm = Some(Confirm { ids: vec![DepId::Whisper], plan: Some(Err("unknown dependency \"whisper\"".into())) });
    h.run_steps(2);
    h.get_by_label("unknown dependency \"whisper\"");
    assert_eq!(buttons(&h, CONFIRM), 0);
    h.get_by_role_and_label(Role::Button, "Close").click();
    h.run_steps(2);
    assert!(h.state().state.media_tools.confirm.is_none());
}

/// A daemon that knows the registry: the sample rows, a plan for what is asked, and an install
/// that reports a step and then waits to be let go.
#[derive(Clone)]
struct FakeDaemon {
    asked: Arc<Mutex<Vec<(String, Value)>>>,
    rows: Arc<Mutex<Vec<DepStatus>>>,
    handle: ServerHandle,
    go_on: Arc<Mutex<Receiver<()>>>,
}

impl Handler for FakeDaemon {
    fn handle(&self, _: &mut Ctx, method: &str, params: Value) -> Result<Value, String> {
        self.asked.lock().unwrap().push((method.to_owned(), params.clone()));
        let ids = || serde_json::from_value::<Vec<DepId>>(params["ids"].clone()).map_err(|e| e.to_string());
        match method {
            "hello" => Ok(json!({"protocol": PROTOCOL_VERSION, "version": "test", "pid": 1})),
            "tasks.list" | "apps.list" | "agents.limits" | "skills.list" | "agents.models" => Ok(json!([])),
            "doctor" => Ok(json!({"agents": [], "apps": [], "updates": [], "shell_api_vars": [], "daemon_api_vars": []})),
            "config.all" => Ok(json!({"path": "/h/config.toml", "config": {"default_agent": "claude", "default_permission": "standard"}})),
            "deps.list" | "deps.check" => Ok(json!(*self.rows.lock().unwrap())),
            "deps.prepare" => {
                let ids = ids()?;
                Ok(json!(DepPlan {
                    steps: ids.iter().map(|id| format!("Install {id}")).collect(),
                    commands: vec!["brew install ffmpeg-full".into()],
                    size: "about 60 MB".into(),
                    ids,
                    ..DepPlan::default()
                }))
            }
            "deps.install" => {
                let ids = ids()?;
                self.handle.push(&Push::Dep(DepProgress { id: DepId::Ffmpeg, step: "Downloading ffmpeg-full".into(), done: 0, total: 2 }));
                self.go_on.lock().unwrap().recv_timeout(Duration::from_secs(10)).map_err(|e| e.to_string())?;
                let mut rows = self.rows.lock().unwrap();
                let mut installed = Vec::new();
                for row in rows.iter_mut().filter(|row| ids.contains(&row.id)) {
                    *row = self::installed(row.clone(), "8.0", "/opt/homebrew/opt/ffmpeg-full/bin/ffmpeg");
                    installed.push(DepInstalled { id: row.id, ran: true, opened_terminal: false, log: None, error: None, status: row.clone() });
                }
                Ok(json!(DepInstallDone { installed }))
            }
            other => Err(format!("unknown method \"{other}\"")),
        }
    }
}

fn with_a_daemon() -> (tempfile::TempDir, FakeDaemon, Sender<()>, Harness<'static, CraftCrewApp>) {
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("craftcrew.sock");
    let server = Server::bind(&socket).unwrap();
    let (go_on, wait) = channel();
    let daemon = FakeDaemon { asked: Arc::default(), rows: Arc::new(Mutex::new(rows())), handle: server.handle(), go_on: Arc::new(Mutex::new(wait)) };
    let served = daemon.clone();
    std::thread::spawn(move || server.run(served));
    let link =
        DaemonLink::spawn(LinkConfig { socket, client: "test".into(), starter: None, retry: Duration::from_millis(50) }, egui::Context::default());
    let mut h = harness(CraftCrewApp::new(UiState::default()).with_link(link));
    until(&mut h, "connected", |a| a.state.connection.is_connected());
    (dir, daemon, go_on, h)
}

#[test]
fn an_install_goes_through_the_daemon_only_after_the_user_agreed() {
    let (_dir, daemon, go_on, mut h) = with_a_daemon();
    let asked = |method: &str| daemon.asked.lock().unwrap().iter().filter(|(m, _)| m == method).map(|(_, p)| p.clone()).collect::<Vec<_>>();
    assert!(asked("deps.list").is_empty(), "the rows are asked for when the group is first shown");
    h.state_mut().state.screen = Screen::Settings;
    until(&mut h, "the rows", |a| a.state.media_tools.rows.is_some() && a.state.settings.config.is_some());
    assert_eq!(asked("deps.list").len(), 1);
    h.get_by_label("It lacks: drawtext, subtitles, vidstabdetect, vidstabtransform");

    // Install on FFmpeg's row: the daemon says what would happen; nothing is installed yet.
    h.query_all_by_role_and_label(Role::Button, "Install").next().unwrap().click();
    until(&mut h, "the plan", |a| a.state.media_tools.confirm.as_ref().is_some_and(|c| c.plan.is_some()));
    assert_eq!(asked("deps.prepare"), [json!({"ids": ["ffmpeg"]})]);
    h.get_by_label("Install FFmpeg (full build)?");
    h.get_by_label("brew install ffmpeg-full");
    assert!(asked("deps.install").is_empty());

    // Agreed: it runs, and the installer's step is shown as it comes.
    h.get_by_role_and_label(Role::Button, CONFIRM).click();
    until(&mut h, "the step", |a| a.state.media_tools.installing.as_ref().is_some_and(|i| i.progress.is_some()));
    assert_eq!(asked("deps.install"), [json!({"ids": ["ffmpeg"]})]);
    h.get_by_label("Installing FFmpeg (full build): Downloading ffmpeg-full (step 1 of 2)");
    assert!(h.query_by_label(EXACTLY).is_none(), "the question is answered");
    go_on.send(()).unwrap();
    until(&mut h, "installed", |a| a.state.media_tools.installing.is_none());
    h.get_by_label("Installed.");
    h.get_by_label("Version 8.0");
    assert!(h.query_by_label("Incomplete").is_none());
    assert_eq!(buttons(&h, "Install"), 3);

    // Check again asks the daemon to look anew.
    check_again(&h).click();
    until(&mut h, "checked", |a| !a.state.media_tools.checking);
    assert_eq!(asked("deps.check").len(), 1);
    assert!(h.state().state.media_tools.outcomes.is_empty(), "what the last install said is cleared by a new check");
}

#[test]
fn a_session_whose_message_needs_a_missing_tool_offers_to_install_it() {
    let mut h = harness(CraftCrewApp::demo());
    h.state_mut().state.screen = Screen::Sessions;
    let first = h.state().state.sessions.list.as_ref().unwrap()[0].id.clone();
    h.state_mut().state.sessions.open = Some(first.clone());
    h.run_steps(4);
    assert!(h.query_by_label_contains("Not on this computer").is_none(), "nothing is said while nothing is missing");
    // What `sessions.send` said the message's skills lack; Python is there in the sample state.
    h.state_mut().state.media_tools.wanted = vec![DepId::Ffmpeg, DepId::Python, DepId::FfmpegSkill];
    h.run_steps(3);
    assert!(h.query_by_label_contains("Not on this computer").is_none(), "only in the session the message was sent in");
    h.state_mut().state.media_tools.wanted_in = Some(first);
    h.run_steps(3);
    // FFmpeg is there but incomplete, which the media tools can work with: only the pack is asked for.
    h.get_by_label("Not on this computer: Media tool pack (ffmpeg-skill). The agent cannot cut, caption or export video without it.");
    h.get_by_role_and_label(Role::Button, "Install").click();
    h.run_steps(4);
    // The question opens in Settings › Media tools; nothing runs before it is answered.
    assert_eq!(h.state().state.screen, Screen::Settings);
    h.get_by_label("Install Media tool pack (ffmpeg-skill)?");
    h.get_by_role_and_label(Role::Button, CONFIRM);
    assert!(h.state().state.media_tools.installing.is_none());
}

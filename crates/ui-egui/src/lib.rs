//! `craftcrew-ui-egui` (L5): CraftCrew's window: the screens and controls, in the Craft apps' look
//! (egui + `craft-ui`). Thin: it depends only on `craftcrew-proto` and `craftcrew-ipc` and does
//! everything through the daemon (`cargo xtask layers` checks this).
//!
//! - [`CraftCrewApp`]: the window; the desktop app (`apps/craftcrew-app`) runs it in eframe.
//! - [`link`]: the background thread that keeps the link to `craftcrew daemon`.
//! - [`state`]: what the window shows; [`shell`]: the top bar and the left menu.
//! - [`control`]: the control channel's methods (`ui.state`, `ui.screenshot`, …).

pub mod apps_screen;
pub mod audit_screen;
pub mod clock;
pub mod control;
pub mod danger_badge;
pub mod demo;
pub mod files;
pub mod generation_view;
pub mod health;
pub mod history_view;
pub mod icons;
pub mod intents;
pub mod kit;
pub mod link;
pub mod media;
pub mod media_tools_view;
pub mod model_picker;
pub mod notices;
pub mod notify;
pub mod permission_select;
pub mod phases_view;
pub mod platform;
pub mod progress;
pub mod prompt_bar;
pub mod proposal_card;
pub mod quiz;
pub mod recipe_run;
pub mod recipes_screen;
pub mod running;
pub mod sessions_screen;
pub mod settings_screen;
pub mod shell;
pub mod skills_view;
pub mod state;
pub mod task_detail;
pub mod tasks_screen;
pub mod template_picker;
pub mod theme;
pub mod thumbs;
pub mod transfer_screen;
pub mod updates_screen;
pub mod viewer;
pub mod voice_picker;

use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, Instant};

use serde_json::json;

use crate::control::{ControlRequest, ControlResponse, Outcome};
use crate::link::DaemonLink;
use crate::shell::Action;
use crate::state::{Connection, LinkEvent, UiState};
use crate::thumbs::Thumbnails;

/// A capture asked for through the control channel, answered once a frame is presented; a
/// window that is not presented never delivers one, hence the deadline.
struct PendingScreenshot {
    token: u64,
    path: Option<String>,
    data: bool,
    reply: Sender<ControlResponse>,
    deadline: Instant,
}

/// How often the releases are asked for while notifications are on.
const RELEASES_EVERY: Duration = Duration::from_secs(30 * 60);

/// How often the daemon is asked whether the sound it plays is still heard.
const PLAYING_EVERY: Duration = Duration::from_millis(500);
/// The least time between two readings of an open folder.
const SCAN_EVERY: Duration = Duration::from_millis(700);

/// How long a screenshot may wait for a presented frame.
const SCREENSHOT_DEADLINE: Duration = Duration::from_secs(7);
/// Frames between a `ui.screenshot` and the capture, so what it changed is drawn.
const SCREENSHOT_SETTLE_FRAMES: u32 = 3;

pub struct CraftCrewApp {
    pub state: UiState,
    link: Option<DaemonLink>,
    control: Option<Receiver<ControlRequest>>,
    /// Input the control channel injected, handed to egui with the next frame.
    synthetic: Vec<egui::Event>,
    screenshot_token: u64,
    /// `(token, frames waited)`.
    queued_screenshots: Vec<(u64, u32)>,
    pending_screenshots: Vec<PendingScreenshot>,
    themed: bool,
    pub thumbs: Thumbnails,
    /// Images to put among the thumbnails at the first frame (the demo's screenshots).
    images: Vec<(String, egui::ColorImage)>,
    /// `ui.prompt {send: true}`: send the prompt bar in this frame.
    prompt_send: bool,
    pub markdown: egui_commonmark::CommonMarkCache,
    /// The task whose detail was last asked for.
    loaded_task: Option<String>,
    /// The session last asked for (`sessions.get`).
    loaded_session: Option<String>,
    /// When the open session's and the open task's folders were last read.
    session_scanned: Option<Instant>,
    task_scanned: Option<Instant>,
    /// When the daemon was last asked whether a sound still plays.
    playing_asked: Option<Instant>,
    /// `updates.list` was asked since connecting (once the Updates screen is opened).
    updates_asked: bool,
    /// The settings were asked since connecting (once the Settings screen is opened).
    settings_asked: bool,
    /// When the history was last asked for (at most once a second).
    history_asked: Option<Instant>,
    /// When CraftCrew's own update was last asked how far it is (once a second while it runs).
    self_update_polled: Option<Instant>,
    /// The new CraftCrew was opened: this window closes.
    relaunched: bool,
    /// The screen shown last frame: the Audit screen loads anew each time it is opened.
    last_screen: state::Screen,
    /// What shows files and links: [`OPENER`], or `CRAFTCREW_OPEN` / [`Self::with_opener`].
    opener: std::path::PathBuf,
    /// What asks for the material: `CRAFTCREW_PICK` / [`Self::with_material_picker`], or (`None`)
    /// the system's chooser ([`pick_native`]).
    picker: Option<std::path::PathBuf>,
    /// The chooser's answer, when it is open.
    picking: Option<std::sync::mpsc::Receiver<Result<Vec<std::path::PathBuf>, String>>>,
    /// The recipe variable the chooser's answer is for ("Browse…"); `None`: the prompt's material.
    picking_for: Option<String>,
    /// Shows a notification (the desktop app: `notify-rust`); `None`: none are shown.
    notifier: Option<notify::Notifier>,
    told: notify::Told,
    /// When the releases were last asked for, for the "new release" notification.
    releases_checked: Option<Instant>,
}

impl CraftCrewApp {
    /// A window showing `state`, without a daemon (tests) until [`Self::with_link`].
    pub fn new(state: UiState) -> Self {
        Self {
            state,
            link: None,
            control: None,
            synthetic: Vec::new(),
            screenshot_token: 0,
            queued_screenshots: Vec::new(),
            pending_screenshots: Vec::new(),
            themed: false,
            thumbs: Thumbnails::default(),
            images: Vec::new(),
            prompt_send: false,
            markdown: egui_commonmark::CommonMarkCache::default(),
            loaded_task: None,
            loaded_session: None,
            session_scanned: None,
            task_scanned: None,
            playing_asked: None,
            updates_asked: false,
            settings_asked: false,
            last_screen: state::Screen::Apps,
            history_asked: None,
            self_update_polled: None,
            relaunched: false,
            notifier: None,
            told: notify::Told::default(),
            releases_checked: None,
            opener: std::env::var_os("CRAFTCREW_OPEN").filter(|v| !v.is_empty()).unwrap_or_else(|| OPENER.into()).into(),
            picker: std::env::var_os("CRAFTCREW_PICK").filter(|v| !v.is_empty()).map(Into::into),
            picking: None,
            picking_for: None,
        }
    }

    /// The demo (`craftcrew-app --demo`): a made-up state like the sketch's, no daemon.
    pub fn demo() -> Self {
        let mut app = Self::new(demo::state());
        app.images = demo::images();
        app
    }

    /// Show the notifications through `notify` (when `ui.notifications` is on).
    pub fn with_notifier(mut self, notify: impl FnMut(&notify::Notice) + 'static) -> Self {
        self.notifier = Some(Box::new(notify));
        self
    }

    /// Ask for the material with `tool` instead of the system's chooser (tests): it gets the
    /// arguments `osascript` gets on macOS and prints one path per line.
    pub fn with_material_picker(mut self, tool: impl Into<std::path::PathBuf>) -> Self {
        self.picker = Some(tool.into());
        self
    }

    /// Show files with `tool` instead of `open` (tests).
    pub fn with_opener(mut self, tool: impl Into<std::path::PathBuf>) -> Self {
        self.opener = tool.into();
        self
    }

    pub fn with_link(mut self, link: DaemonLink) -> Self {
        self.link = Some(link);
        self
    }

    /// Serve the control channel's requests from `rx`.
    pub fn with_control(mut self, rx: Receiver<ControlRequest>) -> Self {
        self.control = Some(rx);
        self
    }

    /// The input the control channel injected goes into this frame.
    pub fn raw_input_hook(&mut self, raw: &mut egui::RawInput) {
        raw.events.append(&mut self.synthetic);
    }

    /// Before every frame, and also while the window is hidden or covered (eframe then runs no
    /// frame): what the daemon said and the control channel's requests. A screenshot still
    /// waits for a presented frame.
    /// CraftCrew's own update the user asked for in this window: how far it is, once a second;
    /// once the new CraftCrew.app is in place, it opens (a moment after this window closes, so the
    /// daemon this one stops is not the new one's) and this window closes.
    fn follow_self_update(&mut self, ctx: &egui::Context) {
        use craftcrew_proto::ipc::SelfUpdateState;
        if !self.state.self_update_asked {
            return;
        }
        let Some(update) = self.state.self_update.clone() else { return };
        match update.state {
            SelfUpdateState::Updating => {
                if self.self_update_polled.is_none_or(|t| t.elapsed() >= Duration::from_secs(1))
                    && let Some(link) = &self.link
                {
                    link.self_update(false);
                    self.self_update_polled = Some(Instant::now());
                }
                ctx.request_repaint_after(Duration::from_millis(500));
            }
            SelfUpdateState::Ready if !self.relaunched => {
                let Some(app) = update.app else { return };
                self.relaunched = true;
                // In two seconds, once this window has closed and stopped its daemon.
                let started = if cfg!(windows) {
                    let start = format!("Start-Sleep -Seconds 2; Start-Process -FilePath '{}'", app.replace('\'', "''"));
                    craftcrew_proto::process::command("powershell").args(["-NoProfile", "-NonInteractive", "-Command", &start]).spawn()
                } else {
                    let opener = self.opener.display().to_string();
                    std::process::Command::new("/bin/sh").args(["-c", "sleep 2; exec \"$0\" -n \"$1\"", &opener, &app]).spawn()
                };
                match started {
                    Ok(_) => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                    Err(e) => self
                        .state
                        .notices
                        .error(format!("CraftCrew was updated but could not open itself again. Open {app} yourself."), Some(e.to_string())),
                }
            }
            _ => {}
        }
    }

    pub fn logic(&mut self, ctx: &egui::Context) {
        // Files and folders dropped on the window, or chosen: the prompt's material.
        let dropped: Vec<std::path::PathBuf> =
            ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_owned()).filter(|p| !p.as_os_str().is_empty()).collect());
        if !dropped.is_empty() {
            self.state.take_dropped(dropped);
        }
        if let Some(rx) = &self.picking {
            match rx.try_recv() {
                Ok(chosen) => {
                    self.picking = None;
                    // For a recipe's variable ("Browse…"): the first one chosen is its value.
                    match (chosen, self.picking_for.take()) {
                        (Ok(paths), Some(name)) => {
                            if let Some(path) = paths.first() {
                                self.state.recipes.vars.insert(name, state::path_text(path));
                            }
                        }
                        (Ok(paths), None) => self.state.add_material(paths),
                        (Err(e), Some(_)) => self.state.notices.error(e, None),
                        (Err(e), None) => self.state.prompt.error = Some(e),
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.picking = None;
                    self.picking_for = None;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => ctx.request_repaint_after(std::time::Duration::from_millis(100)),
            }
        }
        self.follow_self_update(ctx);
        if let Some(link) = &self.link {
            for event in link.drain() {
                match &event {
                    // (Again) connected: the open task is loaded anew.
                    LinkEvent::Connected(_) => {
                        self.loaded_task = None;
                        self.loaded_session = None;
                        self.state.sessions.dirty = true;
                        self.updates_asked = false;
                        self.settings_asked = false;
                    }
                    // The open task changed state: a push has only its summary. Finished: its
                    // final text, error and session; otherwise the approvals may have been
                    // answered elsewhere (`craftcrew approve`, a timeout).
                    LinkEvent::Push(craftcrew_proto::ipc::Push::Task(t)) => {
                        if let Some(d) = self.state.detail.as_ref().filter(|d| d.id() == t.id && d.info.summary.state != t.state) {
                            if t.state.is_terminal() {
                                link.load_task(d.id());
                            } else {
                                link.load_approvals(d.id());
                            }
                        }
                    }
                    _ => {}
                }
                if self.state.defaults.notifications
                    && let Some(notify) = self.notifier.as_mut()
                {
                    for notice in notify::notices(&self.state, &event, &mut self.told) {
                        notify(&notice);
                    }
                }
                self.state.apply(event);
            }
        }
        self.drain_control(ctx);
        self.expire_screenshots();
    }

    /// One frame of the whole window (after [`Self::logic`]).
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        if !self.themed {
            theme::apply(&ctx);
            self.themed = true;
        }
        // Inter's weights are font families of their own: until the fonts set above are in use
        // (from the next pass on), nothing is drawn.
        if !ctx.fonts(|f| f.definitions().families.contains_key(&theme::weight::semibold())) {
            ctx.request_repaint();
            return;
        }
        for (key, image) in std::mem::take(&mut self.images) {
            self.thumbs.insert(&ctx, &key, image);
        }
        self.collect_screenshots(&ctx);
        self.load_open_task();
        self.load_sessions();
        skills_view::load(&mut self.state, self.link.as_ref());
        self.scan_folders(&ctx);
        self.ask_media(&ctx);
        // Dragging files or folders over the window: say what dropping does.
        if ctx.input(|i| !i.raw.hovered_files.is_empty()) {
            let rect = ctx.content_rect();
            let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("craftcrew-drop")));
            painter.rect_filled(rect, 0.0, theme::TOKENS.bg.gamma_multiply(0.85));
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "Drop files or folders: they become the material of the next prompt",
                egui::FontId::proportional(20.0),
                theme::TOKENS.text,
            );
        }
        // The Updates screen shows what `updates.list` says now (the cache, or GitHub when it is
        // due), not only doctor's cache.
        if self.state.screen == state::Screen::Updates
            && !self.updates_asked
            && self.state.connection.is_connected()
            && let Some(link) = &self.link
        {
            self.updates_asked = true;
            link.updates(false);
        }
        // With notifications on, the releases are asked for now and then (GitHub only when
        // `check_every_hours` says), for "New official release".
        if self.state.defaults.notifications
            && self.state.connection.is_connected()
            && self.releases_checked.is_none_or(|at| at.elapsed() > RELEASES_EVERY)
            && let Some(link) = &self.link
        {
            self.releases_checked = Some(Instant::now());
            link.updates(false);
        }
        if self.state.screen == state::Screen::Tasks
            && self.state.open_task.is_none()
            && self.state.history.dirty
            && self.state.connection.is_connected()
            && self.history_asked.is_none_or(|at| at.elapsed() > Duration::from_secs(1))
            && let Some(link) = &self.link
        {
            self.state.history.dirty = false;
            self.history_asked = Some(Instant::now());
            link.call("tasks.history", self.state.history.params(), |r| {
                Some(match r.and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string())) {
                    Ok(page) => LinkEvent::History(page),
                    Err(error) => LinkEvent::Failed { method: "tasks.history".into(), error },
                })
            });
            link.call("tasks.stats", json!({}), |r| {
                Some(match r.and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string())) {
                    Ok(stats) => LinkEvent::Stats(stats),
                    Err(error) => LinkEvent::Failed { method: "tasks.stats".into(), error },
                })
            });
        }
        if self.state.screen == state::Screen::Transfer {
            self.ask_transfer_options();
        }
        if self.state.screen == state::Screen::Recipes
            && self.state.recipes.dirty
            && self.state.connection.is_connected()
            && let Some(link) = &self.link
        {
            self.state.recipes.dirty = false;
            link.call("recipes.list", json!(null), |r| {
                Some(match r.and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string())) {
                    Ok(list) => LinkEvent::Recipes(list),
                    Err(error) => LinkEvent::Failed { method: "recipes.list".into(), error },
                })
            });
            link.call("recipes.runs", json!({"limit": 10}), |r| {
                Some(match r.and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string())) {
                    Ok(runs) => LinkEvent::RecipeRuns(runs),
                    Err(error) => LinkEvent::Failed { method: "recipes.runs".into(), error },
                })
            });
        }
        if self.state.screen == state::Screen::Audit
            && (self.last_screen != state::Screen::Audit || self.state.audit.is_none())
            && self.state.connection.is_connected()
        {
            self.state.audit.get_or_insert_with(Vec::new);
            self.load_audit();
        }
        self.last_screen = self.state.screen;
        if self.state.screen == state::Screen::Settings
            && !self.settings_asked
            && self.state.connection.is_connected()
            && let Some(link) = &self.link
        {
            self.settings_asked = true;
            link.settings();
            self.state.settings.narrator.dirty = Some(false);
        }
        // The narrator's lists (Settings and a session's Narrator panel share them): when Settings
        // opened or the panel was first shown, "Refresh voices", a saved key.
        if self.state.connection.is_connected() {
            if let Some(refresh) = self.state.settings.narrator.dirty.take() {
                self.tts(shell::TtsCall::Load { refresh });
            }
            if std::mem::take(&mut self.state.settings.narrator.reload_elevenlabs) {
                self.tts(shell::TtsCall::LoadElevenLabs);
            }
        }
        let mut actions = shell::show(ui, &mut self.state, &mut self.thumbs, &mut self.markdown);
        // Over whichever screen opened it.
        viewer::show(ui.ctx(), &mut self.state, &mut self.thumbs, &mut actions);
        if std::mem::take(&mut self.prompt_send) {
            prompt_bar::submit(&mut self.state, &mut actions);
        }
        for action in actions {
            match action {
                Action::StopStarted => match &self.link {
                    Some(link) => link.call("apps.stop_started", json!({}), |r| {
                        Some(match r {
                            Ok(v) => LinkEvent::Notice(stop_started_notice(&v)),
                            Err(e) => LinkEvent::Failed { method: "apps.stop_started".into(), error: e },
                        })
                    }),
                    None => self.state.notices.error("The daemon is not connected.", None),
                },
                Action::StopAll => match &self.link {
                    Some(link) => link.call("tasks.cancel_all", json!({}), |r| {
                        Some(match r {
                            Ok(v) => LinkEvent::Notice(format!("Tasks stopped: {}.", v.as_array().map_or(0, Vec::len))),
                            Err(e) => LinkEvent::Failed { method: "tasks.cancel_all".into(), error: e },
                        })
                    }),
                    None => self.state.notices.error("The daemon is not connected.", None),
                },
                Action::Transfer(params) => match &self.link {
                    Some(link) => link.call("transfer", params, |r| {
                        Some(LinkEvent::TransferStarted(r.and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string()))))
                    }),
                    None => self.state.apply(LinkEvent::TransferStarted(Err(self.offline()))),
                },
                Action::Recipes(call) => self.recipe_call(call),
                Action::InstallAgents(agents) => {
                    for agent in &agents {
                        self.state.agent_jobs.insert(*agent, state::AgentJob::Installing);
                    }
                    match &self.link {
                        Some(link) => link.install_agents(agents),
                        None => {
                            for agent in agents {
                                self.state.apply(LinkEvent::AgentInstalled(agent, Err(self.offline())));
                            }
                        }
                    }
                }
                Action::SignInAgent(agent) => match &self.link {
                    Some(link) => link.call("agents.sign_in", json!({"agent": agent}), move |r| {
                        Some(LinkEvent::AgentSignIn(agent, r.and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string()))))
                    }),
                    None => self.state.apply(LinkEvent::AgentSignIn(agent, Err(self.offline()))),
                },
                Action::Deps(call) => media_tools_view::run(self.link.as_ref(), &mut self.state, call),
                Action::RecheckAgents => {
                    if let Some(link) = &self.link {
                        link.doctor();
                    }
                }
                Action::LoadModels { agent, refresh } => match &self.link {
                    Some(link) => link.call("agents.models", json!({"agent": agent, "refresh": refresh}), move |r| {
                        Some(LinkEvent::Models(agent, r.and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string()))))
                    }),
                    None => self.state.apply(LinkEvent::Models(agent, Err(self.offline()))),
                },
                Action::SendSession(params) => match &self.link {
                    Some(link) => link.call("sessions.send", params, |r| {
                        Some(LinkEvent::SessionSent(r.and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string()))))
                    }),
                    None => self.state.apply(LinkEvent::SessionSent(Err(self.offline()))),
                },
                Action::Phases(call) => {
                    let (session, composer) = (call.session().to_owned(), call.composer());
                    match &self.link {
                        Some(link) => link.call(call.method(), call.params(), move |r| {
                            Some(LinkEvent::Project {
                                session,
                                result: r.and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string())),
                                composer,
                            })
                        }),
                        None => self.state.apply(LinkEvent::Project { session, result: Err(self.offline()), composer }),
                    }
                }
                Action::RetrySession(params) => match &self.link {
                    Some(link) => link.call("sessions.send", params, |r| {
                        Some(LinkEvent::SessionRetried(r.and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string()))))
                    }),
                    None => self.state.apply(LinkEvent::SessionRetried(Err(self.offline()))),
                },
                Action::SetSessionMode(id, mode) => match &self.link {
                    // The answer is the session as it is now: shown at once.
                    Some(link) => link.call("sessions.set_mode", json!({"id": id, "mode": mode}), |r| {
                        Some(match r.and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string())) {
                            Ok(summary) => LinkEvent::Push(craftcrew_proto::ipc::Push::Session(summary)),
                            Err(e) => LinkEvent::SessionChanged(Err(e)),
                        })
                    }),
                    None => self.state.apply(LinkEvent::SessionChanged(Err(self.offline()))),
                },
                Action::SetSessionSkills(id, skills) => match &self.link {
                    Some(link) => {
                        link.call("sessions.set_skills", json!({"id": id, "skills": skills}), |r| Some(LinkEvent::SessionChanged(r.map(drop))))
                    }
                    None => self.state.apply(LinkEvent::SessionChanged(Err(self.offline()))),
                },
                Action::SetSessionNarrator(id, narrator) => match &self.link {
                    Some(link) => {
                        link.call("sessions.set_narrator", json!({"id": id, "narrator": narrator}), |r| Some(LinkEvent::SessionChanged(r.map(drop))))
                    }
                    None => self.state.apply(LinkEvent::SessionChanged(Err(self.offline()))),
                },
                Action::RenameSession(id, title) => match &self.link {
                    Some(link) => link.call("sessions.rename", json!({"id": id, "title": title}), |r| Some(LinkEvent::SessionChanged(r.map(drop)))),
                    None => self.state.apply(LinkEvent::SessionChanged(Err(self.offline()))),
                },
                Action::DeleteSession(id) => match &self.link {
                    Some(link) => link.call("sessions.delete", json!({"id": id}), |r| Some(LinkEvent::SessionChanged(r.map(drop)))),
                    None => self.state.apply(LinkEvent::SessionChanged(Err(self.offline()))),
                },
                Action::Decide(id, decision) => match &self.link {
                    Some(link) => link.call("approvals.decide", json!({"id": id, "decision": decision}), move |r| {
                        Some(LinkEvent::Decided { id, result: r.map(|_| ()) })
                    }),
                    None => self.state.apply(LinkEvent::Decided { id, result: Err(self.offline()) }),
                },
                Action::DecideAlwaysCommand(id) => match &self.link {
                    Some(link) => link.call("approvals.decide", json!({"id": id, "decision": "approved", "always_command": true}), move |r| {
                        Some(LinkEvent::Decided { id, result: r.map(|_| ()) })
                    }),
                    None => self.state.apply(LinkEvent::Decided { id, result: Err(self.offline()) }),
                },
                Action::Review(app, command, verdict) => match &self.link {
                    Some(link) => link.call("app.review", json!({"app": app, "command": command, "verdict": verdict}), move |r| {
                        Some(LinkEvent::Reviewed { app, result: r.and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string())) })
                    }),
                    None => self.state.apply(LinkEvent::Reviewed { app, result: Err(self.offline()) }),
                },
                Action::ReadCommands(app) => match &self.link {
                    Some(link) => {
                        self.state.app_results.remove(&app);
                        self.state.busy.insert(app, format!("Reading {}'s commands…", app.display_name()));
                        link.call("app.read_commands", json!({"app": app}), move |r| {
                            Some(LinkEvent::CommandsRead { app, result: r.and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string())) })
                        });
                    }
                    None => self.state.apply(LinkEvent::CommandsRead { app, result: Err(self.offline()) }),
                },
                Action::Continue(id, prompt) => match &self.link {
                    Some(link) => link.call("tasks.continue", json!({"id": id, "prompt": prompt}), |r| {
                        Some(LinkEvent::Continued(r.and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string()))))
                    }),
                    None => self.state.apply(LinkEvent::Continued(Err(self.offline()))),
                },
                Action::Cancel(id) => match &self.link {
                    Some(link) => {
                        let task_id = id.clone();
                        // The new state comes as a push.
                        link.call("tasks.cancel", json!({"id": id}), move |r| r.err().map(|error| LinkEvent::TaskError { task_id, error }));
                    }
                    None => self.state.apply(LinkEvent::TaskError { task_id: id, error: self.offline() }),
                },
                Action::Reveal(path) => reveal(&self.opener, &path, &mut self.state),
                Action::OpenFolder(path) => open_in_finder(&self.opener, &[&path], &mut self.state),
                Action::OpenLink(url) => open_in_finder(&self.opener, &[&url], &mut self.state),
                Action::Open(path) => open_in_finder(&self.opener, &[&path], &mut self.state),
                Action::SelfUpdate => match &self.link {
                    Some(link) => link.self_update(true),
                    None => self.state.apply(LinkEvent::SelfUpdate(Err(self.offline()))),
                },
                Action::PickMaterial(kind) => self.pick_material(kind),
                Action::PickRecipeVar(name, kind) => {
                    // One chooser at a time: a second "Browse…" while one is open does nothing.
                    if self.picking.is_none() {
                        self.picking_for = Some(name);
                        self.pick_material(kind);
                    }
                }
                Action::LoadAudit => self.load_audit(),
                Action::CheckUpdates => match &self.link {
                    Some(link) => link.updates(true),
                    None => self.state.checking_updates = false,
                },
                Action::SetConfig(key, value) => match &self.link {
                    Some(link) => {
                        link.save(&key, "config.set", json!({"key": key, "value": value}), |v| match v.get("value").and_then(|v| v.as_str()) {
                            Some(value) => format!("Saved: {value}"),
                            None => "Saved".into(),
                        })
                    }
                    None => self.state.apply(LinkEvent::Saved { key, result: Err(self.offline()) }),
                },
                Action::UnsetConfig(key) => match &self.link {
                    Some(link) => link.save(&key, "config.unset", json!({"key": key}), |_| "Reset to default".into()),
                    None => self.state.apply(LinkEvent::Saved { key, result: Err(self.offline()) }),
                },
                Action::AlwaysOn(app, on) => {
                    let key = format!("apps.{app}.always_on");
                    match &self.link {
                        Some(link) => link.save(&key, "apps.always_on", json!({"app": app, "on": on}), |v| {
                            match (v.get("on").and_then(|v| v.as_bool()), v.get("port").and_then(|v| v.as_u64())) {
                                (Some(true), Some(port)) => format!("On: channel on port {port}, also from the Dock"),
                                (Some(true), None) => "On".into(),
                                _ => "Off".into(),
                            }
                        }),
                        None => self.state.apply(LinkEvent::Saved { key, result: Err(self.offline()) }),
                    }
                }
                Action::NewToken(app) => {
                    let key = format!("apps.{app}.token");
                    match &self.link {
                        Some(link) => link.save(&key, "apps.new_token", json!({"app": app}), |v| {
                            let path = v.get("path").and_then(|p| p.as_str()).unwrap_or("?");
                            let name = v
                                .get("app")
                                .and_then(|a| a.as_str())
                                .and_then(|a| a.parse::<craftcrew_proto::CraftApp>().ok())
                                .map_or("The app", craftcrew_proto::CraftApp::display_name);
                            if v.get("running").and_then(|r| r.as_bool()) == Some(true) {
                                format!("The new token is in {path}. {name} still runs with the old one: restart it (Apps) so CraftCrew can connect.")
                            } else {
                                format!("The new token is in {path}; {name} uses it from its next start.")
                            }
                        }),
                        None => self.state.apply(LinkEvent::Saved { key, result: Err(self.offline()) }),
                    }
                }
                Action::Tts(call) => self.tts(call),
                Action::App(app, op) => match &self.link {
                    Some(link) => {
                        self.state.busy.insert(app, op.busy_label().to_owned());
                        self.state.app_results.remove(&app);
                        link.app_op(app, op);
                    }
                    None => {
                        let why =
                            if self.state.connection == Connection::Demo { "sample state: nothing runs" } else { "the daemon is not connected" };
                        self.state.apply(LinkEvent::AppOp { app, op, result: Err(why.into()) });
                    }
                },
            }
        }
        self.issue_screenshots(&ctx);
    }

    /// `transfer.options` for the Transfer screen's two apps, once each (again after they change
    /// or "Refresh").
    fn ask_transfer_options(&mut self) {
        let Some(link) = self.link.as_ref().filter(|_| self.state.connection.is_connected()) else { return };
        let apps = [transfer_screen::from(&self.state), transfer_screen::to(&self.state)];
        for app in apps.into_iter().flatten() {
            if self.state.transfer.asked.insert(app) {
                link.call("transfer.options", json!({"app": app}), |r| {
                    Some(match r.and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string())) {
                        Ok(options) => LinkEvent::TransferOptions(options),
                        Err(error) => LinkEvent::Failed { method: "transfer.options".into(), error },
                    })
                });
            }
        }
    }

    /// A request of the Recipes screen; without a daemon (the demo), why not.
    fn recipe_call(&mut self, call: recipes_screen::RecipeCall) {
        use recipes_screen::RecipeCall;
        let Some(link) = &self.link else {
            let why = self.offline();
            let event = match call {
                RecipeCall::List => return,
                RecipeCall::Preview(_) => LinkEvent::RecipePreview(Err(why)),
                RecipeCall::Run(_) => LinkEvent::RecipeStarted(Err(why)),
                RecipeCall::Validate(_) | RecipeCall::Save { .. } => LinkEvent::RecipeChecked(Err(why)),
                RecipeCall::Runs => return,
                // The demo's runs are in the demo.
                RecipeCall::Open(id) => LinkEvent::RecipeRun(demo::recipe_run(&id).ok_or(why)),
                RecipeCall::Pick { .. } => LinkEvent::RecipePicked(Err(why)),
                RecipeCall::CancelRun(_) | RecipeCall::Resume(_) => LinkEvent::RecipeRun(Err(why)),
            };
            self.state.apply(event);
            return;
        };
        match call {
            RecipeCall::List => self.state.recipes.dirty = true,
            RecipeCall::Preview(params) => link.call("recipes.preview", params, |r| {
                Some(LinkEvent::RecipePreview(r.and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string()))))
            }),
            RecipeCall::Run(params) => link.call("recipes.run", params, |r| {
                Some(LinkEvent::RecipeStarted(r.and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string()))))
            }),
            RecipeCall::Validate(source) => link.call("recipes.validate", json!({"source": source}), |r| {
                Some(LinkEvent::RecipeChecked(r.and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string()))))
            }),
            RecipeCall::Save { key, source } => link.call("recipes.save", json!({"key": key, "source": source}), |r| {
                Some(LinkEvent::RecipeChecked(r.and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string()))))
            }),
            RecipeCall::Runs => self.state.recipes.dirty = true,
            RecipeCall::Open(id) => link.call("recipes.get", json!({"id": id}), |r| {
                Some(LinkEvent::RecipeRun(r.and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string()))))
            }),
            RecipeCall::Pick { id, step } => link.call("recipes.pick", json!({"id": id, "step": step}), |r| {
                Some(LinkEvent::RecipePicked(r.and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string()))))
            }),
            RecipeCall::CancelRun(id) => {
                if let Some(view) = self.state.recipes.run.as_mut() {
                    view.busy = true;
                }
                link.call("recipes.cancel", json!({"id": id}), |r| {
                    Some(LinkEvent::RecipeRun(r.and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string()))))
                });
            }
            RecipeCall::Resume(id) => {
                if let Some(view) = self.state.recipes.run.as_mut() {
                    view.busy = true;
                }
                link.call("recipes.resume", json!({"id": id}), |r| {
                    Some(LinkEvent::RecipeRun(r.and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string()))))
                });
            }
        }
    }

    /// `audit.list` (the newest 500).
    fn load_audit(&self) {
        if let Some(link) = &self.link {
            link.call("audit.list", json!({"limit": 500}), |r| {
                Some(match r.and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string())) {
                    Ok(records) => LinkEvent::Audit(records),
                    Err(error) => LinkEvent::Failed { method: "audit.list".into(), error },
                })
            });
        }
    }

    /// A request of the Narrator section; every answer comes back as [`LinkEvent::Tts`].
    fn tts(&mut self, call: shell::TtsCall) {
        use craftcrew_proto::TtsProvider;
        use shell::TtsCall;
        use state::TtsEvent;
        let Some(link) = &self.link else {
            let text = self.offline();
            self.state.apply(LinkEvent::Tts(TtsEvent::Message { part: "key".into(), ok: false, text }));
            return;
        };
        let status = |part: &'static str| {
            move |r: Result<serde_json::Value, String>| match r.and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string())) {
                Ok(status) => Some(LinkEvent::Tts(TtsEvent::Status(Box::new(status)))),
                Err(e) => Some(LinkEvent::Tts(TtsEvent::Message { part: part.to_owned(), ok: false, text: e })),
            }
        };
        // A provider's lists; a failure is said under the provider's part.
        let lists = |provider: TtsProvider, refresh: bool| {
            let part = provider.as_str();
            link.call("tts.voices", json!({"provider": provider, "refresh": refresh}), move |r| {
                Some(match r.and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string())) {
                    Ok(voices) => LinkEvent::Tts(TtsEvent::Voices(provider, voices)),
                    Err(text) => LinkEvent::Tts(TtsEvent::Message { part: part.to_owned(), ok: false, text }),
                })
            });
            link.call("tts.languages", json!({"provider": provider}), move |r| {
                r.and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string())).ok().map(|l| LinkEvent::Tts(TtsEvent::Languages(provider, l)))
            });
            if provider == TtsProvider::ElevenLabs {
                link.call("tts.models", json!({"refresh": refresh}), |r| {
                    r.and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string())).ok().map(|m| LinkEvent::Tts(TtsEvent::Models(m)))
                });
            }
        };
        match call {
            TtsCall::Load { refresh } => {
                link.call("tts.status", json!({"refresh": refresh}), status("status"));
                lists(TtsProvider::Edge, refresh);
                // Without a key ElevenLabs has no lists to give: they are asked once one is saved.
                // (Before the first status, its answer asks for them when there is a key.)
                if self.state.settings.narrator.status.as_ref().is_some_and(|s| s.elevenlabs.key_set) {
                    lists(TtsProvider::ElevenLabs, refresh);
                }
            }
            TtsCall::LoadElevenLabs => lists(TtsProvider::ElevenLabs, false),
            TtsCall::SetKey(key) => {
                self.state.apply(LinkEvent::Tts(TtsEvent::Message {
                    part: "key".into(),
                    ok: true,
                    text: "Checking the key with ElevenLabs…".into(),
                }));
                link.call("tts.set_key", json!({"key": key}), |r| match r.and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string())) {
                    Ok(status) => Some(LinkEvent::Tts(TtsEvent::Status(Box::new(status)))),
                    Err(e) => Some(LinkEvent::Tts(TtsEvent::Message { part: "key".into(), ok: false, text: e })),
                });
            }
            TtsCall::ClearKey => link.call("tts.clear_key", json!(null), status("key")),
            TtsCall::Preview { provider, voice, language, text } => {
                let sample = provider == TtsProvider::ElevenLabs && text.is_none();
                let playing = if sample { "Playing the voice's sample (no characters spent)…" } else { "Speaking the preview…" };
                self.state.settings.narrator.preview_provider = Some(provider);
                self.state.apply(LinkEvent::Tts(TtsEvent::Message { part: "preview".into(), ok: true, text: playing.into() }));
                link.call("tts.preview", json!({"provider": provider, "voice": voice, "language": language, "text": text}), |r| match r {
                    Ok(_) => None,
                    Err(e) => Some(LinkEvent::Tts(TtsEvent::Message { part: "preview".into(), ok: false, text: e })),
                });
            }
            TtsCall::StopPreview => link.call("tts.preview_stop", json!(null), |_| {
                Some(LinkEvent::Tts(TtsEvent::Message { part: "preview".into(), ok: true, text: "Stopped.".into() }))
            }),
        }
    }

    /// Why nothing reaches a daemon.
    fn offline(&self) -> String {
        if self.state.connection == Connection::Demo { "sample state: nothing runs".into() } else { "the daemon is not connected".into() }
    }

    /// The Sessions screen: the list once (again after reconnecting), and the open session when it
    /// changed or a message was added or ended.
    fn load_sessions(&mut self) {
        // The sample state has its sessions in memory: the one opened is shown from there.
        if self.state.connection == Connection::Demo {
            let sessions = &mut self.state.sessions;
            if sessions.open != self.loaded_session || sessions.view.is_none() {
                self.loaded_session = sessions.open.clone();
                if let Some(info) = sessions.open.as_deref().and_then(demo::session) {
                    sessions.view = Some(demo::session_view(info));
                }
            }
            return;
        }
        let Some(link) = self.link.as_ref().filter(|_| self.state.connection.is_connected()) else { return };
        let sessions = &mut self.state.sessions;
        if sessions.dirty {
            sessions.dirty = false;
            link.call("sessions.list", json!(null), |r| {
                Some(match r.and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string())) {
                    Ok(list) => LinkEvent::Sessions(list),
                    Err(error) => LinkEvent::Failed { method: "sessions.list".into(), error },
                })
            });
            // A daemon without skills has none to offer.
            link.call("skills.list", json!(null), |r| {
                Some(LinkEvent::Skills(r.and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string())).unwrap_or_default()))
            });
            // A daemon without templates has none to offer.
            link.call("templates.list", json!(null), |r| {
                Some(LinkEvent::Templates(r.and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string())).unwrap_or_default()))
            });
        }
        if sessions.open != self.loaded_session || sessions.reload {
            sessions.reload = false;
            self.loaded_session = sessions.open.clone();
            if let Some(id) = sessions.open.clone() {
                link.call("sessions.get", json!({"id": id}), |r| {
                    Some(LinkEvent::SessionLoaded(r.and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string()))))
                });
            }
        }
    }

    /// The folders of the open session and of the open task, read again when they changed: by
    /// the link, on its threads, one reading of each at a time and not more often than
    /// [`SCAN_EVERY`] (an agent writing frames changes its folder many times a second).
    fn scan_folders(&mut self, ctx: &egui::Context) {
        let Some(link) = self.link.as_ref().filter(|_| self.state.connection.is_connected()) else { return };
        let now = Instant::now();
        let due = |last: Option<Instant>| last.is_none_or(|at| now.duration_since(at) >= SCAN_EVERY);
        if let Some(view) = self.state.sessions.view.as_mut().filter(|v| v.stale && !v.scanning) {
            if due(self.session_scanned) {
                (view.stale, view.scanning) = (false, true);
                self.session_scanned = Some(now);
                link.scan_session(view.id(), &view.info.summary.workdir);
            } else {
                ctx.request_repaint_after(SCAN_EVERY);
            }
        }
        if let Some(d) = self.state.detail.as_mut().filter(|d| d.stale && !d.scanning) {
            if due(self.task_scanned) {
                (d.stale, d.scanning) = (false, true);
                self.task_scanned = Some(now);
                link.scan_task(d.id(), d.info.summary.session.as_deref(), &d.info.workdir);
            } else {
                ctx.request_repaint_after(SCAN_EVERY);
            }
        }
    }

    /// What the screens want to know about videos and sounds (`media.info`, `media.poster`), the
    /// sound to play or stop, and, while one plays, whether it is still heard.
    fn ask_media(&mut self, ctx: &egui::Context) {
        if let Some(again) = self.state.media.tick() {
            ctx.request_repaint_after(again);
        }
        let Some(link) = self.link.as_ref().filter(|_| self.state.connection.is_connected()) else { return };
        for want in self.state.media.take(true) {
            let (method, params) = want.request();
            let parsed = |r: Result<serde_json::Value, String>| r;
            match want {
                media::Want::Info(path, size) => link.call(method, params, move |r| {
                    let result = parsed(r).and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string()));
                    Some(LinkEvent::Media(media::MediaEvent::Info { path, size, result }))
                }),
                media::Want::Poster(path, size) => link.call(method, params, move |r| {
                    let result = parsed(r).and_then(|v| {
                        serde_json::from_value::<craftcrew_proto::media::MediaPoster>(v)
                            .map(|p| p.png_path.display().to_string())
                            .map_err(|e| e.to_string())
                    });
                    Some(LinkEvent::Media(media::MediaEvent::Poster { path, size, result }))
                }),
                media::Want::Play(path) => {
                    link.call(method, params, move |r| r.err().map(|error| LinkEvent::Media(media::MediaEvent::PlayFailed { path, error })));
                }
                // Stopping what already ended is no error.
                media::Want::Stop => link.call(method, params, |_| None),
            }
        }
        // A sound of an unknown length ends when the daemon says nothing is heard any more.
        let now = Instant::now();
        if self.state.media.playing.is_some() && self.playing_asked.is_none_or(|at| now.duration_since(at) >= PLAYING_EVERY) {
            self.playing_asked = Some(now);
            link.call("media.playing", json!(null), |r| {
                let heard = r.ok().and_then(|v| v.get("playing").and_then(serde_json::Value::as_bool))?;
                Some(LinkEvent::Media(media::MediaEvent::Playing(heard)))
            });
        }
    }

    /// The open task changed (or the link came back): ask for it in full, once.
    fn load_open_task(&mut self) {
        if self.state.open_task == self.loaded_task {
            return;
        }
        // Another task: nothing of the last one stays; the same one again (reconnected) is
        // shown until it is loaded anew.
        if self.state.detail.as_ref().map(|d| d.id()) != self.state.open_task.as_deref() {
            self.state.detail = None;
            self.state.viewer = None;
        }
        let Some(id) = self.state.open_task.clone() else {
            self.loaded_task = None;
            return;
        };
        match &self.link {
            Some(link) if self.state.connection.is_connected() => link.load_task(&id),
            // Asked for once connected.
            Some(_) => return,
            None if self.state.connection == Connection::Demo => self.state.detail = demo::detail(&id),
            None => {}
        }
        self.loaded_task = Some(id);
    }

    fn drain_control(&mut self, ctx: &egui::Context) {
        let Some(rx) = self.control.take() else { return };
        while let Ok(req) = rx.try_recv() {
            match control::handle(self, ctx, &req) {
                Outcome::Done(v) => {
                    let _ = req.reply.send(v);
                }
                Outcome::Screenshot { path, data } => {
                    self.screenshot_token += 1;
                    let token = self.screenshot_token;
                    self.queued_screenshots.push((token, 0));
                    let deadline = Instant::now() + SCREENSHOT_DEADLINE;
                    self.pending_screenshots.push(PendingScreenshot { token, path, data, reply: req.reply, deadline });
                }
            }
        }
        self.control = Some(rx);
    }

    fn issue_screenshots(&mut self, ctx: &egui::Context) {
        self.queued_screenshots.retain_mut(|(token, frames)| {
            *frames += 1;
            if *frames >= SCREENSHOT_SETTLE_FRAMES {
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::new(*token)));
                false
            } else {
                true
            }
        });
        if !self.queued_screenshots.is_empty() || !self.pending_screenshots.is_empty() {
            ctx.request_repaint_after(Duration::from_millis(16));
        }
    }

    fn collect_screenshots(&mut self, ctx: &egui::Context) {
        if self.pending_screenshots.is_empty() {
            return;
        }
        let shots: Vec<(u64, std::sync::Arc<egui::ColorImage>)> = ctx.input(|i| {
            i.raw
                .events
                .iter()
                .filter_map(|e| match e {
                    egui::Event::Screenshot { user_data, image, .. } => {
                        let token = user_data.data.as_ref().and_then(|d| d.downcast_ref::<u64>()).copied()?;
                        Some((token, image.clone()))
                    }
                    _ => None,
                })
                .collect()
        });
        for (token, image) in shots {
            if let Some(i) = self.pending_screenshots.iter().position(|p| p.token == token) {
                let p = self.pending_screenshots.remove(i);
                let _ = p.reply.send(control::save_screenshot(&image, p.path.as_deref(), p.data));
            }
        }
    }

    fn expire_screenshots(&mut self) {
        let now = Instant::now();
        self.pending_screenshots.retain(|p| {
            if now < p.deadline {
                return true;
            }
            let _ = p.reply.send(json!({"ok": false, "error": "no frame was presented (screen locked, window minimized or fully covered)"}));
            false
        });
    }
}

/// `tool` (`open`) with `args`; a failure goes to the status line.
/// Finder's choosers: the POSIX paths of the files or folders chosen, one per line (osascript
/// fails when cancelled).
const PICK_FILES: &str = "set chosen to choose file with prompt \"Files with the material\" with multiple selections allowed
set out to \"\"
repeat with f in chosen
set out to out & POSIX path of f & linefeed
end repeat
return out";
const PICK_FOLDERS: &str = "set chosen to choose folder with prompt \"Folders with the material\" with multiple selections allowed
set out to \"\"
repeat with f in chosen
set out to out & POSIX path of f & linefeed
end repeat
return out";

impl CraftCrewApp {
    /// Ask for the material on a thread (the chooser waits for the user); [`Self::logic`] takes
    /// the answer.
    fn pick_material(&mut self, kind: shell::Pick) {
        if self.picking.is_some() {
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        let tool = self.picker.clone();
        std::thread::spawn(move || {
            let chosen = match tool {
                Some(tool) => pick_with(&tool, kind),
                None => pick_native(kind),
            };
            if let Err(e) = &chosen {
                log::warn!("choosing the material: {e}");
            }
            let _ = tx.send(chosen);
        });
        self.picking = Some(rx);
    }
}

/// `tool` (`osascript`) with Finder's chooser for `kind`; nothing when it was cancelled.
fn pick_with(tool: &std::path::Path, kind: shell::Pick) -> Result<Vec<std::path::PathBuf>, String> {
    let script = match kind {
        shell::Pick::Files => PICK_FILES,
        shell::Pick::Folders => PICK_FOLDERS,
    };
    let out = std::process::Command::new(tool).args(["-e", script]).output().map_err(|e| format!("{}: {e}", tool.display()))?;
    Ok(if out.status.success() { path_lines(&out.stdout) } else { Vec::new() })
}

/// One path per line, blank lines left out.
fn path_lines(out: &[u8]) -> Vec<std::path::PathBuf> {
    String::from_utf8_lossy(out).lines().map(str::trim).filter(|l| !l.is_empty()).map(std::path::PathBuf::from).collect()
}

/// Finder's chooser, through `osascript`.
#[cfg(target_os = "macos")]
fn pick_native(kind: shell::Pick) -> Result<Vec<std::path::PathBuf>, String> {
    pick_with(std::path::Path::new("/usr/bin/osascript"), kind)
}

/// Explorer's file or folder dialog (several at once).
#[cfg(windows)]
fn pick_native(kind: shell::Pick) -> Result<Vec<std::path::PathBuf>, String> {
    let dialog = rfd::FileDialog::new();
    let chosen = match kind {
        shell::Pick::Files => dialog.set_title("Files with the material").pick_files(),
        shell::Pick::Folders => dialog.set_title("Folders with the material").pick_folders(),
    };
    Ok(chosen.unwrap_or_default())
}

/// `zenity` (GNOME and most desktops), else `kdialog` (KDE, one folder at a time).
#[cfg(not(any(target_os = "macos", windows)))]
fn pick_native(kind: shell::Pick) -> Result<Vec<std::path::PathBuf>, String> {
    use std::process::Command;
    let (title, zenity_kind, kdialog) = match kind {
        shell::Pick::Files => ("Files with the material", None, ["--getopenfilename", "--multiple", "--separate-output"].as_slice()),
        shell::Pick::Folders => ("Folders with the material", Some("--directory"), ["--getexistingdirectory"].as_slice()),
    };
    let zenity =
        Command::new("zenity").args(["--file-selection", "--multiple", "--separator=\n", &format!("--title={title}")]).args(zenity_kind).output();
    let out = match zenity {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Command::new("kdialog").args(kdialog).args(["--title", title]).output(),
        other => other,
    };
    match out {
        Ok(out) => Ok(if out.status.success() { path_lines(&out.stdout) } else { Vec::new() }),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            Err("Neither zenity nor kdialog is installed: drop the files or folders on the window instead.".to_owned())
        }
        Err(e) => Err(format!("The file chooser: {e}")),
    }
}

/// What opens files, folders and links: `open` on macOS, Explorer on Windows, `xdg-open` elsewhere.
const OPENER: &str = if cfg!(target_os = "macos") {
    "/usr/bin/open"
} else if cfg!(windows) {
    "explorer"
} else {
    "xdg-open"
};

fn open_in_finder(tool: &std::path::Path, args: &[&str], state: &mut UiState) {
    if let Err(e) = std::process::Command::new(tool).args(args).spawn() {
        could_not_open(state, tool, &e);
    }
}

/// The system's opener did not start: said in plain words, the program and its error in "Details".
fn could_not_open(state: &mut UiState, tool: &std::path::Path, e: &std::io::Error) {
    state.notices.error("Could not open it: the system's file manager did not start.", Some(format!("{}: {e}", tool.display())));
}

/// `path` selected in its folder: `open -R` on macOS, `explorer /select,` on Windows; elsewhere the
/// folder it is in opens.
fn reveal(tool: &std::path::Path, path: &str, state: &mut UiState) {
    #[cfg(target_os = "macos")]
    open_in_finder(tool, &["-R", path], state);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        // Explorer reads `/select,"<path>"` itself; quoting the whole argument, as `arg` does, breaks it.
        if let Err(e) = std::process::Command::new(tool).raw_arg(format!("/select,\"{path}\"")).spawn() {
            could_not_open(state, tool, &e);
        }
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        let folder = std::path::Path::new(path).parent().map_or_else(|| path.to_owned(), |p| p.display().to_string());
        open_in_finder(tool, &[&folder], state);
    }
}

/// What `apps.stop_started` did, in one line.
fn stop_started_notice(result: &serde_json::Value) -> String {
    let results: Vec<craftcrew_proto::ipc::StartedStopped> = serde_json::from_value(result.clone()).unwrap_or_default();
    if results.is_empty() {
        return "No app started by CraftCrew is running.".into();
    }
    let names = |outcome| results.iter().filter(|r| r.outcome == outcome).map(|r| r.app.display_name()).collect::<Vec<_>>().join(", ");
    let mut parts = Vec::new();
    for (outcome, said) in [
        (craftcrew_proto::ipc::StopOutcome::Stopped, "Quit"),
        (craftcrew_proto::ipc::StopOutcome::StillRunning, "Still open (they may be asking about unsaved changes)"),
        (craftcrew_proto::ipc::StopOutcome::Failed, "Not quit"),
    ] {
        let list = names(outcome);
        if !list.is_empty() {
            parts.push(format!("{said}: {list}."));
        }
    }
    parts.join(" ")
}

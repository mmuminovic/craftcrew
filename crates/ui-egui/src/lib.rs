//! `orkestar-ui-egui` (L5): Orkestar's window: the screens and controls, in the Craft apps' look
//! (egui + `craft-ui`). Thin: it depends only on `orkestar-proto` and `orkestar-ipc` and does
//! everything through the daemon (`cargo xtask layers` checks this).
//!
//! - [`OrkestarApp`]: the window; the desktop app (`apps/orkestar`) runs it in eframe.
//! - [`link`]: the background thread that keeps the link to `ork daemon`.
//! - [`state`]: what the window shows; [`shell`]: the top bar and the left menu.
//! - [`control`]: the control channel's methods (`ui.state`, `ui.screenshot`, …).

pub mod apps_screen;
pub mod control;
pub mod demo;
pub mod link;
pub mod permission_select;
pub mod prompt_bar;
pub mod shell;
pub mod state;
pub mod theme;
pub mod thumbs;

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

/// How long a screenshot may wait for a presented frame.
const SCREENSHOT_DEADLINE: Duration = Duration::from_secs(8);
/// Frames between a `ui.screenshot` and the capture, so what it changed is drawn.
const SCREENSHOT_SETTLE_FRAMES: u32 = 3;

pub struct OrkestarApp {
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
}

impl OrkestarApp {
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
        }
    }

    /// The demo (`orkestar --demo`): a made-up state like the sketch's, no daemon.
    pub fn demo() -> Self {
        let mut app = Self::new(demo::state());
        app.images = demo::images();
        app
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
    pub fn logic(&mut self, ctx: &egui::Context) {
        if let Some(link) = &self.link {
            for event in link.drain() {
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
        for (key, image) in std::mem::take(&mut self.images) {
            self.thumbs.insert(&ctx, &key, image);
        }
        self.collect_screenshots(&ctx);
        let mut actions = shell::show(ui, &mut self.state, &mut self.thumbs);
        if std::mem::take(&mut self.prompt_send) {
            prompt_bar::submit(&mut self.state, &mut actions);
        }
        for action in actions {
            match action {
                Action::StopAll => match &self.link {
                    Some(link) => link.request("tasks.cancel_all", json!({})),
                    None => self.state.notice = Some("Daemon nije povezan.".into()),
                },
                Action::Run(params) => match &self.link {
                    Some(link) => link.enqueue(params),
                    None => {
                        let why =
                            if self.state.connection == Connection::Demo { "Primer stanja: ništa se ne pokreće." } else { "Daemon nije povezan." };
                        self.state.apply(LinkEvent::Sent(Err(why.into())));
                    }
                },
                Action::SetConfig(key, value) => {
                    if let Some(link) = &self.link {
                        link.request("config.set", json!({"key": key, "value": value}));
                    }
                }
                Action::App(app, op) => match &self.link {
                    Some(link) => {
                        self.state.busy.insert(app, op.busy_label().to_owned());
                        self.state.app_results.remove(&app);
                        link.app_op(app, op);
                    }
                    None => {
                        let why =
                            if self.state.connection == Connection::Demo { "primer stanja: ništa se ne pokreće" } else { "daemon nije povezan" };
                        self.state.apply(LinkEvent::AppOp { app, op, result: Err(why.into()) });
                    }
                },
            }
        }
        self.issue_screenshots(&ctx);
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

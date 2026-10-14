//! `PromptBar`: one prompt for the chosen apps, at the bottom of the window (the sketch's prompt
//! bar). Apps (installed ones as chips; the others "install"), the way of working, the agent,
//! the permission mode (`PermissionSelect`), and "Send" (⌘ Enter) → `tasks.enqueue`.
//!
//! While "Dangerously skip permissions" is chosen the bar has a red frame and says what it
//! means; with `confirm_dangerous` on, sending asks first (with "Don't ask again").

use craftcrew_proto::ipc::AppStatus;
use craftcrew_proto::{AgentKind, CraftApp, RunMode};
use egui::{Align, Color32, CornerRadius, Frame, Key, KeyboardShortcut, Layout, Margin, Modifiers, RichText, Stroke};

use crate::permission_select::{DANGEROUS_TOOLTIP, permission_select};
use crate::shell::Action;
use crate::state::{Screen, UiState};
use crate::theme::TOKENS;

/// Why "Both" cannot be chosen now: the chosen apps without their `<app>-cli`.
pub fn both_unavailable(state: &UiState) -> Option<String> {
    let chosen: Vec<&AppStatus> = state.apps.iter().filter(|a| a.installed && state.prompt.apps.contains(&a.app)).collect();
    if chosen.is_empty() {
        return Some("\"Both\": pick an app first.".into());
    }
    let missing: Vec<&str> = chosen.iter().filter(|a| a.cli_version.is_none()).map(|a| a.app.as_str()).collect();
    (!missing.is_empty()).then(|| {
        let install: Vec<String> = missing.iter().map(|a| format!("`craftcrew install-cli {a}`")).collect();
        format!(
            "\"Both\" needs the official CLI ({}): {}.",
            missing.iter().map(|a| format!("{a}-cli")).collect::<Vec<_>>().join(", "),
            install.join(", ")
        )
    })
}

/// Under the controls while dangerous mode is chosen.
pub const DANGER_NOTE: &str = "Dangerously skip permissions: Claude gets --dangerously-skip-permissions, Codex \
--dangerously-bypass-approvals-and-sandbox. The agent does everything without asking, and the task is written to the Audit log.";

/// The prompt field grows with the text up to this height (about eight lines), then scrolls.
pub const PROMPT_MAX_HEIGHT: f32 = 160.0;

/// ⌘ Enter (Ctrl+Enter elsewhere).
pub const SEND: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::Enter);

/// [`SEND`] as people read it.
pub const SEND_KEYS: &str = if cfg!(target_os = "macos") { "⌘ Enter" } else { "Ctrl+Enter" };

pub fn show(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    // Before the text field, or it would take the Enter as a new line.
    let shortcut = ui.input_mut(|i| i.consume_shortcut(&SEND));
    let dangerous = state.prompt_permission().is_dangerous();
    // On the Sessions screen the prompt is the next message of the open session (or a new one).
    let in_session = state.screen == Screen::Sessions;
    let hint = match (in_session, state.sessions.open.is_some()) {
        (true, true) => "Message this session… The agent continues where it left off, in the session's folder.",
        (true, false) => "Start a new session: what should be done? E.g. \"Make a poster with a logo and a photo, export a PNG.\"",
        (false, _) => "What should be done? E.g. \"Make a poster: a logo in VectorCraft, a photo in PhotoCraft, export a PNG.\"",
    };
    let frame =
        Frame::NONE.fill(t.panel).inner_margin(Margin::symmetric(14, 12)).stroke(if dangerous { Stroke::new(2.0, t.danger) } else { Stroke::NONE });
    frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 10.0;
        Frame::NONE.fill(t.bg).stroke(Stroke::new(1.0, t.line)).corner_radius(CornerRadius::same(8)).inner_margin(Margin::symmetric(10, 8)).show(
            ui,
            |ui| {
                // A long prompt scrolls instead of pushing the window's content away.
                egui::ScrollArea::vertical().id_salt("craftcrew-prompt-scroll").max_height(PROMPT_MAX_HEIGHT).auto_shrink([false, true]).show(
                    ui,
                    |ui| {
                        ui.add(
                            egui::TextEdit::multiline(&mut state.prompt.text)
                                .id_salt("craftcrew-prompt")
                                .hint_text(hint)
                                .desired_rows(2)
                                .desired_width(f32::INFINITY)
                                .frame(egui::Frame::NONE),
                        );
                    },
                );
            },
        );
        folders_row(ui, state, actions);
        let mut send = shortcut;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let apps: Vec<AppStatus> = CraftApp::ALL.iter().map(|&a| state.app(a)).collect();
            for a in &apps {
                chip(ui, state, a);
            }
            ui.add_space(6.0);
            // A session is one conversation with one agent, who uses the apps it needs.
            if !in_session {
                let mode = state.prompt_mode();
                let modes = [(RunMode::Single, "One agent for all", None), (RunMode::PerApp, "Agent per app", None)];
                if let Some(m) = segmented(ui, &modes, mode) {
                    state.prompt.mode = Some(m);
                }
            }
            let agent = state.prompt_agent();
            let why_not = both_unavailable(state);
            let both = (None, "Both", why_not.as_deref());
            let mut agents = vec![(Some(AgentKind::Claude), "Claude", None), (Some(AgentKind::Codex), "Codex", None)];
            if !in_session {
                agents.push(both);
            }
            let shown = if state.prompt.both && why_not.is_none() && !in_session { None } else { Some(agent) };
            match segmented(ui, &agents, shown) {
                Some(Some(a)) => {
                    state.prompt.agent = Some(a);
                    state.prompt.both = false;
                }
                Some(None) => {
                    state.prompt.both = true;
                    state.prompt.error = None;
                }
                None => {}
            }
            let mut permission = state.prompt_permission();
            if permission_select(ui, "prompt", &mut permission).changed() {
                state.prompt.permission = Some(permission);
                state.prompt.error = None;
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let enabled = !state.prompt.sending && state.connection.shows_content();
                let label = if state.prompt.sending { "Sending…".to_owned() } else { format!("Send  {SEND_KEYS}") };
                let button = egui::Button::new(RichText::new(label).strong().color(t.on_accent))
                    .fill(if dangerous { t.danger } else { t.accent })
                    .corner_radius(CornerRadius::same(7));
                let what = if in_session { "Sends the message to the session" } else { "Sends the prompt to the chosen apps" };
                if ui.add_enabled(enabled, button).on_hover_text(format!("{what} ({SEND_KEYS}).")).clicked() {
                    send = true;
                }
            });
        });
        if in_session {
            let note = if state.prompt.apps.iter().any(|a| state.app(*a).installed) {
                "The agent may use the chosen apps and starts only the ones the message needs."
            } else {
                "No app chosen: the agent may use any installed app and starts only the ones the message needs."
            };
            ui.label(RichText::new(note).size(11.5).color(t.muted));
        }
        if dangerous {
            ui.label(RichText::new(DANGER_NOTE).size(12.0).color(t.danger)).on_hover_text(DANGEROUS_TOOLTIP);
        }
        if let Some(error) = &state.prompt.error {
            ui.label(RichText::new(error).size(12.0).color(t.danger));
        } else if let Some(sent) = &state.prompt.sent {
            ui.label(RichText::new(sent).size(12.0).color(t.ok));
        }
        if send && !state.prompt.sending {
            submit(state, actions);
        }
    });
    confirm(ui.ctx(), state, actions);
}

/// The material: the folders chosen, each removable, and "Add folder…" (or drop folders on the
/// window).
fn folders_row(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let mut remove = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        if ui
            .small_button("Add folder…")
            .on_hover_text("Folders with the material to work from: the agent reads them and the apps open files from them; results go to the task folder. You can also drop folders on the window.")
            .clicked()
        {
            actions.push(Action::PickFolders);
        }
        if state.prompt.folders.is_empty() {
            ui.label(RichText::new("No material folders (optional)").size(11.5).color(t.muted));
        }
        for (i, folder) in state.prompt.folders.iter().enumerate() {
            let name = std::path::Path::new(folder).file_name().map_or_else(|| folder.clone(), |n| n.to_string_lossy().into_owned());
            Frame::NONE
                .stroke(Stroke::new(1.0, t.accent.gamma_multiply(0.6)))
                .corner_radius(CornerRadius::same(255))
                .inner_margin(Margin { left: 9, right: 3, top: 1, bottom: 1 })
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    ui.label(RichText::new(format!("Folder: {name}")).size(12.0)).on_hover_text(folder);
                    if ui.small_button("×").on_hover_text(format!("Remove {folder}")).clicked() {
                        remove = Some(i);
                    }
                });
        }
    });
    if let Some(i) = remove {
        state.prompt.folders.remove(i);
    }
}

/// What sending the prompt asks of the daemon: the next message of a session (on the Sessions
/// screen), or tasks.
fn request(state: &UiState) -> Result<Action, String> {
    if state.screen == Screen::Sessions { state.session_request().map(Action::SendSession) } else { state.prompt_request().map(Action::Run) }
}

/// "Send": a reason not to, the dangerous-mode question, or the request.
pub fn submit(state: &mut UiState, actions: &mut Vec<Action>) {
    state.prompt.sent = None;
    match request(state) {
        Err(e) => state.prompt.error = Some(e),
        Ok(_) if state.prompt_permission().is_dangerous() && state.defaults.confirm_dangerous => {
            state.prompt.error = None;
            state.prompt.confirming = true;
            state.prompt.dont_ask = false;
        }
        Ok(action) => {
            state.prompt.error = None;
            state.prompt.sending = true;
            actions.push(action);
        }
    }
}

/// An installed app as a chip that is on or off; the others ask to be installed.
fn chip(ui: &mut egui::Ui, state: &mut UiState, a: &AppStatus) {
    let t = TOKENS;
    let name = a.app.display_name();
    if !a.installed {
        let text = RichText::new(format!("{name} · install")).size(12.0).color(t.warn);
        let b = egui::Button::new(text)
            .fill(Color32::TRANSPARENT)
            .stroke(Stroke::new(1.0, t.warn.gamma_multiply(0.5)))
            .corner_radius(CornerRadius::same(255));
        if ui.add(b).on_hover_text(format!("{name} is not installed; opens the Apps screen.")).clicked() {
            state.screen = Screen::Apps;
        }
        return;
    }
    let on = state.prompt.apps.contains(&a.app);
    let text = RichText::new(name).size(12.0).color(if on { t.text } else { t.muted });
    let b = egui::Button::selectable(on, text)
        .fill(if on { t.accent.gamma_multiply(0.14) } else { Color32::TRANSPARENT })
        .stroke(Stroke::new(1.0, if on { t.accent } else { t.line }))
        .corner_radius(CornerRadius::same(255));
    if ui.add(b).on_hover_text(if on { "Chosen; click to leave it out." } else { "Click to include it in the prompt." }).clicked() {
        if on {
            state.prompt.apps.remove(&a.app);
        } else {
            state.prompt.apps.insert(a.app);
            state.prompt.error = None;
        }
    }
}

/// Buttons side by side, one of them chosen; a disabled one (`Some(why)`) says why on hover.
pub(crate) fn segmented<T: Copy + PartialEq>(ui: &mut egui::Ui, options: &[(T, &str, Option<&str>)], selected: T) -> Option<T> {
    let t = TOKENS;
    let mut picked = None;
    Frame::NONE.stroke(Stroke::new(1.0, t.line)).corner_radius(CornerRadius::same(7)).show(ui, |ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.horizontal(|ui| {
            for (value, label, disabled) in options {
                let on = *value == selected;
                let text = RichText::new(*label).size(12.5).color(if on { t.text } else { t.muted });
                let b = egui::Button::selectable(on, text).fill(if on { t.raised } else { Color32::TRANSPARENT }).corner_radius(CornerRadius::ZERO);
                let response = ui.add_enabled(disabled.is_none(), b);
                if let Some(why) = disabled {
                    response.on_disabled_hover_text(*why);
                } else if response.clicked() && !on {
                    picked = Some(*value);
                }
            }
        });
    });
    picked
}

/// The question before a dangerous run.
fn confirm(ctx: &egui::Context, state: &mut UiState, actions: &mut Vec<Action>) {
    if !state.prompt.confirming {
        return;
    }
    match ask_dangerous(ctx, "craftcrew-confirm-dangerous", &mut state.prompt.dont_ask, "Send without asking") {
        Some(true) => {
            if state.prompt.dont_ask {
                state.defaults.confirm_dangerous = false;
                actions.push(Action::SetConfig("confirm_dangerous".into(), "false".into()));
            }
            state.prompt.confirming = false;
            if let Ok(action) = request(state) {
                state.prompt.sending = true;
                actions.push(action);
            }
        }
        Some(false) => state.prompt.confirming = false,
        None => {}
    }
}

/// "Run without asking anything?" (with "Don't ask again"), while it is open: `Some(true)`
/// go, `Some(false)` cancelled, `None` not answered yet.
pub(crate) fn ask_dangerous(ctx: &egui::Context, id: &str, dont_ask: &mut bool, go_label: &str) -> Option<bool> {
    let t = TOKENS;
    let (mut close, mut go) = (false, false);
    let modal = egui::Modal::new(egui::Id::new(id))
        .frame(Frame::NONE.fill(t.panel).stroke(Stroke::new(2.0, t.danger)).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(18)));
    let response = modal.show(ctx, |ui| {
        ui.set_max_width(480.0);
        ui.spacing_mut().item_spacing.y = 8.0;
        ui.label(RichText::new("Run without asking anything?").heading().strong().color(t.danger));
        ui.label(DANGER_NOTE);
        ui.label(RichText::new(DANGEROUS_TOOLTIP).size(12.0).color(t.muted));
        ui.checkbox(dont_ask, "Don't ask again");
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let send = egui::Button::new(RichText::new(go_label).strong().color(t.on_accent)).fill(t.danger).corner_radius(CornerRadius::same(7));
            if ui.add(send).clicked() {
                go = true;
            }
            if ui.add(egui::Button::new("Cancel").corner_radius(CornerRadius::same(7))).clicked() {
                close = true;
            }
        });
    });
    if go {
        Some(true)
    } else if close || response.should_close() {
        Some(false)
    } else {
        None
    }
}

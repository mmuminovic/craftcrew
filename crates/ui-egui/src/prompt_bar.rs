//! `PromptBar`: the next message of the session open on the Sessions screen (or the first one of
//! a new session), across the bottom of the window; the other screens have none. Apps (installed ones as
//! chips; the others "install"), the agent with its model and effort (`model_picker`; "Default":
//! Settings, else the CLI's), the permission mode (`PermissionSelect`), and "Send"
//! (⌘ Enter) → `sessions.send`. A session is one agent who uses the apps it needs, so there is no
//! "Agent per app" or "Both" here (`craftcrew run` and the recipes have them).
//!
//! While "Dangerously skip permissions" is chosen the bar has a red frame and says what it
//! means; with `confirm_dangerous` on, sending asks first (with "Don't ask again").

use craftcrew_proto::ipc::AppStatus;
use craftcrew_proto::{AgentKind, CraftApp};
use egui::{Align, Color32, CornerRadius, Frame, Key, KeyboardShortcut, Layout, Margin, Modifiers, RichText, Stroke};

use crate::model_picker::{COMPACT_WIDTH, effort_combo, model_combo};
use crate::permission_select::{DANGEROUS_TOOLTIP, permission_select};
use crate::shell::Action;
use crate::state::{Screen, UiState};
use crate::theme::TOKENS;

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
    // The next message of the open session, or the first of a new one.
    let hint = if state.sessions.open.is_some() {
        "Message this session… The agent continues where it left off, in the session's folder."
    } else {
        "Start a new session: what should be done? E.g. \"Make a poster with a logo and a photo, export a PNG.\""
    };
    if let Some(fresh) = crate::sessions_screen::fresh_hint(state) {
        ui.label(RichText::new(fresh).size(12.0).color(t.muted)).on_hover_text(
            "Its last conversation has grown past Settings › Fresh start after (tokens): instead of resuming it, the agent starts a new one with the session's journal (crew.md), so every step reads less.",
        );
    }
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
        });
        // The agent and how it works, then "Send": a row of their own, so the pickers never push
        // "Send" away (on a narrow window they wrap).
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            // A session is one conversation with one agent, who uses the apps it needs.
            let agents = [(AgentKind::Claude, "Claude", None), (AgentKind::Codex, "Codex", None), (AgentKind::Gemini, "Gemini", None)];
            if let Some(a) = segmented(ui, &agents, state.prompt_agent()) {
                state.prompt.set_agent(a);
            }
            model_and_effort(ui, state, actions);
            let mut permission = state.prompt_permission();
            if permission_select(ui, "prompt", &mut permission).changed() {
                state.prompt.permission = Some(permission);
                state.prompt.error = None;
            }
            // Only an open session has a conversation to start afresh.
            if state.sessions.open.is_some() {
                ui.checkbox(&mut state.prompt.fresh, "Fresh start").on_hover_text(
                    "The next message starts a fresh agent conversation, with the session's journal (crew.md), instead of continuing the last one: a smaller context, so every step reads less.",
                );
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let enabled = !state.prompt.sending && state.connection.shows_content();
                let label = if state.prompt.sending { "Sending…".to_owned() } else { format!("Send  {SEND_KEYS}") };
                let button = egui::Button::new(RichText::new(label).strong().color(t.on_accent))
                    .fill(if dangerous { t.danger } else { t.accent })
                    .corner_radius(CornerRadius::same(7));
                if ui.add_enabled(enabled, button).on_hover_text(format!("Sends the message to the session ({SEND_KEYS}).")).clicked() {
                    send = true;
                }
            });
        });
        let note = apps_note(state);
        ui.label(RichText::new(note).size(11.5).color(t.muted));
        if dangerous {
            ui.label(RichText::new(DANGER_NOTE).size(12.0).color(t.danger)).on_hover_text(DANGEROUS_TOOLTIP);
        }
        if let Some(error) = &state.prompt.error {
            ui.label(RichText::new(error).size(12.0).color(t.danger));
        }
        if send && !state.prompt.sending {
            submit(state, actions);
        }
    });
    confirm(ui.ctx(), state, actions);
}

/// Under the controls: where the message goes with the apps chosen. In a session with an agent per
/// app, one app goes to that app's agent and several to a coordinator (and none is not sent).
pub fn apps_note(state: &UiState) -> String {
    let apps = state.prompt_apps();
    if state.session_mode() == craftcrew_proto::SessionMode::PerApp {
        return match apps.as_slice() {
            [] => "Agent per app: choose the apps for this message.".to_owned(),
            [app] => format!("Goes to the {} agent.", app.display_name()),
            _ => "A coordinator plans it and the app agents do the steps.".to_owned(),
        };
    }
    if apps.is_empty() {
        "No app chosen: the agent may use any installed app and starts only the ones the message needs.".to_owned()
    } else {
        "The agent may use the chosen apps and starts only the ones the message needs.".to_owned()
    }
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

/// The model and effort pickers of the chosen agent, beside it: "Default (…)", the models its CLI
/// lists (Claude also "Other…", a full name typed in), and the efforts of that model — no effort
/// picker for a model that takes none. On a narrow window they wrap to the next line.
fn model_and_effort(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let agent = state.prompt_agent();
    let defaults = state.agent_defaults.get(&agent).cloned().unwrap_or_default();
    let model_default = if defaults.model.is_empty() { "CLI's".to_owned() } else { defaults.model.clone() };
    let picked = model_combo(ui, "prompt-model", agent, state.catalogs.get(&agent), state.prompt.model.as_deref(), &model_default, COMPACT_WIDTH);
    if picked.opened {
        state.want_models(agent, false, actions);
    }
    let catalog = state.catalog(agent).cloned();
    if let Some(model) = picked.value {
        state.prompt.other_model = false;
        state.prompt.set_model(model, catalog.as_ref());
    }
    if picked.other {
        state.prompt.other_model = true;
    }
    // A full model name (Claude), typed in.
    let custom = state.prompt.model.as_deref().is_some_and(|m| !crate::model_picker::listed(catalog.as_ref(), m));
    if agent == AgentKind::Claude && (state.prompt.other_model || custom) {
        let mut text = state.prompt.model.clone().unwrap_or_default();
        let field = egui::TextEdit::singleline(&mut text).hint_text("full model name").desired_width(170.0).font(egui::TextStyle::Small);
        if ui.add(field).on_hover_text("A Claude model's full name, e.g. claude-opus-4-6-20260101").changed() {
            let text = text.trim().to_owned();
            state.prompt.set_model(Some(text).filter(|t| !t.is_empty()), catalog.as_ref());
        }
    }
    let model = state.prompt.model.clone();
    let efforts = match &catalog {
        Some(c) => crate::model_picker::efforts_for(c, model.as_deref()),
        None => Some(Vec::new()),
    };
    // The effort is in the model's name: nothing to pick.
    let Some(efforts) = efforts else {
        state.prompt.effort = None;
        return;
    };
    let cli_default = catalog.as_ref().and_then(|c| crate::model_picker::default_effort(c, model.as_deref()));
    let effort_default =
        if !defaults.effort.is_empty() { defaults.effort.clone() } else { cli_default.clone().unwrap_or_else(|| "CLI's".to_owned()) };
    let ready = catalog.is_some();
    let picked = effort_combo(ui, "prompt-effort", &efforts, cli_default.as_deref(), state.prompt.effort.as_deref(), &effort_default, 130.0, ready);
    if picked.opened {
        state.want_models(agent, false, actions);
    }
    if let Some(effort) = picked.value {
        state.prompt.effort = effort;
    }
}

/// What sending the prompt asks of the daemon: the next message of the open session (or the
/// first of a new one). Only the Sessions screen has the prompt bar.
fn request(state: &UiState) -> Result<Action, String> {
    if state.screen != Screen::Sessions {
        return Err("Messages go to a session: open the Sessions screen and pick one, or start a new one.".into());
    }
    state.session_request().map(Action::SendSession)
}

/// "Send": a reason not to, the dangerous-mode question, or the request.
pub fn submit(state: &mut UiState, actions: &mut Vec<Action>) {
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
    if ui.add(b).on_hover_text(if on { "Chosen; click to leave it out." } else { "Click to let the agent use it." }).clicked() {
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

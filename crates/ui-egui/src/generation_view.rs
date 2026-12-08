//! What the window shows of pictures made from a prompt and of clips the user makes
//! (docs/ARCHITECTURE.md › AI generation):
//!
//! - [`pictures`]: a card in the conversation for every picture a message generated
//!   (`AgentEvent::Generated`): the picture, whose image tool made it, its size, which picture of
//!   the message it is, the prompt (with "Copy prompt") and "Use as material";
//! - [`options`]: "Images" in the composer's Options: "Generate images" and the pictures a message
//!   makes before it asks, or why there is no generator on this computer;
//! - [`approval_title`]: what the approval card says when a message wants one more picture than
//!   its limit;
//! - [`capability`]: a row per agent in Settings › Subscriptions from what `agents.capabilities`
//!   says (it comes with the `doctor` report): images yes / no / unknown, and how;
//! - [`handoff`]: the card "Waiting for your clips (2 of 3)" at the end of a conversation whose
//!   session asked the user for clips: every clip with "Copy prompt", "Reveal folder" and
//!   "Continue with these takes".
//!
//! CraftCrew makes a picture only through an agent CLI's own image tool on its subscription, and
//! no video at all: nothing here names a service or a key.

use craftcrew_proto::capabilities::{AgentCapabilities, Capabilities, Capability, CapabilitySource};
use craftcrew_proto::handoff::{HandoffState, SessionHandoff};
use craftcrew_proto::ipc::{ApprovalInfo, SessionSummary};
use craftcrew_proto::{AgentEvent, AgentKind};
use egui::{Align, CornerRadius, Layout, Sense, vec2};
use serde_json::{Value, json};

use crate::icons::{self, Icon};
use crate::kit::{self, Button, IconButton, Mark, Tone};
use crate::shell::Action;
use crate::state::{UiState, agent_name};
use crate::theme::{TOKENS, font};
use crate::thumbs::Thumbnails;

/// The agent whose image tool the hub's `generate_image` runs. Another agent may have an image
/// tool of its own (its row in Settings says so), but CraftCrew does not call it.
pub const GENERATOR: AgentKind = AgentKind::Codex;

/// The approval kind of one more picture than a message's limit (the hub's tool name).
pub const ACTION: &str = "generate_image";

/// The switch of Options › Images.
pub const GENERATE_LABEL: &str = "Generate images";
/// Under the switch when no agent can make a picture here.
pub const NO_GENERATOR: &str = "No image generator on this computer";
/// What the agents do instead, under the reason.
pub const WITHOUT_GENERATOR: &str = "Without one the agents draw in the apps, render HTML or SVG into a picture, or hand the prompts to you.";
/// The mark of the agent that makes the pictures, in Settings.
pub const MAKES_HERE: &str = "Makes CraftCrew's pictures";
/// The buttons of a generated picture and of the hand-off.
pub const COPY_PROMPT: &str = "Copy prompt";
pub const USE_AS_MATERIAL: &str = "Use as material";
pub const REVEAL_FOLDER: &str = "Reveal folder";
pub const CONTINUE: &str = "Continue with these takes";

/// The longest prompt shown whole on a card (characters); the rest is on hover and in the copy.
const PROMPT_SHOWN: usize = 280;
/// The widest a card of the conversation gets.
const CARD_WIDTH: f32 = 620.0;

/// Who makes pictures for this daemon, as far as the window knows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Maker {
    /// `doctor` has not answered (or the daemon is from before the capabilities).
    NotChecked,
    /// This agent's image tool; `sure`: its CLI said so (not sure: it could not be read, and the
    /// run itself will say).
    Agent { agent: AgentKind, sure: bool },
    /// Nobody, and why.
    None(String),
}

/// Who makes the pictures, from the agents' capabilities: the daemon runs [`GENERATOR`] unless its
/// row says it cannot.
pub fn maker(capabilities: Option<&Capabilities>) -> Maker {
    let Some(found) = capabilities.and_then(|c| c.agents.iter().find(|a| a.agent == GENERATOR)) else { return Maker::NotChecked };
    match found.image {
        Capability::Yes => Maker::Agent { agent: found.agent, sure: true },
        Capability::Unknown => Maker::Agent { agent: found.agent, sure: false },
        Capability::No => Maker::None(found.reason.clone().unwrap_or_else(|| format!("{} cannot make pictures.", agent_name(found.agent)))),
    }
}

/// One generated picture of a message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture<'a> {
    pub path: &'a str,
    pub prompt: &'a str,
    pub generator: AgentKind,
    pub width: u32,
    pub height: u32,
    pub n: u32,
    pub max: u32,
    pub seconds: u32,
}

impl Picture<'_> {
    /// "1254 × 1254 px · picture 2 of 8 · 23 s": what is known of it, in that order.
    pub fn facts(&self) -> String {
        let mut parts = Vec::new();
        if self.width > 0 && self.height > 0 {
            parts.push(format!("{} × {} px", self.width, self.height));
        }
        match (self.n, self.max) {
            (0, _) => {}
            (n, max) if n > max => parts.push(format!("picture {n}, past the limit of {max}")),
            (n, max) => parts.push(format!("picture {n} of {max}")),
        }
        if self.seconds > 0 {
            parts.push(format!("{} s", self.seconds));
        }
        parts.join(" · ")
    }
}

/// The pictures `events` say were generated, in their order.
pub fn generated(events: &[AgentEvent]) -> Vec<Picture<'_>> {
    events
        .iter()
        .filter_map(|e| match e {
            AgentEvent::Generated { path, prompt, generator, width, height, n, max, seconds } => {
                Some(Picture { path, prompt, generator: *generator, width: *width, height: *height, n: *n, max: *max, seconds: *seconds })
            }
            _ => None,
        })
        .collect()
}

/// `text` cut to `chars` characters at a word, with "…"; whole when it is shorter.
fn cut(text: &str, chars: usize) -> (String, bool) {
    if text.chars().count() <= chars {
        return (text.to_owned(), false);
    }
    let head: String = text.chars().take(chars).collect();
    // A word that goes on past the cut is left out whole.
    let mid_word = text.chars().nth(chars).is_some_and(|next| !next.is_whitespace());
    let head = if mid_word { head.rsplit_once(char::is_whitespace).map_or(head.as_str(), |(before, _)| before) } else { head.as_str() }.trim_end();
    (format!("{head}…"), true)
}

/// The cards of the pictures a message generated; a click on a picture opens the viewer on it,
/// with the message's other generated pictures beside it.
pub(crate) fn pictures(ui: &mut egui::Ui, state: &mut UiState, thumbs: &mut Thumbnails, events: &[AgentEvent], actions: &mut Vec<Action>) {
    let made = generated(events);
    if made.is_empty() {
        return;
    }
    let paths: Vec<&str> = made.iter().map(|p| p.path).collect();
    for (i, picture) in made.iter().enumerate() {
        if card(ui, state, thumbs, picture, actions) {
            crate::viewer::open(state, &paths, i);
        }
    }
}

/// One generated picture; `true`: it was clicked.
fn card(ui: &mut egui::Ui, state: &mut UiState, thumbs: &mut Thumbnails, p: &Picture<'_>, actions: &mut Vec<Action>) -> bool {
    let t = TOKENS;
    let mut open = false;
    kit::inset().show(ui, |ui| {
        ui.set_width((ui.available_width()).min(CARD_WIDTH));
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            open = crate::sessions_screen::shot(ui, thumbs, p.path);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    kit::badge_on(ui, Tone::Accent, Mark::Icon(Icon::Spark), format!("Generated by {}", agent_name(p.generator)), t.raised)
                        .on_hover_text(format!("Made by {}'s own image tool, on its subscription. No API key is used.", agent_name(p.generator)));
                    ui.label(kit::text(p.facts(), font::small(), t.faint));
                });
                ui.label(kit::text(kit::short_name(p.path), font::small_strong(), t.text)).on_hover_text(p.path);
                let (shown, was_cut) = cut(p.prompt, PROMPT_SHOWN);
                let prompt = ui.add(egui::Label::new(kit::text(shown, font::small(), t.muted)).wrap());
                if was_cut {
                    prompt.on_hover_text(p.prompt);
                }
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    if ui
                        .add(Button::secondary(USE_AS_MATERIAL).icon(Icon::Clip).small())
                        .on_hover_text("The picture joins the next message's material.")
                        .clicked()
                    {
                        crate::viewer::use_as_material(state, p.path);
                        state.notices.ok(format!("{} is in the next message's material.", kit::short_name(p.path)));
                    }
                    if ui
                        .add(Button::ghost(COPY_PROMPT).icon(Icon::Copy).small())
                        .on_hover_text("Copies the prompt this picture was made from.")
                        .clicked()
                    {
                        ui.ctx().copy_text(p.prompt.to_owned());
                        state.notices.ok("The prompt is copied.");
                    }
                    if ui.add(IconButton::new(Icon::Reveal, crate::platform::in_file_manager("Show"))).clicked() {
                        actions.push(Action::Reveal(p.path.to_owned()));
                    }
                });
            });
        });
    });
    open
}

/// A thin line across a popover, with room around it.
fn divider(ui: &mut egui::Ui) {
    ui.add_space(4.0);
    let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(line, CornerRadius::ZERO, TOKENS.line);
    ui.add_space(4.0);
}

/// A row of the Options popover: a name with a line on what it does, and its control on the right.
fn option_row(ui: &mut egui::Ui, label: &str, help: &str, enabled: bool, control: impl FnOnce(&mut egui::Ui)) {
    let t = TOKENS;
    ui.horizontal(|ui| {
        ui.set_height(40.0);
        ui.add_space(6.0);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            ui.label(kit::text(label, font::body_strong(), if enabled { t.text } else { t.faint }));
            ui.label(kit::text(help, font::caption_regular(), t.faint));
        });
        ui.with_layout(Layout::right_to_left(Align::Center), control);
    });
}

/// What the limit means, under its name.
pub fn limit_help(max: u32) -> String {
    match max {
        0 => "Asks before every picture".to_owned(),
        max => format!("Asks before picture {} of a message", max.saturating_add(1)),
    }
}

/// "Images" in the composer's Options: whether the agents may generate pictures for this session's
/// next messages, and how many a message makes before it asks. With no generator the switch is
/// off and says why.
pub(crate) fn options(ui: &mut egui::Ui, state: &mut UiState) {
    let t = TOKENS;
    divider(ui);
    ui.horizontal(|ui| {
        ui.add_space(6.0);
        kit::caption(ui, "Images");
    });
    let maker = maker(state.capabilities.as_ref());
    let can = !matches!(maker, Maker::None(_));
    let help = match &maker {
        Maker::Agent { agent, sure: true } => format!("Pictures from a prompt, by {}'s image tool", agent_name(*agent)),
        Maker::Agent { agent, sure: false } => format!("Pictures from a prompt, if {} can make them", agent_name(*agent)),
        Maker::NotChecked => "Pictures from a prompt, by an agent's own image tool".to_owned(),
        Maker::None(_) => NO_GENERATOR.to_owned(),
    };
    let hint = "The agents may make a picture from a prompt with the generate_image tool: it runs an agent CLI's own image tool on your \
                subscription, never an API key. Off: they work with what the apps draw and what you bring.";
    let mut on = state.prompt_generates() && can;
    let mut changed = false;
    option_row(ui, GENERATE_LABEL, &help, can, |ui| {
        changed = ui
            .add_enabled(can, |ui: &mut egui::Ui| kit::toggle(ui, &mut on, GENERATE_LABEL))
            .on_hover_text(hint)
            .on_disabled_hover_text(hint)
            .changed();
    });
    if changed {
        state.prompt.generate_images = Some(on);
        state.prompt.error = None;
    }
    if let Maker::None(why) = &maker {
        ui.horizontal(|ui| {
            ui.add_space(6.0);
            ui.add(egui::Label::new(kit::text(format!("{why} {WITHOUT_GENERATOR}"), font::caption_regular(), t.faint)).wrap());
        });
        ui.add_space(4.0);
        return;
    }
    let mut max = state.prompt_image_limit();
    let before = max;
    let counts = on;
    option_row(ui, "Limit per message", &limit_help(max), counts, |ui| {
        // A popover's style draws no frame around a number: its own, so it reads as a field.
        let field = egui::Frame::NONE
            .fill(t.bg)
            .stroke(egui::Stroke::new(1.0, t.line_strong))
            .corner_radius(CornerRadius::same(crate::theme::RADIUS))
            .inner_margin(egui::Margin::symmetric(8, 3))
            .show(ui, |ui| ui.add_enabled(counts, egui::DragValue::new(&mut max).range(0..=1000).speed(0.1)))
            .inner;
        field.on_hover_text("How many pictures one message makes before it asks you. Every picture uses your plan's allowance.");
    });
    if max != before {
        state.prompt.images_per_message = Some(max);
    }
}

/// The heading of the approval card when a message wants one more picture than its limit; `None`:
/// another kind of approval.
pub fn approval_title(a: &ApprovalInfo) -> Option<String> {
    if a.action != ACTION {
        return None;
    }
    let number = |key: &str| a.params.get(key).and_then(Value::as_u64);
    Some(match (number("n"), number("max")) {
        (Some(n), Some(max)) => format!("One more picture? It would be picture {n} of this message; the limit is {max}."),
        _ => "One more picture, past this message's limit?".to_owned(),
    })
}

/// "Images: yes" and the tone of its badge.
pub fn capability_word(found: Option<&AgentCapabilities>) -> (Tone, String) {
    match found.map(|a| (a.image, a.checked)) {
        Some((Capability::Yes, CapabilitySource::Assumed)) => (Tone::Info, "yes (not confirmed)".to_owned()),
        Some((Capability::Yes, _)) => (Tone::Success, "yes".to_owned()),
        Some((Capability::No, _)) => (Tone::Neutral, "no".to_owned()),
        Some((Capability::Unknown, _)) | None => (Tone::Warning, "unknown".to_owned()),
    }
}

/// How `kind` makes a picture, or why not, as its row says it.
pub fn capability_text(capabilities: Option<&Capabilities>, kind: AgentKind) -> String {
    let Some(all) = capabilities else { return "Not checked yet: the agent CLIs are being asked.".to_owned() };
    let Some(found) = all.agents.iter().find(|a| a.agent == kind) else { return "The daemon said nothing about this agent.".to_owned() };
    let said = match found.image {
        Capability::Yes => found.how.clone(),
        Capability::No | Capability::Unknown => found.reason.clone(),
    }
    .unwrap_or_default();
    let more = match (found.image, kind == GENERATOR) {
        (Capability::Yes, false) => format!("CraftCrew's own picture tool (generate_image) runs {} only.", agent_name(GENERATOR)),
        (Capability::Unknown, true) => "A picture is still tried with it: the run itself says what is wrong.".to_owned(),
        _ => String::new(),
    };
    let mut text = said.trim().to_owned();
    if !text.is_empty() && !text.ends_with(['.', '!', '?', ')']) {
        text.push('.');
    }
    [text, more].into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>().join(" ")
}

/// The row of `kind` in Settings › Subscriptions: whether it makes pictures and video, and how.
pub(crate) fn capability(ui: &mut egui::Ui, state: &UiState, kind: AgentKind) {
    let t = TOKENS;
    let capabilities = state.capabilities.as_ref();
    let found = capabilities.and_then(|c| c.agents.iter().find(|a| a.agent == kind));
    let (tone, word) = capability_word(found);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        kit::badge_on(ui, tone, Mark::Icon(Icon::Image), format!("Images: {word}"), t.raised);
        if matches!(maker(capabilities), Maker::Agent { agent, .. } if agent == kind) {
            kit::badge_on(ui, Tone::Accent, Mark::Icon(Icon::Spark), MAKES_HERE, t.raised)
                .on_hover_text("The generate_image tool of every agent's task runs this CLI's image tool, on its subscription.");
        }
        if let Some(found) = found {
            kit::badge_on(ui, Tone::Neutral, Mark::None, format!("Video: {}", found.video.as_str()), t.raised).on_hover_text(
                "No agent CLI makes a video on a subscription: CraftCrew writes the prompts and you make the clips in your own video tool.",
            );
        }
    });
    let text = capability_text(capabilities, kind);
    if !text.is_empty() {
        ui.add(egui::Label::new(kit::text(text, font::small(), t.muted)).wrap());
    }
}

/// `sessions.send` for "Continue with these takes": `message` as the next message of `session`,
/// with what the session's messages are sent with (the daemon keeps its agent, apps and mode).
pub fn continue_request(session: &str, message: &str) -> Value {
    json!({"id": session, "prompt": message})
}

/// What the card says under its heading.
fn handoff_help(h: &SessionHandoff) -> &'static str {
    match h.state {
        HandoffState::Waiting => {
            "CraftCrew makes no video itself. Make each clip in your own video tool from its prompt and save it into the folder, named after the \
             clip (clip01.mp4, clip01_b.mov)."
        }
        HandoffState::NewTakes => "New files are in the folder. Send them on when the takes you want are there; the missing ones can follow.",
        HandoffState::Complete => "Every clip that was asked for is in the folder and the session has seen it.",
    }
}

/// The hand-off of the open session, at the end of its conversation: the clips the user was asked
/// to make and which are there, each with "Copy prompt"; "Reveal folder"; and "Continue with these
/// takes", which sends the daemon's message about the new files as the session's next message.
pub(crate) fn handoff(
    ui: &mut egui::Ui,
    state: &mut UiState,
    summary: &SessionSummary,
    h: &SessionHandoff,
    working: bool,
    actions: &mut Vec<Action>,
) {
    let t = TOKENS;
    let (tone, icon) = match h.state {
        HandoffState::Waiting => (Tone::Warning, Icon::Clock),
        HandoffState::NewTakes => (Tone::Accent, Icon::Download),
        HandoffState::Complete => (Tone::Success, Icon::CheckCircle),
    };
    kit::card().show(ui, |ui| {
        ui.set_width((ui.available_width()).min(CARD_WIDTH));
        ui.spacing_mut().item_spacing.y = 8.0;
        ui.horizontal(|ui| {
            icons::show(ui, icon, 16.0, tone.color());
            ui.label(kit::text(&h.status, font::body_strong(), t.text));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.add(IconButton::new(Icon::Refresh, "Look in the folder again")).clicked() {
                    state.sessions.reload = true;
                }
            });
        });
        ui.add(egui::Label::new(kit::text(handoff_help(h), font::small(), t.muted)).wrap());
        for clip in &h.clips {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let there = !clip.takes.is_empty();
                icons::show(ui, if there { Icon::CheckCircle } else { Icon::Clock }, 14.0, if there { t.ok } else { t.faint });
                ui.label(kit::text(&clip.id, font::small_strong(), t.text));
                if !clip.title.is_empty() {
                    ui.label(kit::text(kit::middle_truncate(&clip.title, 36), font::small(), t.muted)).on_hover_text(&clip.title);
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let hint = match &clip.notes {
                        Some(notes) => format!("{}\n\n{notes}", clip.prompt),
                        None => clip.prompt.clone(),
                    };
                    let copy = ui.add(Button::ghost(COPY_PROMPT).icon(Icon::Copy).small()).on_hover_text(hint);
                    copy.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, format!("{COPY_PROMPT} of {}", clip.id)));
                    if copy.clicked() {
                        ui.ctx().copy_text(clip.prompt.clone());
                        state.notices.ok(format!("The prompt of {} is copied.", clip.id));
                    }
                    let takes = if there { kit::middle_truncate(&clip.takes.join(", "), 40) } else { "no take yet".to_owned() };
                    ui.label(kit::text(takes, font::small(), if there { t.muted } else { t.faint })).on_hover_text(clip.takes.join("\n"));
                });
            });
        }
        if !h.other_takes.is_empty() {
            let names = kit::middle_truncate(&h.other_takes.join(", "), 80);
            ui.add(egui::Label::new(kit::text(format!("Also in the folder, under no clip's name: {names}"), font::small(), t.faint)).wrap());
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let busy = working || state.sessions.retrying;
            let why = match (&h.continue_message, busy, h.state) {
                (_, true, _) => "The agent is working on a message; wait for it or cancel it.",
                (Some(_), false, _) => "Sends the new files on as the session's next message: the agent goes on with the clips that are there.",
                (None, false, HandoffState::NewTakes) => "The files are still being written; look again in a moment.",
                (None, false, _) => "Nothing new is in the folder yet.",
            };
            let go = if h.state == HandoffState::NewTakes { Button::primary(CONTINUE) } else { Button::secondary(CONTINUE) };
            let go = ui.add_enabled(h.continue_message.is_some() && !busy, go.icon(Icon::ArrowRight).small());
            if go.on_hover_text(why).on_disabled_hover_text(why).clicked()
                && let Some(message) = &h.continue_message
            {
                let params = continue_request(&summary.id, message);
                let permission = summary.settings.permission.unwrap_or(state.defaults.permission);
                if permission.is_dangerous() && state.defaults.confirm_dangerous {
                    state.sessions.confirm_retry = Some(params);
                    state.sessions.retry_dont_ask = false;
                } else {
                    state.sessions.retrying = true;
                    state.sessions.message = None;
                    actions.push(Action::RetrySession(params));
                }
            }
            let folder = format!("Opens {} in {}: save your clips there.", h.inbox, crate::platform::file_manager());
            if ui.add(Button::secondary(REVEAL_FOLDER).icon(Icon::Folder).small()).on_hover_text(folder).clicked() {
                actions.push(Action::OpenFolder(h.inbox.clone()));
            }
            if let Some(file) = &h.file
                && ui
                    .add(Button::ghost("Open the hand-off").icon(Icon::File).small())
                    .on_hover_text(format!("Opens {file}: every clip's prompt and settings."))
                    .clicked()
            {
                actions.push(Action::OpenFolder(file.clone()));
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(agent: AgentKind, image: Capability, checked: CapabilitySource, how: Option<&str>, reason: Option<&str>) -> AgentCapabilities {
        AgentCapabilities {
            agent,
            image,
            video: Capability::No,
            how: how.map(str::to_owned),
            reason: reason.map(str::to_owned),
            checked,
            cli_version: None,
        }
    }

    #[test]
    fn the_maker_is_codex_unless_its_row_says_no() {
        assert_eq!(maker(None), Maker::NotChecked);
        let caps = |codex: AgentCapabilities| Capabilities {
            agents: vec![
                row(AgentKind::Claude, Capability::No, CapabilitySource::Known, None, Some("Claude Code has no image tool.")),
                codex,
                row(AgentKind::Gemini, Capability::Yes, CapabilitySource::Assumed, Some("agy's generate_image tool"), None),
            ],
            render: Vec::new(),
        };
        let yes = caps(row(AgentKind::Codex, Capability::Yes, CapabilitySource::Cli, Some("image_gen, on the ChatGPT plan"), None));
        assert_eq!(maker(Some(&yes)), Maker::Agent { agent: AgentKind::Codex, sure: true });
        let unknown = caps(row(AgentKind::Codex, Capability::Unknown, CapabilitySource::Cli, None, Some("`codex features list` failed")));
        assert_eq!(maker(Some(&unknown)), Maker::Agent { agent: AgentKind::Codex, sure: false });
        // Another agent's image tool is not CraftCrew's generator.
        let no = caps(row(AgentKind::Codex, Capability::No, CapabilitySource::Known, None, Some("Codex is not installed.")));
        assert_eq!(maker(Some(&no)), Maker::None("Codex is not installed.".into()));

        // The rows: the word, how or why, and what CraftCrew itself does with it.
        let word = |c: &Capabilities, kind: AgentKind| capability_word(c.agents.iter().find(|a| a.agent == kind)).1;
        assert_eq!(
            (word(&yes, AgentKind::Claude), word(&yes, AgentKind::Codex), word(&yes, AgentKind::Gemini)),
            ("no".into(), "yes".into(), "yes (not confirmed)".into())
        );
        assert_eq!(word(&unknown, AgentKind::Codex), "unknown");
        assert_eq!(capability_word(None).1, "unknown");
        assert_eq!(capability_text(Some(&yes), AgentKind::Codex), "image_gen, on the ChatGPT plan.");
        assert_eq!(capability_text(Some(&yes), AgentKind::Claude), "Claude Code has no image tool.");
        assert_eq!(
            capability_text(Some(&yes), AgentKind::Gemini),
            "agy's generate_image tool. CraftCrew's own picture tool (generate_image) runs Codex only."
        );
        assert!(capability_text(Some(&unknown), AgentKind::Codex).ends_with("the run itself says what is wrong."));
        assert!(capability_text(None, AgentKind::Codex).starts_with("Not checked yet"));
    }

    #[test]
    fn a_picture_says_what_is_known_of_it() {
        let event = |n: u32, seconds: u32, width: u32| AgentEvent::Generated {
            path: "/s/assets/generated/hero.png".into(),
            prompt: "A red fox in snow".into(),
            generator: AgentKind::Codex,
            width,
            height: width,
            n,
            max: 8,
            seconds,
        };
        let events = [AgentEvent::Text { text: "Making the hero.".into() }, event(2, 23, 1254), event(9, 0, 0), event(0, 0, 0)];
        let made = generated(&events);
        let facts: Vec<String> = made.iter().map(Picture::facts).collect();
        assert_eq!(facts, ["1254 × 1254 px · picture 2 of 8 · 23 s", "picture 9, past the limit of 8", ""]);
        assert_eq!(
            made.first().map(|p| (p.path, p.prompt, p.generator)),
            Some(("/s/assets/generated/hero.png", "A red fox in snow", AgentKind::Codex))
        );

        // A long prompt is cut at a word; a short one is whole.
        assert_eq!(cut("A red fox in snow", 280), ("A red fox in snow".into(), false));
        assert_eq!(cut("A red fox in deep snow", 12), ("A red fox in…".into(), true));
        assert_eq!(cut("Abcdefghijklmnop", 6), ("Abcdef…".into(), true));

        assert_eq!((limit_help(0), limit_help(8)), ("Asks before every picture".into(), "Asks before picture 9 of a message".into()));
    }

    #[test]
    fn one_more_picture_than_the_limit_is_asked_in_its_own_words() {
        let ask = |action: &str, params: Value| ApprovalInfo {
            id: 1,
            task_id: "t1".into(),
            subject: craftcrew_proto::subject::Subject::tool(ACTION),
            action: action.into(),
            params,
            reason: None,
            created_at: 0,
            decision: None,
            decided_at: None,
        };
        assert_eq!(
            approval_title(&ask(ACTION, json!({"n": 9, "max": 8, "prompt": "A fox"}))).as_deref(),
            Some("One more picture? It would be picture 9 of this message; the limit is 8.")
        );
        assert_eq!(approval_title(&ask(ACTION, json!({}))).as_deref(), Some("One more picture, past this message's limit?"));
        assert_eq!(approval_title(&ask("file.close", json!({}))), None);
        assert_eq!(continue_request("s1", "Two new clips are in."), json!({"id": "s1", "prompt": "Two new clips are in."}));
    }
}

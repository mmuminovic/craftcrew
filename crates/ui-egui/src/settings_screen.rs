//! The Settings screen (the redesign's `07-settings`): everything of `config.toml` in grouped cards,
//! two columns (Subscriptions and Permissions; Agents, Limits and Notifications), then the apps,
//! the skills and the narrator; each setting's help under its label. Saved through the daemon
//! (`config.set`, `config.unset`) as soon as a choice is made or a field is left.
//!
//! - **Agents** (from `doctor`): Claude (claude.ai), Codex (ChatGPT) and Gemini (Google AI
//!   Pro/Ultra, `agy`), their versions, the subscription limit of each, how many of its tasks may
//!   run at once, and its default model and effort (`[agents.<agent>]`, from the models its CLI
//!   offers, `agents.models`; "Refresh models" asks the CLI again).
//! - **Global**: agent, way of working, permission mode (`PermissionSelect`, "Dangerously skip
//!   permissions" too), `confirm_dangerous`, `ask_before_restart_in_dangerous`, concurrency,
//!   approval timeout, release checks.
//! - **Per app**: port, the app's own mode, automation roots, channel always on, a new
//!   channel token (PhotoCraft, FilmCraft).
//! - **Skills**: the how-tos agents get in their working folder, each on or off
//!   (`skills.disabled`).
//! - **Narrator**: who speaks the agents' voice-overs (`narration.*`): Edge TTS (free) or ElevenLabs
//!   (the user's key, `tts.set_key`, shown only masked), each with its language and voice, sliders,
//!   a preview (`tts.preview`) and the characters left.

use craftcrew_proto::ipc::AgentStatus;
use craftcrew_proto::{AgentKind, CraftApp, PermissionMode, RunMode, TtsCredits, TtsProvider};
use egui::{Align, CornerRadius, Layout, Margin, Rect, RichText, Sense, Stroke, Vec2};

use crate::icons::{self, Icon};
use crate::kit::{self, Button, Mark, Tone};
use crate::model_picker::{default_effort, effort_combo, efforts_for, listed, model_combo};
use crate::permission_select::{DANGEROUS_TOOLTIP, permission_select, permission_select_sized};
use crate::shell::{Action, TtsCall};
use crate::state::{AgentJob, NarratorState, SettingsState, UiState, agent_name};
use crate::theme::{TOKENS, font, mix};
use crate::voice_picker::{Item, pick};

/// The note the subscriptions panel always shows.
pub const NO_API_KEYS: &str = "CraftCrew uses no API keys: the agents run only on your subscription (Claude Code through claude.ai, Codex through ChatGPT, Antigravity through Google AI Pro/Ultra).";

fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

/// "2 h 05 min left" until `until`.
pub fn remaining(until: i64, now: i64) -> String {
    let min = ((until - now).max(0) + 59_999) / 60_000;
    if min >= 60 { format!("{} h {:02} min left", min / 60, min % 60) } else { format!("{min} min left") }
}

/// A group of settings as a card: an icon tile, its title and a line under it, a separator, then
/// its rows.
pub(crate) fn group(ui: &mut egui::Ui, icon: Icon, title: &str, sub: &str, add: impl FnOnce(&mut egui::Ui)) {
    let t = TOKENS;
    kit::card().inner_margin(Margin::ZERO).show(ui, |ui| {
        ui.set_width(ui.available_width());
        egui::Frame::NONE.inner_margin(Margin::symmetric(20, 14)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::hover());
                ui.painter().rect_filled(rect, CornerRadius::same(8), mix(t.accent, t.panel, 0.2));
                icons::paint(ui.painter(), Rect::from_center_size(rect.center(), Vec2::splat(16.0)), icon, t.accent_text, 1.6);
                ui.add_space(4.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.label(kit::text(title, font::subheading(), t.text));
                    if !sub.is_empty() {
                        ui.add(egui::Label::new(kit::text(sub, font::small(), t.muted)).wrap());
                    }
                });
            });
        });
        let (line, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), Sense::hover());
        ui.painter().rect_filled(line, CornerRadius::ZERO, t.line);
        egui::Frame::NONE.inner_margin(Margin { left: 20, right: 20, top: 12, bottom: 16 }).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 8.0;
            add(ui);
        });
    });
    ui.add_space(16.0);
}

/// One setting: its label with its help under it on the left, `control` on the right; a thin line
/// under it unless `last`.
pub(crate) fn setting(ui: &mut egui::Ui, label: &str, help: Option<&str>, last: bool, control: impl FnOnce(&mut egui::Ui)) -> egui::Response {
    let t = TOKENS;
    let response = ui
        .horizontal(|ui| {
            ui.set_min_height(36.0);
            // The label and its help wrap within their part, so the control keeps its room.
            let width = (ui.available_width() * 0.5).max(160.0);
            let label = ui
                .allocate_ui_with_layout(egui::vec2(width, 0.0), Layout::top_down(Align::Min), |ui| {
                    ui.set_max_width(width);
                    ui.spacing_mut().item_spacing.y = 1.0;
                    let l = ui.label(kit::text(label, font::body(), t.text));
                    if let Some(help) = help {
                        ui.add(egui::Label::new(kit::text(help, font::caption_regular(), t.faint)).wrap());
                    }
                    l
                })
                .inner;
            ui.with_layout(Layout::right_to_left(Align::Center), control);
            label
        })
        .inner;
    if !last {
        let (line, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), Sense::hover());
        ui.painter().rect_filled(line, CornerRadius::ZERO, t.line);
    }
    response
}

/// The style guide's segmented control over `options` (value, label); the one picked.
fn segmented<T: Copy + PartialEq>(ui: &mut egui::Ui, options: &[(T, &str)], selected: T) -> Option<T> {
    let labels: Vec<&str> = options.iter().map(|(_, l)| *l).collect();
    let current = options.iter().position(|(v, _)| *v == selected).unwrap_or(usize::MAX);
    // Two settings may offer the same words ("Agent per app"): each its own id.
    let id = ui.next_auto_id();
    let picked = ui.push_id(id, |ui| kit::segmented(ui, &labels, current)).inner?;
    options.get(picked).map(|(v, _)| *v).filter(|v| *v != selected)
}

/// How saving `key` went, beside its field.
fn result(ui: &mut egui::Ui, s: &SettingsState, key: &str) {
    if let Some((ok, text)) = s.results.get(key) {
        ui.label(RichText::new(text).size(11.5).color(if *ok { TOKENS.ok } else { TOKENS.danger }));
    }
}

/// A whole number saved when the field is left (or a drag ends).
pub(crate) fn number(
    ui: &mut egui::Ui,
    s: &mut SettingsState,
    key: &str,
    range: std::ops::RangeInclusive<u64>,
    suffix: &str,
    actions: &mut Vec<Action>,
) {
    let saved = s.number(key).unwrap_or(*range.start());
    let mut value: u64 = s.drafts.get(key).and_then(|d| d.parse().ok()).unwrap_or(saved);
    let before = value;
    let response = ui.add(egui::DragValue::new(&mut value).range(range).suffix(suffix).speed(0.2));
    // (While typing or with the arrow keys the response need not say `changed`.)
    if value != before {
        s.drafts.insert(key.to_owned(), value.to_string());
    }
    let done = response.drag_stopped() || response.lost_focus() || (value != before && !response.dragged() && !response.has_focus());
    if done && value != saved {
        actions.push(Action::SetConfig(key.to_owned(), value.to_string()));
    }
    result(ui, s, key);
}

/// A list of folders, one per line, saved when the field is left; empty clears it.
fn folders(ui: &mut egui::Ui, s: &mut SettingsState, key: &str, hint: &str, actions: &mut Vec<Action>) {
    let saved = s.list(key).join("\n");
    let mut text = s.drafts.get(key).cloned().unwrap_or_else(|| saved.clone());
    let response = ui.add(egui::TextEdit::multiline(&mut text).hint_text(hint).desired_rows(1).desired_width(420.0).font(egui::TextStyle::Monospace));
    if response.changed() {
        s.drafts.insert(key.to_owned(), text.clone());
    }
    if response.lost_focus() && text != saved {
        let list: Vec<&str> = text.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
        if list.is_empty() {
            actions.push(Action::UnsetConfig(key.to_owned()));
        } else {
            actions.push(Action::SetConfig(key.to_owned(), serde_json::json!(list).to_string()));
        }
    }
    result(ui, s, key);
}

pub fn show(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    ui.label(kit::text("Settings", font::title(), t.text));
    if let Some(path) = state.settings.path.clone() {
        ui.horizontal(|ui| {
            ui.label(kit::text("Saved in", font::body(), t.muted));
            if kit::path_chip(ui, kit::short_name(&path), &path).is_some() {
                actions.push(Action::Reveal(path.clone()));
            }
        });
    }
    ui.add_space(16.0);
    if state.settings.config.is_none() {
        ui.label(kit::text("Loading settings…", font::body(), t.muted));
        return;
    }
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        let width = ui.available_width();
        if width >= 900.0 {
            // Two columns of exactly half the width each.
            let column = (width - 16.0) / 2.0;
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 16.0;
                ui.allocate_ui_with_layout(egui::vec2(column, 0.0), Layout::top_down(Align::Min), |ui| {
                    ui.set_width(column);
                    ui.spacing_mut().item_spacing.y = 0.0;
                    subscriptions(ui, state, actions);
                    permissions(ui, state, actions);
                });
                ui.allocate_ui_with_layout(egui::vec2(column, 0.0), Layout::top_down(Align::Min), |ui| {
                    ui.set_width(column);
                    ui.spacing_mut().item_spacing.y = 0.0;
                    agents_group(ui, state, actions);
                    limits(ui, state, actions);
                    notifications(ui, state, actions);
                });
            });
        } else {
            subscriptions(ui, state, actions);
            permissions(ui, state, actions);
            agents_group(ui, state, actions);
            limits(ui, state, actions);
            notifications(ui, state, actions);
        }
        per_app(ui, state, actions);
        skills(ui, state, actions);
        narrator(ui, state, actions);
        // Settings › Media tools (the dependency registry's rows and installs): the ffmpeg-deps
        // area's module. Health below says in one line how those tools stand and points here.
        crate::media_tools_view::show(ui, state, actions);
        crate::health::card(ui, state, actions);
        ui.label(kit::text(
            "Changes are saved to config.toml right away: a choice as soon as you make it, fields when you leave them.",
            font::small(),
            t.faint,
        ));
        ui.add_space(16.0);
    });
}

/// The skills, each on or off, and the user's own skill libraries (`skills_view`).
fn skills(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let sub = "How-tos an agent is given for the messages they fit; add your own in ~/.craftcrew/skills/<name>/SKILL.md";
    crate::skills_view::settings(ui, state, actions, |ui, body| group(ui, Icon::Book, "Skills", sub, |ui| body(ui)), &result);
}

/// Where an ElevenLabs key is made.
pub const ELEVENLABS_KEYS: &str = "https://elevenlabs.io/app/settings/api-keys";
/// The note under Edge TTS.
pub const EDGE_NOTE: &str = "Free, through Microsoft Edge's read-aloud service; it is not an official API and may stop working.";

/// `12 345`.
pub fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(' ');
        }
        out.push(c);
    }
    out
}

/// "Characters: 12 345 of 100 000 left · resets in 6 d".
pub fn credits_text(c: &TtsCredits, now: i64) -> String {
    let mut text = format!("Characters: {} of {} left", grouped(c.limit.saturating_sub(c.used)), grouped(c.limit));
    if let Some(at) = c.resets_at_ms {
        let days = (at - now).max(0) / 86_400_000;
        let when = if days >= 1 { format!("{days} d") } else { remaining(at, now).trim_end_matches(" left").to_owned() };
        text.push_str(&format!(" · resets in {when}"));
    }
    text
}

/// `+10%` → 10, `-5Hz` → -5.
fn signed(text: Option<&str>, unit: &str) -> Option<f64> {
    text?.trim().strip_suffix(unit)?.trim_start_matches('+').parse::<i32>().ok().map(f64::from)
}

/// A slider saved when the drag ends (or the typed value is left); `to_config` is what goes to
/// `config.set`.
#[allow(clippy::too_many_arguments)]
fn slider(
    ui: &mut egui::Ui,
    s: &mut SettingsState,
    key: &str,
    saved: f64,
    range: std::ops::RangeInclusive<f64>,
    step: f64,
    decimals: usize,
    suffix: &str,
    to_config: impl Fn(f64) -> String,
    actions: &mut Vec<Action>,
) {
    let mut value: f64 = s.drafts.get(key).and_then(|d| d.parse().ok()).unwrap_or(saved);
    let before = value;
    let response = ui.add(egui::Slider::new(&mut value, range).step_by(step).fixed_decimals(decimals).suffix(suffix));
    if value != before {
        s.drafts.insert(key.to_owned(), value.to_string());
    }
    let done = response.drag_stopped() || response.lost_focus() || (value != before && !response.dragged() && !response.has_focus());
    if done && (value - saved).abs() > 1e-9 {
        actions.push(Action::SetConfig(key.to_owned(), to_config(value)));
    }
    result(ui, s, key);
}

/// How the last request of `part` went.
fn message(ui: &mut egui::Ui, n: &NarratorState, part: &str) {
    if let Some((ok, text)) = n.messages.get(part) {
        ui.label(RichText::new(text).size(11.5).color(if *ok { TOKENS.muted } else { TOKENS.danger }));
    }
}

fn subheading(ui: &mut egui::Ui, text: &str) {
    ui.add_space(12.0);
    ui.label(kit::text(text, font::subheading(), TOKENS.text));
}

/// Preview and Stop, and how the preview went.
fn preview_row(
    ui: &mut egui::Ui,
    n: &NarratorState,
    provider: TtsProvider,
    voice: &str,
    language: Option<String>,
    hover: &str,
    actions: &mut Vec<Action>,
) {
    ui.horizontal(|ui| {
        let text = n.samples.get(&provider).map(|t| t.trim().to_owned()).filter(|t| !t.is_empty());
        let preview = ui
            .add_enabled(!voice.is_empty(), Button::secondary("Preview").icon(Icon::Play).small())
            .on_hover_text(hover)
            .on_disabled_hover_text("Choose a voice first.");
        if preview.clicked() {
            actions.push(Action::Tts(TtsCall::Preview { provider, voice: voice.to_owned(), language, text }));
        }
        if ui.add(Button::ghost("Stop").icon(Icon::Stop).small()).clicked() {
            actions.push(Action::Tts(TtsCall::StopPreview));
        }
        if n.preview_provider.is_none_or(|p| p == provider) {
            message(ui, n, "preview");
        }
    });
}

/// The Narrator section: the default provider, then Edge TTS and ElevenLabs.
fn narrator(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let s = &mut state.settings;
    group(
        ui,
        Icon::Bell,
        "Narrator",
        "CraftCrew speaks the voice-overs agents write (narrate) and saves them as WAV with subtitles in the task's folder",
        |ui| {
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let refresh = ui.add(Button::ghost("Refresh voices").icon(Icon::Refresh).small());
                    if refresh.on_hover_text("Ask both services for their voices again (they are kept a day).").clicked() {
                        s.narrator.dirty = Some(true);
                    }
                });
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label("Default narrator");
                ui.add_space(12.0);
                let provider: TtsProvider = s.text("narration.provider").and_then(|v| v.parse().ok()).unwrap_or_default();
                let options = [(TtsProvider::Edge, "Edge TTS (free)"), (TtsProvider::ElevenLabs, "ElevenLabs")];
                if let Some(p) = segmented(ui, &options, provider) {
                    actions.push(Action::SetConfig("narration.provider".into(), p.as_str().into()));
                }
                result(ui, s, "narration.provider");
            });
            message(ui, &s.narrator, "status");
            edge(ui, s, actions);
            elevenlabs(ui, s, actions);
        },
    );
}

fn edge(ui: &mut egui::Ui, s: &mut SettingsState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    subheading(ui, "Edge TTS");
    ui.label(RichText::new(EDGE_NOTE).size(12.0).color(t.muted));
    if let Some(problem) = s.narrator.status.as_ref().and_then(|st| st.edge.problem.clone()) {
        ui.label(RichText::new(format!("Last time: {problem}")).size(11.5).color(t.warn));
    }
    let language = s.text("narration.edge.language").unwrap_or_default().to_owned();
    let voice = s.text("narration.edge.voice").unwrap_or_default().to_owned();
    egui::Grid::new("settings-narrator-edge").num_columns(2).spacing([24.0, 10.0]).show(ui, |ui| {
        ui.label("Language");
        ui.horizontal(|ui| {
            let n = &mut s.narrator;
            let items: Vec<Item> = n
                .languages
                .get(&TtsProvider::Edge)
                .map(|list| list.iter().map(|l| Item { value: l.code.clone(), label: format!("{} · {}", l.name, l.code), hover: None }).collect())
                .unwrap_or_default();
            if let Some(code) = pick(ui, &mut n.filters, "edge-language", &language, &items) {
                actions.push(Action::SetConfig("narration.edge.language".into(), code.clone()));
                // A voice of the new language, unless the one chosen speaks it.
                if !voice.to_ascii_lowercase().starts_with(&code.to_ascii_lowercase())
                    && let Some(first) = n.voices_for(TtsProvider::Edge, Some(&code)).first()
                {
                    actions.push(Action::SetConfig("narration.edge.voice".into(), first.id.clone()));
                }
            }
            result(ui, s, "narration.edge.language");
        });
        ui.end_row();

        ui.label("Voice");
        ui.horizontal(|ui| {
            let n = &mut s.narrator;
            let items: Vec<Item> = n
                .voices_for(TtsProvider::Edge, Some(&language))
                .into_iter()
                .map(|v| Item {
                    value: v.id.clone(),
                    label: match &v.gender {
                        Some(g) => format!("{} · {}", v.name, g.to_lowercase()),
                        None => v.name.clone(),
                    },
                    hover: Some(format!("{}{}", v.id, v.description.as_deref().map(|d| format!(" — {d}")).unwrap_or_default())),
                })
                .collect();
            if let Some(id) = pick(ui, &mut n.filters, "edge-voice", &voice, &items) {
                actions.push(Action::SetConfig("narration.edge.voice".into(), id));
            }
            result(ui, s, "narration.edge.voice");
        });
        ui.end_row();

        ui.label("Rate");
        ui.horizontal(|ui| {
            let saved = signed(s.text("narration.edge.rate"), "%").unwrap_or(0.0);
            slider(ui, s, "narration.edge.rate", saved, -50.0..=100.0, 5.0, 0, " %", |v| format!("{:+}%", v.round() as i64), actions);
        });
        ui.end_row();

        ui.label("Pitch");
        ui.horizontal(|ui| {
            let saved = signed(s.text("narration.edge.pitch"), "Hz").unwrap_or(0.0);
            slider(ui, s, "narration.edge.pitch", saved, -20.0..=20.0, 1.0, 0, " Hz", |v| format!("{:+}Hz", v.round() as i64), actions);
        });
        ui.end_row();

        ui.label("Sample text");
        let sample = s.narrator.samples.entry(TtsProvider::Edge).or_default();
        ui.add(egui::TextEdit::singleline(sample).hint_text("Hello, I will be the narrator of your video.").desired_width(420.0));
        ui.end_row();

        ui.label("");
        let language = Some(language.clone()).filter(|l| !l.is_empty());
        preview_row(ui, &s.narrator, TtsProvider::Edge, &voice, language, "Hear the voice with the sample text (or a short sentence).", actions);
        ui.end_row();
    });
    message(ui, &s.narrator, "edge");
}

fn elevenlabs(ui: &mut egui::Ui, s: &mut SettingsState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    ui.add_space(10.0);
    ui.horizontal(|ui| {
        ui.label(kit::text("ElevenLabs", font::subheading(), t.text));
        ui.add_space(8.0);
        if ui.link("Get a key").on_hover_text(ELEVENLABS_KEYS).clicked() {
            actions.push(Action::OpenLink(ELEVENLABS_KEYS.into()));
        }
    });
    ui.label(
        RichText::new(format!(
            "Paid, with your ElevenLabs plan's characters. The key stays on {} (~/.craftcrew/tokens); agents never see it.",
            crate::platform::this_computer()
        ))
        .size(12.0)
        .color(t.muted),
    );
    let status = s.narrator.status.clone();
    let key = status.as_ref().filter(|st| st.elevenlabs.key_set).and_then(|st| st.elevenlabs.key_masked.clone());
    match &key {
        None => {
            ui.horizontal(|ui| {
                ui.label("API key");
                ui.add_space(12.0);
                let n = &mut s.narrator;
                let field = ui.add(egui::TextEdit::singleline(&mut n.key_input).password(true).hint_text("sk_…").desired_width(320.0));
                let enter = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                let save = ui
                    .add_enabled(!n.key_input.trim().is_empty(), Button::primary("Save key").small())
                    .on_hover_text("ElevenLabs is asked first: a key it refuses is not saved.");
                if (save.clicked() || enter) && !n.key_input.trim().is_empty() {
                    // The key leaves memory as soon as it is sent.
                    let typed = std::mem::take(&mut n.key_input);
                    actions.push(Action::Tts(TtsCall::SetKey(typed.trim().to_owned())));
                }
            });
            message(ui, &s.narrator, "key");
            return;
        }
        Some(masked) => {
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("Key {masked}")).monospace());
                let n = &mut s.narrator;
                if n.confirm_remove {
                    ui.label(RichText::new(format!("Remove the key from {}?", crate::platform::this_computer())).color(t.warn));
                    if ui.add(Button::danger("Remove key").icon(Icon::Trash).small()).clicked() {
                        n.confirm_remove = false;
                        actions.push(Action::Tts(TtsCall::ClearKey));
                    }
                    if ui.add(Button::ghost("Cancel").small()).clicked() {
                        n.confirm_remove = false;
                    }
                } else if ui.add(Button::secondary("Remove").small()).clicked() {
                    n.confirm_remove = true;
                }
            });
            message(ui, &s.narrator, "key");
        }
    }
    if let Some(st) = &status {
        if let Some(credits) = &st.elevenlabs.credits {
            ui.label(RichText::new(credits_text(credits, now_ms())).size(12.0));
        }
        if let Some(problem) = &st.elevenlabs.problem {
            ui.label(RichText::new(problem).size(11.5).color(t.danger));
        }
    }
    let language = s.text("narration.elevenlabs.language").unwrap_or_default().to_owned();
    let voice = s.text("narration.elevenlabs.voice").unwrap_or_default().to_owned();
    let model = s.text("narration.elevenlabs.model").unwrap_or_default().to_owned();
    egui::Grid::new("settings-narrator-elevenlabs").num_columns(2).spacing([24.0, 10.0]).show(ui, |ui| {
        ui.label("Model");
        ui.horizontal(|ui| {
            let n = &mut s.narrator;
            let items: Vec<Item> = n
                .models
                .iter()
                .map(|m| Item { value: m.id.clone(), label: m.name.clone(), hover: Some(format!("{} · {} languages", m.id, m.languages.len())) })
                .collect();
            if let Some(id) = pick(ui, &mut n.filters, "elevenlabs-model", &model, &items) {
                actions.push(Action::SetConfig("narration.elevenlabs.model".into(), id));
            }
            result(ui, s, "narration.elevenlabs.model");
        });
        ui.end_row();

        ui.label("Language");
        ui.horizontal(|ui| {
            let n = &mut s.narrator;
            let mut items = vec![Item { value: String::new(), label: "Detect automatically".into(), hover: None }];
            items.extend(n.languages.get(&TtsProvider::ElevenLabs).into_iter().flatten().map(|l| Item {
                value: l.code.clone(),
                label: format!("{} · {}", l.name, l.code),
                hover: None,
            }));
            if let Some(code) = pick(ui, &mut n.filters, "elevenlabs-language", &language, &items) {
                actions.push(Action::SetConfig("narration.elevenlabs.language".into(), code));
            }
            result(ui, s, "narration.elevenlabs.language");
        });
        ui.end_row();

        ui.label("Voice");
        ui.horizontal(|ui| {
            let n = &mut s.narrator;
            let voices: Vec<(String, String, Item)> = n
                .voices_for(TtsProvider::ElevenLabs, Some(&language))
                .into_iter()
                .map(|v| {
                    let mut label = v.name.clone();
                    if let Some(g) = &v.gender {
                        label.push_str(&format!(" · {}", g.to_lowercase()));
                    }
                    if let Some(d) = &v.description {
                        label.push_str(&format!(" — {d}"));
                    }
                    (v.id.clone(), v.name.clone(), Item { value: v.id.clone(), label, hover: Some(v.id.clone()) })
                })
                .collect();
            let items: Vec<Item> =
                voices.iter().map(|(_, _, i)| Item { value: i.value.clone(), label: i.label.clone(), hover: i.hover.clone() }).collect();
            if let Some(id) = pick(ui, &mut n.filters, "elevenlabs-voice", &voice, &items) {
                // The id for the requests, the name for people.
                let name = voices.iter().find(|(v, _, _)| *v == id).map(|(_, name, _)| name.clone()).unwrap_or_default();
                actions.push(Action::SetConfig("narration.elevenlabs.voice".into(), id));
                actions.push(Action::SetConfig("narration.elevenlabs.voice_name".into(), name));
            }
            if voice.is_empty() && !items.is_empty() {
                ui.label(RichText::new("Choose a voice to preview and narrate.").size(11.5).color(TOKENS.muted));
            }
            result(ui, s, "narration.elevenlabs.voice");
        });
        ui.end_row();

        for (label, key, range, saved_default) in [
            ("Speed", "narration.elevenlabs.speed", 0.7..=1.2, 1.0),
            ("Stability", "narration.elevenlabs.stability", 0.0..=1.0, 0.5),
            ("Similarity", "narration.elevenlabs.similarity", 0.0..=1.0, 0.75),
        ] {
            ui.label(label);
            ui.horizontal(|ui| {
                let saved = s.value(key).as_f64().unwrap_or(saved_default);
                slider(ui, s, key, saved, range, 0.05, 2, "", |v| format!("{v:.2}"), actions);
            });
            ui.end_row();
        }

        ui.label("Sample text");
        let sample = s.narrator.samples.entry(TtsProvider::ElevenLabs).or_default();
        ui.add(egui::TextEdit::singleline(sample).hint_text("Empty: the voice's own sample, no characters spent").desired_width(420.0));
        ui.end_row();

        ui.label("");
        let language = Some(language.clone()).filter(|l| !l.is_empty());
        let hover = "Without a sample text: the voice's own sample, which spends no characters. With one: it is spoken, which spends characters.";
        preview_row(ui, &s.narrator, TtsProvider::ElevenLabs, &voice, language, hover, actions);
        ui.end_row();
    });
    message(ui, &s.narrator, "elevenlabs");
}

fn subscriptions(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let agents = state.agents.clone();
    // The CLIs doctor did not find, and that are not being installed now.
    let missing: Vec<AgentKind> = AgentKind::ALL
        .iter()
        .copied()
        .filter(|k| agents.iter().any(|a| a.agent == *k && a.path.is_none()))
        .filter(|k| state.agent_jobs.get(k) != Some(&AgentJob::Installing))
        .collect();
    group(ui, Icon::Lock, "Subscriptions", NO_API_KEYS, |ui| {
        ui.spacing_mut().item_spacing.y = 10.0;
        if missing.len() > 1 {
            ui.horizontal(|ui| {
                let names: Vec<&str> = missing.iter().map(|k| agent_name(*k)).collect();
                let all = Button::primary(format!("Install all missing ({})", missing.len())).icon(Icon::Download);
                if ui
                    .add(all)
                    .on_hover_text(format!("{}: each with its maker's installer, one after the other, then on PATH", names.join(", ")))
                    .clicked()
                {
                    actions.push(Action::InstallAgents(missing.clone()));
                }
            });
        }
        for kind in AgentKind::ALL {
            let status = agents.iter().find(|a| a.agent == *kind);
            kit::inset().inner_margin(Margin::same(14)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 6.0;
                agent_row(ui, &mut state.settings, *kind, status, actions);
                // The CLI against the versions CraftCrew was tested with: said only when it is
                // outside them, refuses an argument or warned about one.
                if let Some(check) = state.cli_checks.iter().find(|c| c.agent == *kind) {
                    let color = if check.broken() { TOKENS.danger } else { TOKENS.warn_text };
                    for warning in check.warnings() {
                        ui.add(egui::Label::new(kit::text(warning, font::small(), color)).wrap());
                    }
                }
                // What it can make from a prompt (the capabilities of the `doctor` report).
                crate::generation_view::capability(ui, state, *kind);
                agent_setup(ui, state.agent_jobs.get(kind), *kind, status, actions);
                // A CLI known to be missing has no models to choose from yet.
                if !status.is_some_and(|a| a.path.is_none()) {
                    agent_defaults(ui, state, *kind, actions);
                }
            });
        }
    });
}

/// Where each agent's installer comes from, for the button's hover.
fn installer_hint(kind: AgentKind) -> String {
    let (script, cli) = match kind {
        AgentKind::Claude => (if cfg!(windows) { "claude.ai/install.ps1" } else { "claude.ai/install.sh" }, "claude"),
        AgentKind::Codex => (if cfg!(windows) { "chatgpt.com/codex/install.ps1" } else { "chatgpt.com/codex/install.sh" }, "codex"),
        AgentKind::Gemini => (if cfg!(windows) { "antigravity.google/cli/install.ps1" } else { "antigravity.google/cli/install.sh" }, "agy"),
    };
    let path = if cfg!(windows) { "your user Path" } else { "your shell profile" };
    format!("Runs the official installer ({script}), then adds its folder to {path} when needed, so `{cli}` works in a new terminal.")
}

/// Install the CLI, sign it in, check again; what the last of these did.
fn agent_setup(ui: &mut egui::Ui, job: Option<&AgentJob>, kind: AgentKind, status: Option<&AgentStatus>, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let name = agent_name(kind);
    let Some(status) = status else { return };
    let installing = job == Some(&AgentJob::Installing);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        if installing {
            ui.add(egui::Spinner::new().size(14.0));
            ui.label(kit::text(format!("Installing {name}… the official installer is downloading it"), font::small(), t.muted));
        } else if status.path.is_none() {
            let install = Button::primary(format!("Install {name}")).icon(Icon::Download).small();
            if ui.add(install).on_hover_text(installer_hint(kind)).clicked() {
                actions.push(Action::InstallAgents(vec![kind]));
            }
        } else if !status.ok() {
            let sign_in = Button::primary("Sign in").icon(Icon::Reveal).small();
            let how = match kind {
                AgentKind::Claude => "Opens a terminal with `claude auth login`: choose your Claude.ai account (Pro/Max).",
                AgentKind::Codex => "Opens a terminal with `codex login`: choose Sign in with ChatGPT.",
                AgentKind::Gemini => "Opens a terminal with `agy`: sign in with your Google AI Pro/Ultra account.",
            };
            if ui.add(sign_in).on_hover_text(how).clicked() {
                actions.push(Action::SignInAgent(kind));
            }
        }
        if !installing && status.path.is_some() {
            let again = Button::ghost("Check again").icon(Icon::Refresh).small();
            if ui.add(again).on_hover_text("Ask each CLI again how it is signed in").clicked() {
                actions.push(Action::RecheckAgents);
            }
        }
    });
    match job {
        Some(AgentJob::Installed(done)) => {
            let version = done.status.version.as_deref().map(|v| format!(" {v}")).unwrap_or_default();
            let what = if done.installed { format!("{name}{version} is installed.") } else { format!("{name}{version} was installed already.") };
            let path = match &done.path_change {
                Some(change) => format!(" {}: open a new terminal to use it.", capitalized(change)),
                None => " A new terminal finds it.".to_owned(),
            };
            ui.add(egui::Label::new(kit::text(format!("{what}{path}"), font::small(), t.ok)).wrap());
        }
        Some(AgentJob::SigningIn(si)) if si.opened => {
            ui.add(
                egui::Label::new(kit::text("A terminal is open: sign in there with your subscription, then Check again.", font::small(), t.muted))
                    .wrap(),
            );
        }
        Some(AgentJob::SigningIn(si)) => {
            ui.label(kit::text("No terminal could be opened. Run this in one, then Check again:", font::small(), t.warn));
            ui.add(egui::Label::new(kit::text(&si.command, font::mono(), t.text)).selectable(true).wrap());
        }
        Some(AgentJob::Failed(e)) => {
            ui.add(egui::Label::new(kit::text(e, font::small(), t.danger)).selectable(true).wrap());
        }
        Some(AgentJob::Installing) | None => {}
    }
}

/// `text` with its first letter in capitals.
fn capitalized(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |c| c.to_uppercase().chain(chars).collect())
}

/// An agent's default model and effort (`[agents.<agent>]`; "CLI default": empty) and "Refresh
/// models" (`agents.models {refresh}`), with the catalog's state.
fn agent_defaults(ui: &mut egui::Ui, state: &mut UiState, kind: AgentKind, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let current = state.agent_defaults.get(&kind).cloned().unwrap_or_default();
    let (model_key, effort_key) = (format!("agents.{kind}.model"), format!("agents.{kind}.effort"));
    let catalog = state.catalog(kind).cloned();
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        ui.label(kit::text("Default model", font::small(), TOKENS.muted));
        let model = Some(current.model.as_str()).filter(|m| !m.is_empty());
        let picked = model_combo(ui, &format!("settings-model-{kind}"), kind, state.catalogs.get(&kind), model, "CLI default", 200.0);
        if picked.opened {
            state.want_models(kind, false, actions);
        }
        let mut chosen = picked.value;
        if picked.other {
            state.settings.drafts.insert(model_key.clone(), current.model.clone());
        }
        // A full model name (Claude), saved when the field is left.
        if kind == AgentKind::Claude && (state.settings.drafts.contains_key(&model_key) || model.is_some_and(|m| !listed(catalog.as_ref(), m))) {
            let draft = state.settings.drafts.entry(model_key.clone()).or_insert_with(|| current.model.clone());
            let response = ui.add(egui::TextEdit::singleline(draft).hint_text("full model name").desired_width(200.0));
            if response.lost_focus() {
                let text = draft.trim().to_owned();
                if text != current.model {
                    chosen = Some(Some(text).filter(|t| !t.is_empty()));
                }
            }
        }
        if let Some(model) = chosen {
            let value = model.unwrap_or_default();
            let entry = state.agent_defaults.entry(kind).or_default();
            entry.model.clone_from(&value);
            // An effort the new model does not take goes back to the CLI's.
            let keeps = catalog
                .as_ref()
                .and_then(|c| efforts_for(c, Some(value.as_str()).filter(|v| !v.is_empty())))
                .is_some_and(|e| e.contains(&entry.effort));
            if !entry.effort.is_empty() && !keeps {
                entry.effort.clear();
                actions.push(Action::SetConfig(effort_key.clone(), String::new()));
            }
            actions.push(Action::SetConfig(model_key.clone(), value));
        }
        result(ui, &state.settings, &model_key);
    });
    let current = state.agent_defaults.get(&kind).cloned().unwrap_or_default();
    let model = Some(current.model.as_str()).filter(|m| !m.is_empty());
    let efforts = match &catalog {
        Some(c) => efforts_for(c, model),
        None => Some(Vec::new()),
    };
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        match efforts {
            None => {
                ui.label(RichText::new("The model has its effort in its name.").size(12.0).color(t.muted));
            }
            Some(efforts) => {
                ui.label(kit::text("Default effort", font::small(), t.muted));
                let cli = catalog.as_ref().and_then(|c| default_effort(c, model));
                let effort = Some(current.effort.as_str()).filter(|e| !e.is_empty());
                let picked =
                    effort_combo(ui, &format!("settings-effort-{kind}"), &efforts, cli.as_deref(), effort, "CLI default", 200.0, catalog.is_some());
                if picked.opened {
                    state.want_models(kind, false, actions);
                }
                if let Some(effort) = picked.value {
                    let value = effort.unwrap_or_default();
                    state.agent_defaults.entry(kind).or_default().effort.clone_from(&value);
                    actions.push(Action::SetConfig(effort_key.clone(), value));
                }
                result(ui, &state.settings, &effort_key);
            }
        }
        let loading = state.catalogs.get(&kind) == Some(&crate::state::Catalog::Loading);
        let refresh = Button::ghost(if loading { "Reading models…" } else { "Refresh models" }).icon(Icon::Refresh).small();
        if ui.add_enabled(!loading, refresh).on_hover_text("Ask the CLI again which models and efforts it offers").clicked() {
            state.want_models(kind, true, actions);
        }
        match state.catalogs.get(&kind) {
            Some(crate::state::Catalog::Loaded(c)) => {
                let how = match (&c.error, c.cli_version.as_deref()) {
                    (Some(e), _) => e.clone(),
                    (None, Some(v)) => format!("{} models from the CLI ({v})", c.models.len()),
                    (None, None) => format!("{} models", c.models.len()),
                };
                // Whole, on the next line when it does not fit after the button.
                let color = if c.error.is_some() { t.warn } else { t.muted };
                ui.add(egui::Label::new(kit::text(how, font::small(), color)).wrap_mode(egui::TextWrapMode::Extend));
            }
            Some(crate::state::Catalog::Failed(e)) => {
                ui.label(RichText::new(e).size(11.5).color(t.danger));
            }
            _ => {}
        }
    });
}

/// An agent's icon in its subscription box.
fn agent_icon(kind: AgentKind) -> Icon {
    match kind {
        AgentKind::Claude => Icon::Spark,
        AgentKind::Codex => Icon::Terminal,
        AgentKind::Gemini => Icon::Wand,
    }
}

fn agent_row(ui: &mut egui::Ui, s: &mut SettingsState, kind: AgentKind, status: Option<&AgentStatus>, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let name = agent_name(kind);
    let login = match kind {
        AgentKind::Claude => "claude.ai",
        AgentKind::Codex => "ChatGPT",
        AgentKind::Gemini => "Google AI Pro/Ultra",
    };
    let limited = s.limits.iter().find(|(a, _)| *a == kind).and_then(|(_, until)| *until).filter(|u| *u > now_ms());
    ui.horizontal(|ui| {
        let color = match kind {
            AgentKind::Claude => t.claude,
            AgentKind::Codex => t.codex,
            AgentKind::Gemini => t.gemini,
        };
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
        ui.painter().rect_filled(rect, CornerRadius::same(7), mix(color, t.raised, 0.18));
        icons::paint(ui.painter(), Rect::from_center_size(rect.center(), Vec2::splat(16.0)), agent_icon(kind), color, 1.6);
        ui.label(kit::text(name, font::subheading(), t.text));
        match status {
            None => {
                kit::badge(ui, Tone::Neutral, Mark::Dot, "Checking…");
            }
            Some(a) if a.ok() => {
                kit::badge_on(ui, Tone::Success, Mark::Dot, "Connected", t.raised);
            }
            Some(a) if a.absent_extra() => {
                kit::badge_on(ui, Tone::Neutral, Mark::Dot, "Not installed", t.raised);
            }
            Some(_) => {
                kit::badge_on(ui, Tone::Danger, Mark::Dot, "Not signed in", t.raised);
            }
        }
    });
    // The plan's limit on a line of its own: its message can be long.
    match limited {
        Some(until) => {
            ui.add(
                egui::Label::new(kit::text(
                    format!("Plan limit reached: tasks are waiting ({})", remaining(until, now_ms())),
                    font::small_strong(),
                    t.warn,
                ))
                .wrap(),
            );
        }
        None => {
            ui.label(kit::text("Plan limit not reached", font::small_strong(), t.ok));
        }
    }
    match status {
        None => {}
        Some(a) if a.ok() => {
            let plan = a.subscription_type.as_deref().map(|p| format!(" ({p})")).unwrap_or_default();
            ui.label(kit::text(format!("subscription through {}{plan}", a.auth_method.as_deref().unwrap_or(login)), font::small(), t.muted));
        }
        // An optional agent that is not installed: nothing is wrong (how to add it is below).
        Some(a) if a.absent_extra() => {
            ui.label(kit::text("not installed (optional)", font::small(), t.muted));
            ui.add(egui::Label::new(kit::text(a.problem.clone().unwrap_or_default(), font::small(), t.faint)).wrap());
        }
        Some(a) => {
            ui.add(
                egui::Label::new(kit::text(a.problem.clone().unwrap_or_else(|| format!("not logged in through {login}")), font::small(), t.danger))
                    .wrap(),
            );
        }
    }
    ui.horizontal(|ui| {
        if let Some(a) = status {
            let version = [a.version.as_deref(), a.path.as_deref()].into_iter().flatten().collect::<Vec<_>>().join(" · ");
            let text = if version.is_empty() { "CLI not found".to_owned() } else { version };
            egui::Frame::NONE
                .fill(t.panel)
                .stroke(Stroke::new(1.0, t.line))
                .corner_radius(CornerRadius::same(6))
                .inner_margin(Margin::symmetric(8, 3))
                .show(ui, |ui| {
                    ui.label(kit::text(text, font::mono(), t.muted));
                });
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            number(ui, s, &format!("concurrency.{}", kind.as_str()), 1..=16, "", actions);
            ui.label(kit::text("Most tasks at once", font::small(), t.muted));
        });
    });
}

/// The permission mode, what dangerous mode hands the agents (its one full explanation), the
/// question before a dangerous run, the approval timeout.
fn permissions(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let s = &mut state.settings;
    group(ui, Icon::Shield, "Permissions", "What agents may do without asking", |ui| {
        let mut mode: PermissionMode = s.text("default_permission").and_then(|v| v.parse().ok()).unwrap_or(PermissionMode::Standard);
        setting(ui, "Permission mode", Some("New work runs in it; each app can have its own below"), mode.is_dangerous(), |ui| {
            result(ui, s, "default_permission");
            if permission_select_sized(ui, "settings-global", &mut mode, Some(290.0)).changed() {
                actions.push(Action::SetConfig("default_permission".into(), mode.as_str().into()));
            }
        });
        if mode.is_dangerous() {
            egui::Frame::NONE
                .fill(mix(t.danger, t.panel, 0.1))
                .stroke(Stroke::new(1.0, mix(t.danger, t.bg, 0.45)))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(Margin::same(14))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal_top(|ui| {
                        icons::show(ui, Icon::Alert, 18.0, t.danger);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 4.0;
                            ui.label(kit::text("Agents do everything without asking", font::body_strong(), mix(t.danger, egui::Color32::WHITE, 0.45)));
                            ui.add(
                                egui::Label::new(kit::text(
                                    "Claude runs with --dangerously-skip-permissions, Codex with --dangerously-bypass-approvals-and-sandbox. Every task is logged in Audit.",
                                    font::small(),
                                    t.muted,
                                ))
                                .wrap(),
                            )
                            .on_hover_text(DANGEROUS_TOOLTIP);
                        });
                    });
                });
            ui.add_space(4.0);
        }
        setting(ui, "Confirm dangerous runs", Some("Ask before sending in Skip permissions mode"), false, |ui| {
            let mut on = s.flag("confirm_dangerous").unwrap_or(true);
            if kit::toggle(ui, &mut on, "Ask before sending in \"Dangerously skip permissions\" mode").changed() {
                actions.push(Action::SetConfig("confirm_dangerous".into(), on.to_string()));
            }
            result(ui, s, "confirm_dangerous");
        });
        // An app the user opened themselves has no control channel; a task in Dangerous mode
        // restarts it with one without asking, unless this is on.
        setting(
            ui,
            "Ask before restarting an app",
            Some("In Skip permissions mode an app you opened yourself is restarted without asking (it still asks about unsaved changes)"),
            false,
            |ui| {
                let mut on = s.flag("ask_before_restart_in_dangerous").unwrap_or(false);
                if kit::toggle(ui, &mut on, "Ask before restarting an app in \"Dangerously skip permissions\" mode").changed() {
                    actions.push(Action::SetConfig("ask_before_restart_in_dangerous".into(), on.to_string()));
                }
                result(ui, s, "ask_before_restart_in_dangerous");
            },
        );
        setting(ui, "Approval timeout", Some("After that, the risky action is denied"), true, |ui| {
            number(ui, s, "approval_timeout_s", 10..=86_400, " s", actions);
        });
    });
}

/// How agents work by default.
fn agents_group(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let s = &mut state.settings;
    group(ui, Icon::Agent, "Agents", "", |ui| {
        setting(ui, "Default agent", None, false, |ui| {
            result(ui, s, "default_agent");
            let agent: AgentKind = s.text("default_agent").and_then(|v| v.parse().ok()).unwrap_or(AgentKind::Claude);
            let agents = crate::state::AGENT_NAMES;
            if let Some(a) = segmented(ui, &agents, agent) {
                actions.push(Action::SetConfig("default_agent".into(), a.as_str().into()));
            }
        });
        setting(ui, "Way of working (CLI)", Some("How `craftcrew run` works without --mode"), false, |ui| {
            result(ui, s, "default_mode");
            let mode: RunMode = s.text("default_mode").and_then(|v| v.parse().ok()).unwrap_or(RunMode::PerApp);
            let options = [(RunMode::PerApp, "Agent per app"), (RunMode::Single, "One agent for all")];
            if let Some(m) = segmented(ui, &options, mode) {
                actions.push(Action::SetConfig("default_mode".into(), m.as_str().into()));
            }
        })
        .on_hover_text("A session in this window is always one agent who uses the apps it needs.");
        setting(ui, "New sessions", Some("Agent per app: a coordinator splits the work between the apps' agents"), false, |ui| {
            use craftcrew_proto::SessionMode;
            result(ui, s, "sessions.default_mode");
            let mode: SessionMode = s.text("sessions.default_mode").and_then(|v| v.parse().ok()).unwrap_or(SessionMode::PerApp);
            let options = [(SessionMode::PerApp, "Agent per app"), (SessionMode::Single, "One agent")];
            if let Some(m) = segmented(ui, &options, mode) {
                actions.push(Action::SetConfig("sessions.default_mode".into(), m.as_str().into()));
            }
        });
        setting(
            ui,
            "Fresh start after (tokens)",
            Some("Tokens read before a session's next message starts a new conversation · 0 = never"),
            false,
            |ui| {
                number(ui, s, "sessions.fresh_after_tokens", 0..=2_000_000, "", actions);
            },
        );
        setting(
            ui,
            "Questions before starting",
            Some("A quick quiz when the request can go different ways, or a request for your own photos, logo or footage"),
            false,
            |ui| {
                result(ui, s, "sessions.ask_first");
                let mut on = s.flag("sessions.ask_first").unwrap_or(true);
                let hint = "When it matters, a session's agent asks a few quick questions (always with \"Not sure: do what you think is best\") or asks for your own material before it works. Off: it always decides itself.";
                if kit::checkbox(ui, &mut on, "Let the agent ask first when it matters").on_hover_text(hint).changed() {
                    actions.push(Action::SetConfig("sessions.ask_first".into(), on.to_string()));
                }
            },
        );
        setting(ui, "Agent MCP servers", None, true, |ui| {
            result(ui, s, "isolate_mcp");
            let mut on = s.flag("isolate_mcp").unwrap_or(true);
            let hint = "Claude Code and Codex agents get only CraftCrew's hub (Codex: each server in ~/.codex/config.toml is turned off for the run; the servers of its plugins go with the skills setting below). Gemini (agy) cannot leave your own servers out. Off: they also load your MCP servers.";
            if kit::checkbox(ui, &mut on, "Only CraftCrew's hub (without your MCP servers)").on_hover_text(hint).changed() {
                actions.push(Action::SetConfig("isolate_mcp".into(), on.to_string()));
            }
        });
        setting(ui, "Agent skills", None, true, |ui| {
            result(ui, s, "isolate_skills");
            let mut on = s.flag("isolate_skills").unwrap_or(true);
            let hint = "Claude Code and Codex agents see only CraftCrew's skills and the CLI's built-in ones. Off: Claude Code also gets your skills, settings, CLAUDE.md and plugins from ~/.claude; Codex also gets your skills from ~/.agents/skills and ~/.codex/skills and your plugins with their hooks and MCP servers. Gemini (agy) has no such switch.";
            if kit::checkbox(ui, &mut on, "Only CraftCrew's skills (without your own skills and plugins)").on_hover_text(hint).changed() {
                actions.push(Action::SetConfig("isolate_skills".into(), on.to_string()));
            }
        });
    });
}

/// How much runs at once, how long, how often releases are checked.
fn limits(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let s = &mut state.settings;
    group(ui, Icon::Gauge, "Limits", "", |ui| {
        setting(ui, "Concurrency", None, false, |ui| {
            number(ui, s, "concurrency.per_app", 1..=8, "", actions);
            ui.label(kit::text("per app", font::small(), t.muted));
            number(ui, s, "concurrency.global", 1..=32, "", actions);
            ui.label(kit::text("total", font::small(), t.muted));
        });
        setting(ui, "Max agent turns", None, false, |ui| {
            number(ui, s, "max_turns", 1..=500, "", actions);
        });
        // Long work in a session: when a silent agent is marked, and when a run is stopped.
        setting(
            ui,
            "Mark as stalled after",
            Some("A message's agent that gives no sign of life for this long is marked as stalled; it is not stopped. 0: never."),
            false,
            |ui| {
                number(ui, s, "sessions.stall_minutes", 0..=1440, " min", actions);
            },
        );
        setting(
            ui,
            "Stop a run after",
            Some("A message's agent that runs longer than this is stopped; Continue goes on from where it was. 0: no limit."),
            false,
            |ui| {
                number(ui, s, "sessions.max_minutes", 0..=10_080, " min", actions);
            },
        );
        setting(ui, "Release checks", None, true, |ui| {
            number(ui, s, "updates.keep_old_versions", 0..=20, "", actions);
            ui.label(kit::text("old versions to keep", font::small(), t.muted));
            number(ui, s, "updates.check_every_hours", 1..=720, " h", actions);
            ui.label(kit::text("every", font::small(), t.muted));
        });
    });
}

fn notifications(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let s = &mut state.settings;
    group(ui, Icon::Bell, "Notifications", "", |ui| {
        let hint =
            "Task done or failed, waiting for approval, plan limit, new official release. Only the app and task names, never document contents.";
        setting(ui, "macOS notifications", Some("When a task ends or needs your approval"), true, |ui| {
            let mut on = s.flag("ui.notifications").unwrap_or(false);
            if kit::toggle(ui, &mut on, "macOS notifications").on_hover_text(hint).changed() {
                actions.push(Action::SetConfig("ui.notifications".into(), on.to_string()));
            }
            result(ui, s, "ui.notifications");
        });
    });
}

fn per_app(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let statuses: Vec<_> = CraftApp::ALL.iter().map(|&a| state.app(a)).collect();
    let s = &mut state.settings;
    group(ui, Icon::Grid, "Apps", "Each ArtCraft app's channel, mode and folders", |ui| {
        // The apps CraftCrew started itself (`[apps_lifecycle]`); the ones you opened stay open.
        setting(
            ui,
            "Apps CraftCrew started",
            Some("Quit the regular way: an app with unsaved changes asks you; apps you opened stay open"),
            false,
            |ui| {
                let key = "apps_lifecycle.quit_on_daemon_stop";
                result(ui, s, key);
                let mut on = s.flag(key).unwrap_or(true);
                if kit::checkbox(ui, &mut on, "Quit them when CraftCrew stops").changed() {
                    actions.push(Action::SetConfig(key.into(), on.to_string()));
                }
            },
        );
        setting(ui, "Quit when idle", Some("After this long with no task running; 0: never"), false, |ui| {
            number(ui, s, "apps_lifecycle.idle_quit_minutes", 0..=1440, " min", actions);
        });
        ui.add_space(4.0);
        for status in &statuses {
            let app = status.app;
            let id = app.as_str();
            let title = if status.installed { app.display_name().to_owned() } else { format!("{} (not installed)", app.display_name()) };
            let header = RichText::new(title).font(font::body_strong()).color(if status.installed { t.text } else { t.muted });
            egui::CollapsingHeader::new(header).id_salt(("settings-app", id)).default_open(status.installed).show(ui, |ui| {
                egui::Grid::new(("settings-app-grid", id)).num_columns(2).spacing([24.0, 10.0]).show(ui, |ui| {
                    ui.label(kit::text("Source", font::body(), t.muted)).on_hover_text(
                        "The official package of a release, or built from its git repository at the release's tag (git and Rust needed; craftcrew build).",
                    );
                    ui.horizontal(|ui| {
                        use craftcrew_proto::AppSource;
                        let key = format!("apps.{id}.source");
                        let source: AppSource = s.text(&key).and_then(|v| v.parse().ok()).unwrap_or_default();
                        let options = [(AppSource::Release, "Official package"), (AppSource::Git, "Build from source")];
                        if let Some(chosen) = segmented(ui, &options, source) {
                            actions.push(Action::SetConfig(key.clone(), chosen.as_str().into()));
                        }
                        result(ui, s, &key);
                    });
                    ui.end_row();

                    ui.label(kit::text("Channel port", font::body(), t.muted));
                    ui.horizontal(|ui| {
                        let key = format!("apps.{id}.control_port");
                        if s.number(&key).is_none() && !s.drafts.contains_key(&key) {
                            // Not set: the port in use (the app's default) as a start.
                            if let Some(port) = status.control_port {
                                s.drafts.insert(key.clone(), port.to_string());
                            }
                        }
                        number(ui, s, &key, 1024..=65_535, "", actions);
                        if s.number(&key).is_some() && ui.add(Button::ghost("Default").small()).on_hover_text("Removes the port from config.toml.").clicked() {
                            actions.push(Action::UnsetConfig(key.clone()));
                        }
                    });
                    ui.end_row();

                    ui.label(kit::text("Permission mode", font::body(), t.muted));
                    ui.horizontal(|ui| {
                        let key = format!("apps.{id}.default_permission");
                        let own: Option<PermissionMode> = s.text(&key).and_then(|v| v.parse().ok());
                        let mut separate = own.is_some();
                        if kit::checkbox(ui, &mut separate, "separate for this app").changed() {
                            if separate {
                                let global = s.text("default_permission").unwrap_or("standard").to_owned();
                                actions.push(Action::SetConfig(key.clone(), global));
                            } else {
                                actions.push(Action::UnsetConfig(key.clone()));
                            }
                        }
                        if let Some(mut mode) = own
                            && permission_select(ui, &key, &mut mode).changed()
                        {
                            actions.push(Action::SetConfig(key.clone(), mode.as_str().into()));
                        }
                        result(ui, s, &key);
                    });
                    ui.end_row();

                    ui.label(kit::text("Automation roots (read)", font::body(), t.muted));
                    folders(ui, s, &format!("apps.{id}.automation_read_roots"), "default: your home; one folder per line", actions);
                    ui.end_row();
                    ui.label(kit::text("Automation roots (write)", font::body(), t.muted));
                    folders(ui, s, &format!("apps.{id}.automation_write_roots"), "default: ~/CraftCrew; one folder per line", actions);
                    ui.end_row();

                    ui.label(kit::text("Channel always on", font::body(), t.muted));
                    ui.horizontal(|ui| {
                        let key = format!("apps.{id}.always_on");
                        let mut on = s.flag(&key).unwrap_or(false);
                        let hint = format!(
                            "Also when you open the app from {} (launchctl setenv; lasts until logout, the daemon applies it again).",
                            crate::platform::launchers("or")
                        );
                        let check = ui.add_enabled_ui(status.installed, |ui| kit::checkbox(ui, &mut on, &format!("also from {}", crate::platform::launchers("and")))).inner;
                        if check.on_hover_text(hint).on_disabled_hover_text("The app is not installed.").changed() {
                            actions.push(Action::AlwaysOn(app, on));
                        }
                        result(ui, s, &key);
                    });
                    ui.end_row();

                    if matches!(app, CraftApp::PhotoCraft | CraftApp::FilmCraft) {
                        ui.label(kit::text("Channel token", font::body(), t.muted));
                        ui.horizontal(|ui| {
                            let b = ui.add(Button::secondary("New token").icon(Icon::Lock).small()).on_hover_text(format!(
                                "{} asks for a token on the control channel. A new token replaces the old one; the app uses it from its next start.",
                                app.display_name()
                            ));
                            if b.clicked() {
                                actions.push(Action::NewToken(app));
                            }
                            result(ui, s, &format!("apps.{id}.token"));
                        });
                        ui.end_row();
                    }
                });
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn narrator_numbers_read_well() {
        assert_eq!(grouped(0), "0");
        assert_eq!(grouped(999), "999");
        assert_eq!(grouped(12_345), "12 345");
        assert_eq!(grouped(100_000), "100 000");
        assert_eq!(grouped(1_234_567), "1 234 567");
        let day = 86_400_000;
        assert_eq!(
            credits_text(&TtsCredits { used: 87_655, limit: 100_000, resets_at_ms: Some(6 * day + 5_000) }, 0),
            "Characters: 12 345 of 100 000 left · resets in 6 d"
        );
        assert_eq!(
            credits_text(&TtsCredits { used: 0, limit: 10_000, resets_at_ms: Some(125 * 60_000) }, 0),
            "Characters: 10 000 of 10 000 left · resets in 2 h 05 min"
        );
        assert_eq!(credits_text(&TtsCredits { used: 20, limit: 10, resets_at_ms: None }, 0), "Characters: 0 of 10 left");
        assert_eq!(signed(Some("+10%"), "%"), Some(10.0));
        assert_eq!(signed(Some("-5Hz"), "Hz"), Some(-5.0));
        assert_eq!(signed(Some("fast"), "%"), None);
    }

    #[test]
    fn remaining_reads_well() {
        assert_eq!(remaining(10 * 60_000, 0), "10 min left");
        assert_eq!(remaining(125 * 60_000, 0), "2 h 05 min left");
        assert_eq!(remaining(30_000, 0), "1 min left");
    }
}

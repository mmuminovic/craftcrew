//! The Settings screen: everything of `config.toml`, saved through the daemon (`config.set`,
//! `config.unset`) as soon as a choice is made or a field is left.
//!
//! - **Agents** (from `doctor`): Claude (claude.ai), Codex (ChatGPT) and Gemini (Google AI
//!   Pro/Ultra, `agy`), their versions, the subscription limit of each, how many of its tasks may
//!   run at once, and its default model and effort (`[agents.<agent>]`, from the models its CLI
//!   offers, `agents.models`; "Refresh models" asks the CLI again).
//! - **Global**: agent, way of working, permission mode (`PermissionSelect`, "Dangerously skip
//!   permissions" too), `confirm_dangerous`, concurrency, approval timeout, release checks.
//! - **Per app**: port, the app's own mode, automation roots, channel always on, a new
//!   PhotoCraft token.
//! - **Skills**: the how-tos agents get in their working folder, each on or off
//!   (`skills.disabled`).
//! - **Narrator**: who speaks the agents' voice-overs (`narration.*`): Edge TTS (free) or ElevenLabs
//!   (the user's key, `tts.set_key`, shown only masked), each with its language and voice, sliders,
//!   a preview (`tts.preview`) and the characters left.

use craftcrew_proto::ipc::AgentStatus;
use craftcrew_proto::{AgentKind, CraftApp, PermissionMode, RunMode, TtsCredits, TtsProvider};
use egui::{CornerRadius, Frame, Margin, RichText, Stroke};

use crate::model_picker::{default_effort, effort_combo, efforts_for, listed, model_combo};
use crate::permission_select::permission_select;
use crate::prompt_bar::segmented;
use crate::shell::{Action, TtsCall};
use crate::state::{NarratorState, SettingsState, UiState, agent_name};
use crate::theme::TOKENS;
use crate::voice_picker::{Item, pick};

/// The note the subscriptions panel always shows.
pub const NO_API_KEYS: &str = "CraftCrew uses no API keys: the agents run only on your subscription (Claude Code through claude.ai, Codex through ChatGPT, Gemini through Google AI Pro/Ultra).";

fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

/// "2 h 05 min left" until `until`.
pub fn remaining(until: i64, now: i64) -> String {
    let min = ((until - now).max(0) + 59_999) / 60_000;
    if min >= 60 { format!("{} h {:02} min left", min / 60, min % 60) } else { format!("{min} min left") }
}

fn section(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    let t = TOKENS;
    ui.label(RichText::new(title).size(14.0).strong());
    Frame::NONE.fill(t.panel).stroke(Stroke::new(1.0, t.line)).corner_radius(CornerRadius::same(9)).inner_margin(Margin::same(14)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui);
    });
    ui.add_space(14.0);
}

/// How saving `key` went, beside its field.
fn result(ui: &mut egui::Ui, s: &SettingsState, key: &str) {
    if let Some((ok, text)) = s.results.get(key) {
        ui.label(RichText::new(text).size(11.5).color(if *ok { TOKENS.ok } else { TOKENS.danger }));
    }
}

/// A whole number saved when the field is left (or a drag ends).
fn number(ui: &mut egui::Ui, s: &mut SettingsState, key: &str, range: std::ops::RangeInclusive<u64>, suffix: &str, actions: &mut Vec<Action>) {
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
    ui.label(RichText::new("Settings").heading().strong());
    if let Some(path) = &state.settings.path {
        ui.label(RichText::new(format!("Saved in {path}")).size(12.0).color(t.muted));
    }
    ui.add_space(10.0);
    if state.settings.config.is_none() {
        ui.label(RichText::new("Loading settings…").color(t.muted));
        return;
    }
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        ui.set_max_width(900.0);
        subscriptions(ui, state, actions);
        global(ui, state, actions);
        per_app(ui, state, actions);
        skills(ui, state, actions);
        narrator(ui, state, actions);
    });
}

/// The skills, each with a check box: off ones are in `skills.disabled`.
fn skills(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let s = &mut state.settings;
    section(ui, "Skills", |ui| {
        ui.label(
            RichText::new("How-tos agents get in their working folder (.claude/skills). Add your own in ~/.craftcrew/skills/<name>/SKILL.md.")
                .size(12.0)
                .color(t.muted),
        );
        if s.skills.is_empty() {
            ui.label(RichText::new("No skills.").size(12.0).color(t.muted));
        }
        let disabled = s.list("skills.disabled");
        let mut changed = None;
        for skill in &s.skills {
            ui.horizontal(|ui| {
                let mut on = !disabled.contains(&skill.name);
                let label = if skill.builtin { skill.name.clone() } else { format!("{} (yours)", skill.name) };
                if ui.checkbox(&mut on, label).on_hover_text(&skill.description).changed() {
                    let mut list: Vec<String> = disabled.iter().filter(|n| **n != skill.name).cloned().collect();
                    if !on {
                        list.push(skill.name.clone());
                    }
                    changed = Some(list);
                }
                ui.add(egui::Label::new(RichText::new(&skill.description).size(11.5).color(t.muted)).truncate());
            });
        }
        if let Some(list) = changed {
            let value = format!("[{}]", list.iter().map(|n| format!("\"{n}\"")).collect::<Vec<_>>().join(", "));
            actions.push(Action::SetConfig("skills.disabled".into(), value));
        }
        result(ui, s, "skills.disabled");
    });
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
    ui.add_space(10.0);
    ui.label(RichText::new(text).size(13.0).strong());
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
        let preview =
            ui.add_enabled(!voice.is_empty(), egui::Button::new("▶ Preview")).on_hover_text(hover).on_disabled_hover_text("Choose a voice first.");
        if preview.clicked() {
            actions.push(Action::Tts(TtsCall::Preview { provider, voice: voice.to_owned(), language, text }));
        }
        if ui.button("■ Stop").clicked() {
            actions.push(Action::Tts(TtsCall::StopPreview));
        }
        if n.preview_provider.is_none_or(|p| p == provider) {
            message(ui, n, "preview");
        }
    });
}

/// The Narrator section: the default provider, then Edge TTS and ElevenLabs.
fn narrator(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let s = &mut state.settings;
    section(ui, "Narrator", |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("CraftCrew speaks the voice-overs agents write (narrate) and saves them as WAV with subtitles in the task's folder.")
                    .size(12.0)
                    .color(t.muted),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Refresh voices").on_hover_text("Ask both services for their voices again (they are kept a day).").clicked() {
                    s.narrator.dirty = Some(true);
                }
            });
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label("Default narrator");
            ui.add_space(12.0);
            let provider: TtsProvider = s.text("narration.provider").and_then(|v| v.parse().ok()).unwrap_or_default();
            let options = [(TtsProvider::Edge, "Edge TTS (free)", None), (TtsProvider::ElevenLabs, "ElevenLabs", None)];
            if let Some(p) = segmented(ui, &options, provider) {
                actions.push(Action::SetConfig("narration.provider".into(), p.as_str().into()));
            }
            result(ui, s, "narration.provider");
        });
        message(ui, &s.narrator, "status");
        edge(ui, s, actions);
        elevenlabs(ui, s, actions);
    });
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
        ui.label(RichText::new("ElevenLabs").size(13.0).strong());
        ui.add_space(8.0);
        if ui.link("Get a key").on_hover_text(ELEVENLABS_KEYS).clicked() {
            actions.push(Action::OpenLink(ELEVENLABS_KEYS.into()));
        }
    });
    ui.label(
        RichText::new("Paid, with your ElevenLabs plan's characters. The key stays on this Mac (~/.craftcrew/tokens); agents never see it.")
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
                    .add_enabled(!n.key_input.trim().is_empty(), egui::Button::new("Save key"))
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
                    ui.label(RichText::new("Remove the key from this Mac?").color(t.warn));
                    if ui.button("Remove key").clicked() {
                        n.confirm_remove = false;
                        actions.push(Action::Tts(TtsCall::ClearKey));
                    }
                    if ui.button("Cancel").clicked() {
                        n.confirm_remove = false;
                    }
                } else if ui.button("Remove").clicked() {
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
    let t = TOKENS;
    let agents = state.agents.clone();
    section(ui, "Agents", |ui| {
        ui.label(RichText::new(NO_API_KEYS).color(t.ok));
        ui.add_space(6.0);
        for kind in AgentKind::ALL {
            let status = agents.iter().find(|a| a.agent == *kind);
            agent_row(ui, &mut state.settings, *kind, status, actions);
            agent_defaults(ui, state, *kind, actions);
            ui.add_space(10.0);
        }
    });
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
        ui.label("Default model");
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
                ui.label("Default effort");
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
        let refresh = egui::Button::new(if loading { "Reading models…" } else { "Refresh models" });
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
                ui.label(RichText::new(how).size(11.5).color(if c.error.is_some() { t.warn } else { t.muted }));
            }
            Some(crate::state::Catalog::Failed(e)) => {
                ui.label(RichText::new(e).size(11.5).color(t.danger));
            }
            _ => {}
        }
    });
}

fn agent_row(ui: &mut egui::Ui, s: &mut SettingsState, kind: AgentKind, status: Option<&AgentStatus>, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let name = agent_name(kind);
    let login = match kind {
        AgentKind::Claude => "claude.ai",
        AgentKind::Codex => "ChatGPT",
        AgentKind::Gemini => "Google AI Pro/Ultra",
    };
    ui.horizontal(|ui| {
        ui.label(RichText::new(name).strong());
        match status {
            None => {
                ui.label(RichText::new("checking…").color(t.muted));
            }
            Some(a) if a.ok() => {
                let plan = a.subscription_type.as_deref().map(|p| format!(" ({p})")).unwrap_or_default();
                ui.label(RichText::new(format!("subscription through {}{plan}", a.auth_method.as_deref().unwrap_or(login))).color(t.ok));
            }
            // An optional agent that is not installed: nothing is wrong (how to add it is below).
            Some(a) if a.absent_extra() => {
                ui.label(RichText::new("not installed (optional)").color(t.muted));
            }
            Some(a) => {
                ui.add(
                    egui::Label::new(RichText::new(a.problem.clone().unwrap_or_else(|| format!("not logged in through {login}"))).color(t.danger))
                        .wrap(),
                );
            }
        }
    });
    if let Some(a) = status.filter(|a| a.absent_extra()) {
        ui.add(egui::Label::new(RichText::new(a.problem.clone().unwrap_or_default()).size(12.0).color(t.muted)).wrap());
    }
    if let Some(a) = status {
        let version = [a.version.as_deref(), a.path.as_deref()].into_iter().flatten().collect::<Vec<_>>().join(" · ");
        ui.label(RichText::new(if version.is_empty() { "CLI not found".to_owned() } else { version }).size(12.0).color(t.muted));
    }
    ui.horizontal(|ui| {
        let limited = s.limits.iter().find(|(a, _)| *a == kind).and_then(|(_, until)| *until).filter(|u| *u > now_ms());
        match limited {
            Some(until) => ui.label(RichText::new(format!("Plan limit reached: tasks are waiting ({})", remaining(until, now_ms()))).color(t.warn)),
            None => ui.label(RichText::new("Plan limit not reached").color(t.muted)),
        };
        ui.add_space(16.0);
        ui.label("Most tasks at once:");
        number(ui, s, &format!("concurrency.{}", kind.as_str()), 1..=16, "", actions);
    });
}

fn global(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let s = &mut state.settings;
    section(ui, "Global", |ui| {
        egui::Grid::new("settings-global").num_columns(2).spacing([24.0, 12.0]).show(ui, |ui| {
            ui.label("Default agent");
            ui.horizontal(|ui| {
                let agent: AgentKind = s.text("default_agent").and_then(|v| v.parse().ok()).unwrap_or(AgentKind::Claude);
                let agents = [(AgentKind::Claude, "Claude", None), (AgentKind::Codex, "Codex", None), (AgentKind::Gemini, "Gemini", None)];
                if let Some(a) = segmented(ui, &agents, agent) {
                    actions.push(Action::SetConfig("default_agent".into(), a.as_str().into()));
                }
                result(ui, s, "default_agent");
            });
            ui.end_row();

            ui.label("Way of working (CLI)").on_hover_text(
                "How `craftcrew run` works without --mode. A session in this window is always one agent who uses the apps it needs.",
            );
            ui.horizontal(|ui| {
                let mode: RunMode = s.text("default_mode").and_then(|v| v.parse().ok()).unwrap_or(RunMode::PerApp);
                let options = [(RunMode::PerApp, "Agent per app", None), (RunMode::Single, "One agent for all", None)];
                if let Some(m) = segmented(ui, &options, mode) {
                    actions.push(Action::SetConfig("default_mode".into(), m.as_str().into()));
                }
                result(ui, s, "default_mode");
            });
            ui.end_row();

            ui.label("Permission mode");
            ui.horizontal(|ui| {
                let mut mode: PermissionMode = s.text("default_permission").and_then(|v| v.parse().ok()).unwrap_or(PermissionMode::Standard);
                if permission_select(ui, "settings-global", &mut mode).changed() {
                    actions.push(Action::SetConfig("default_permission".into(), mode.as_str().into()));
                }
                result(ui, s, "default_permission");
            });
            ui.end_row();

            ui.label("Confirm dangerous");
            ui.horizontal(|ui| {
                let mut on = s.flag("confirm_dangerous").unwrap_or(true);
                if ui.checkbox(&mut on, "Ask before sending in \"Dangerously skip permissions\" mode").changed() {
                    actions.push(Action::SetConfig("confirm_dangerous".into(), on.to_string()));
                }
                result(ui, s, "confirm_dangerous");
            });
            ui.end_row();

            ui.label("Concurrency");
            ui.horizontal(|ui| {
                ui.label("total");
                number(ui, s, "concurrency.global", 1..=32, "", actions);
                ui.label("per app");
                number(ui, s, "concurrency.per_app", 1..=8, "", actions);
            });
            ui.end_row();

            ui.label("Max agent turns");
            ui.horizontal(|ui| number(ui, s, "max_turns", 1..=500, "", actions));
            ui.end_row();

            ui.label("New sessions");
            ui.horizontal(|ui| {
                use craftcrew_proto::SessionMode;
                let mode: SessionMode = s.text("sessions.default_mode").and_then(|v| v.parse().ok()).unwrap_or(SessionMode::PerApp);
                let options = [(SessionMode::PerApp, "Agent per app", None), (SessionMode::Single, "One agent", None)];
                if let Some(m) = segmented(ui, &options, mode) {
                    actions.push(Action::SetConfig("sessions.default_mode".into(), m.as_str().into()));
                }
                ui.label(
                    RichText::new("each app its own agent (several apps through a coordinator), or one agent for every app")
                        .size(12.0)
                        .color(TOKENS.muted),
                );
                result(ui, s, "sessions.default_mode");
            });
            ui.end_row();

            ui.label("Fresh start after (tokens)");
            ui.horizontal(|ui| {
                number(ui, s, "sessions.fresh_after_tokens", 0..=2_000_000, "", actions);
                ui.label(
                    RichText::new("a session's next message starts a fresh agent conversation when the last one read more; 0: never")
                        .size(12.0)
                        .color(TOKENS.muted),
                );
            });
            ui.end_row();

            ui.label("Approval timeout");
            ui.horizontal(|ui| {
                number(ui, s, "approval_timeout_s", 10..=86_400, " s", actions);
                ui.label(RichText::new("after that the risky action is denied").size(12.0).color(TOKENS.muted));
            });
            ui.end_row();

            ui.label("Release checks");
            ui.horizontal(|ui| {
                ui.label("every");
                number(ui, s, "updates.check_every_hours", 1..=720, " h", actions);
                ui.label("old versions to keep");
                number(ui, s, "updates.keep_old_versions", 0..=20, "", actions);
            });
            ui.end_row();

            ui.label("Notifications");
            ui.horizontal(|ui| {
                let mut on = s.flag("ui.notifications").unwrap_or(false);
                let check = ui.checkbox(&mut on, "macOS notifications");
                let hint = "Task done or failed, waiting for approval, plan limit, new official release. Only the app and task names, never document contents.";
                if check.on_hover_text(hint).changed() {
                    actions.push(Action::SetConfig("ui.notifications".into(), on.to_string()));
                }
                result(ui, s, "ui.notifications");
            });
            ui.end_row();

            ui.label("Agent MCP servers");
            ui.horizontal(|ui| {
                let mut on = s.flag("isolate_mcp").unwrap_or(true);
                if ui.checkbox(&mut on, "Only CraftCrew's hub (without your MCP servers)").changed() {
                    actions.push(Action::SetConfig("isolate_mcp".into(), on.to_string()));
                }
                result(ui, s, "isolate_mcp");
            });
            ui.end_row();
        });
    });
}

fn per_app(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let statuses: Vec<_> = CraftApp::ALL.iter().map(|&a| state.app(a)).collect();
    let s = &mut state.settings;
    section(ui, "Per app", |ui| {
        // The apps CraftCrew started itself (`[apps_lifecycle]`); the ones you opened stay open.
        egui::Grid::new("settings-apps-lifecycle").num_columns(2).spacing([24.0, 10.0]).show(ui, |ui| {
            ui.label("Apps CraftCrew started")
                .on_hover_text("Quit the regular way: an app with unsaved changes asks you and stays open. Apps you opened yourself are never quit.");
            ui.horizontal(|ui| {
                let key = "apps_lifecycle.quit_on_daemon_stop";
                let mut on = s.flag(key).unwrap_or(true);
                if ui.checkbox(&mut on, "Quit them when CraftCrew stops").changed() {
                    actions.push(Action::SetConfig(key.into(), on.to_string()));
                }
                result(ui, s, key);
            });
            ui.end_row();
            ui.label("Quit when idle");
            ui.horizontal(|ui| {
                number(ui, s, "apps_lifecycle.idle_quit_minutes", 0..=1440, " min", actions);
                ui.label(RichText::new("after this long with no task running; 0: never").size(12.0).color(t.muted));
            });
            ui.end_row();
        });
        ui.add_space(8.0);
        for status in &statuses {
            let app = status.app;
            let id = app.as_str();
            let title = if status.installed { app.display_name().to_owned() } else { format!("{} (not installed)", app.display_name()) };
            egui::CollapsingHeader::new(RichText::new(title).strong()).id_salt(("settings-app", id)).default_open(status.installed).show(ui, |ui| {
                egui::Grid::new(("settings-app-grid", id)).num_columns(2).spacing([24.0, 10.0]).show(ui, |ui| {
                    ui.label("Source").on_hover_text(
                        "The official package of a release, or built from its git repository at the release's tag (git and Rust needed; craftcrew build).",
                    );
                    ui.horizontal(|ui| {
                        use craftcrew_proto::AppSource;
                        let key = format!("apps.{id}.source");
                        let source: AppSource = s.text(&key).and_then(|v| v.parse().ok()).unwrap_or_default();
                        let options = [(AppSource::Release, "Official package", None), (AppSource::Git, "Build from source", None)];
                        if let Some(chosen) = segmented(ui, &options, source) {
                            actions.push(Action::SetConfig(key.clone(), chosen.as_str().into()));
                        }
                        result(ui, s, &key);
                    });
                    ui.end_row();

                    ui.label("Channel port");
                    ui.horizontal(|ui| {
                        let key = format!("apps.{id}.control_port");
                        if s.number(&key).is_none() && !s.drafts.contains_key(&key) {
                            // Not set: the port in use (the app's default) as a start.
                            if let Some(port) = status.control_port {
                                s.drafts.insert(key.clone(), port.to_string());
                            }
                        }
                        number(ui, s, &key, 1024..=65_535, "", actions);
                        if s.number(&key).is_some() && ui.small_button("Default").on_hover_text("Removes the port from config.toml.").clicked() {
                            actions.push(Action::UnsetConfig(key.clone()));
                        }
                    });
                    ui.end_row();

                    ui.label("Permission mode");
                    ui.horizontal(|ui| {
                        let key = format!("apps.{id}.default_permission");
                        let own: Option<PermissionMode> = s.text(&key).and_then(|v| v.parse().ok());
                        let mut separate = own.is_some();
                        if ui.checkbox(&mut separate, "separate for this app").changed() {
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

                    ui.label("Automation roots (read)");
                    folders(ui, s, &format!("apps.{id}.automation_read_roots"), "default: your home; one folder per line", actions);
                    ui.end_row();
                    ui.label("Automation roots (write)");
                    folders(ui, s, &format!("apps.{id}.automation_write_roots"), "default: ~/CraftCrew; one folder per line", actions);
                    ui.end_row();

                    ui.label("Channel always on");
                    ui.horizontal(|ui| {
                        let key = format!("apps.{id}.always_on");
                        let mut on = s.flag(&key).unwrap_or(false);
                        let hint = "Also when you open the app from the Dock or Finder (launchctl setenv; lasts until logout, the daemon applies it again).";
                        let check = ui.add_enabled(status.installed, egui::Checkbox::new(&mut on, "also from the Dock and Finder"));
                        if check.on_hover_text(hint).on_disabled_hover_text("The app is not installed.").changed() {
                            actions.push(Action::AlwaysOn(app, on));
                        }
                        result(ui, s, &key);
                    });
                    ui.end_row();

                    if app == CraftApp::PhotoCraft {
                        ui.label("Channel token");
                        ui.horizontal(|ui| {
                            let b = ui.button("New token").on_hover_text(
                                "PhotoCraft asks for a token on the control channel. A new token replaces the old one; the app uses it from its next start.",
                            );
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
        ui.add_space(4.0);
        ui.label(
            RichText::new("Changes are saved to config.toml right away: a choice as soon as you make it, fields when you leave them.")
                .size(12.0)
                .color(t.muted),
        );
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

//! Skills in the window: the Settings screen's group (CraftCrew's skills on or off, and "Your
//! Claude skills": the user's own libraries with search and what each is made of) and a session's
//! choice ("Skills · auto" / "Skills · N" and its panel).
//!
//! What the window says is what the agent gets: with no choice of the session it is given the
//! skills that fit each message (`skills.preview` says which, for the message being written),
//! never "all the ones that are on".

use craftcrew_proto::ipc::SkillInfo;
use craftcrew_proto::skills::{FoundSkill, PreviewSkill, SkillFlag, SkillKind, SkillWhy, SkillsFound, SkillsPreview};
use egui::{Align, CornerRadius, Layout, Margin, RichText, Stroke};
use serde_json::{Value, json};

use crate::icons::{self, Icon};
use crate::kit::{self, Button, Chip, Mark, Tone};
use crate::link::DaemonLink;
use crate::shell::Action;
use crate::state::{Connection, LinkEvent, Screen, UiState};
use crate::theme::{RADIUS, TOKENS, font};

/// The libraries the window offers to turn on.
pub const SOURCES: &[&str] = &["~/.claude/skills", "~/.agents/skills"];
/// What the Sessions screen says of the default choice.
pub const AUTO_NOTE: &str =
    "Auto: for every message the agent is given the skills that fit it (its apps and its words: at most 11 built-in ones, and yours).";
/// And of a choice.
pub const CHOSEN_NOTE: &str = "Chosen for this session: exactly these, for every message.";
/// The lists are at most this tall; more scroll.
const PANEL_MAX_HEIGHT: f32 = 200.0;
const LIBRARY_MAX_HEIGHT: f32 = 280.0;

/// What the window knows of the skills beyond `skills.list`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SkillsView {
    /// `skills.discover`; `None` until asked.
    pub library: Option<SkillsFound>,
    /// The `[skills] sources` the library was asked with: another value asks again.
    asked_sources: Option<Vec<String>>,
    /// Whether a screen that shows the library was open last frame: opening one asks again
    /// (the folders may have changed since).
    shown: bool,
    /// The search of "Your Claude skills".
    pub search: String,
    /// The search of a session's panel when it lists every skill.
    pub picker_search: String,
    /// `skills.preview` for the message being written, with the request it answers.
    pub preview: Option<(String, SkillsPreview)>,
    /// The request on its way.
    asked_preview: Option<String>,
}

impl SkillsView {
    /// `skills.discover` answered.
    pub fn found(&mut self, found: SkillsFound) {
        self.library = Some(found);
    }

    /// `skills.preview` answered (`None`: it failed, e.g. a daemon without it).
    pub fn previewed(&mut self, key: String, preview: Option<SkillsPreview>) {
        if self.asked_preview.as_deref() == Some(key.as_str()) {
            self.asked_preview = None;
        }
        if let Some(preview) = preview {
            self.preview = Some((key, preview));
        }
    }

    /// A `[skills]` setting was saved: what a message would be given may be something else.
    pub fn settings_changed(&mut self) {
        self.preview = None;
    }

    /// The preview that answers `key`.
    fn preview_for(&self, key: &str) -> Option<&SkillsPreview> {
        self.preview.as_ref().filter(|(k, _)| k == key).map(|(_, p)| p)
    }
}

/// What `skills.preview` is asked for the message being written: its apps, words and template,
/// and the default choice (a session that chose its skills needs no preview).
fn preview_request(state: &UiState) -> Value {
    json!({
        "apps": state.prompt_apps(),
        "prompt": state.prompt.text.trim(),
        "template": state.prompt.template,
        "session": state.sessions.open,
        "default": true,
    })
}

/// Ask the daemon for what the screens show: the library when Settings is open (again when the
/// sources changed), the preview while a session's panel shows the default choice.
pub fn load(state: &mut UiState, link: Option<&DaemonLink>) {
    if state.connection == Connection::Demo {
        if state.skills_view.library.is_none() {
            state.skills_view.library = Some(demo_library());
        }
        let key = preview_request(state).to_string();
        if state.skills_view.preview_for(&key).is_none() {
            state.skills_view.preview = Some((key, demo_preview()));
        }
        return;
    }
    let Some(link) = link.filter(|_| state.connection.is_connected()) else { return };
    let panel = state.screen == Screen::Sessions && state.sessions.skills_open;
    let shows = state.screen == Screen::Settings || panel;
    let opened = shows && !std::mem::replace(&mut state.skills_view.shown, shows);
    if shows {
        let sources = state.settings.list("skills.sources");
        if opened || state.skills_view.asked_sources.as_ref() != Some(&sources) {
            state.skills_view.asked_sources = Some(sources);
            link.call("skills.discover", Value::Null, |r| {
                Some(LinkEvent::SkillLibrary(r.and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string())).unwrap_or_default()))
            });
        }
    }
    if panel && state.skills_view.asked_preview.is_none() {
        let request = preview_request(state);
        let key = request.to_string();
        if state.skills_view.preview_for(&key).is_none() {
            state.skills_view.asked_preview = Some(key.clone());
            link.call("skills.preview", request, move |r| {
                Some(LinkEvent::SkillsPreview { key, preview: r.ok().and_then(|v| serde_json::from_value(v).ok()) })
            });
        }
    }
}

/// A search field in the style of the pickers.
fn search_field(ui: &mut egui::Ui, text: &mut String, id: &str, hint: &str) {
    let t = TOKENS;
    egui::Frame::NONE
        .fill(t.bg)
        .stroke(Stroke::new(1.0, t.line_strong))
        .corner_radius(CornerRadius::same(RADIUS))
        .inner_margin(Margin::symmetric(10, 5))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                icons::show(ui, Icon::Search, 14.0, t.faint);
                ui.add(
                    egui::TextEdit::singleline(text)
                        .id_salt(id)
                        .hint_text(kit::text(hint, font::small(), t.faint))
                        .frame(egui::Frame::NONE)
                        .font(font::small())
                        .desired_width(f32::INFINITY),
                );
            });
        });
}

/// Whether every word of `query` is in `text`.
fn matches(query: &str, text: &str) -> bool {
    let text = text.to_lowercase();
    query.split_whitespace().all(|w| text.contains(&w.to_lowercase()))
}

/// The words a library skill is found by: its id, description, kind and marks.
fn haystack(skill: &FoundSkill) -> String {
    let flags: Vec<&str> = skill.flags.iter().map(|f| f.label()).collect();
    format!("{} {} {} {} {}", skill.id, skill.description, skill.kind.label(), flags.join(" "), skill.keys.join(" "))
}

/// The library skills `query` finds.
pub fn found<'a>(library: &'a SkillsFound, query: &str) -> Vec<&'a FoundSkill> {
    library.skills.iter().filter(|s| matches(query, &haystack(s))).collect()
}

/// Everything there is to say of a library skill, for its hover text.
fn details(skill: &FoundSkill) -> String {
    let mut lines = vec![skill.description.clone(), String::new(), skill.path.clone()];
    lines.push(format!("{} files{}", skill.files, skill.license.as_ref().map(|l| format!(" · {l}")).unwrap_or_default()));
    if let Some(reason) = &skill.reason {
        lines.push(format!("Not given to agents: {reason}."));
    }
    if !skill.keys.is_empty() {
        lines.push(format!("Names {}: CraftCrew gives agents no keys.", skill.keys.join(", ")));
    }
    if !skill.left_out.is_empty() && skill.kind == SkillKind::Text {
        lines.push(format!("Left out of the agent's copy: {} (a skill is text; it grants nothing).", skill.left_out.join(", ")));
    }
    if skill.installed_as != skill.name {
        lines.push(format!("Given as {}, beside CraftCrew's skill of that name.", skill.installed_as));
    }
    if !skill.also.is_empty() {
        lines.push(format!("Also {}: the same folder.", skill.also.join(", ")));
    }
    lines.join("\n")
}

/// The marks of a library skill: its kind and what its text names.
fn badges(ui: &mut egui::Ui, skill: &FoundSkill) {
    match skill.kind {
        SkillKind::Text => kit::badge(ui, Tone::Success, Mark::None, "text"),
        SkillKind::NeedsPrograms => kit::badge(ui, Tone::Neutral, Mark::None, "needs programs"),
    };
    for flag in &skill.flags {
        let tone = if *flag == SkillFlag::ApiKey { Tone::Danger } else { Tone::Warning };
        kit::badge(ui, tone, Mark::None, flag.label());
    }
}

/// The Settings screen's Skills group: CraftCrew's skills, each on or off (`skills.disabled`), and
/// the user's own libraries (`skills.sources`). `group` and `result` are the screen's own frame
/// and "saved" line.
pub fn settings(
    ui: &mut egui::Ui,
    state: &mut UiState,
    actions: &mut Vec<Action>,
    group: impl FnOnce(&mut egui::Ui, &mut dyn FnMut(&mut egui::Ui)),
    result: &dyn Fn(&mut egui::Ui, &crate::state::SettingsState, &str),
) {
    let t = TOKENS;
    let mut body = |ui: &mut egui::Ui| {
        let s = &state.settings;
        ui.add(
            egui::Label::new(kit::text(
                "On: an agent may be given it for a message it fits (its apps and its words; at most 11 built-in ones a message). \
                 Off: only when a session or a template names it.",
                font::small(),
                t.muted,
            ))
            .wrap(),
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
                if kit::checkbox(ui, &mut on, &label).on_hover_text(&skill.description).changed() {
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
            actions.push(Action::SetConfig("skills.disabled".into(), toml_list(&list)));
        }
        result(ui, s, "skills.disabled");

        ui.add_space(10.0);
        ui.separator();
        ui.add_space(6.0);
        library(ui, state, actions);
        result(ui, &state.settings, "skills.sources");
    };
    group(ui, &mut body);
}

/// `["a", "b"]`, as `config.set` takes a list.
fn toml_list(list: &[String]) -> String {
    format!("[{}]", list.iter().map(|n| format!("\"{n}\"")).collect::<Vec<_>>().join(", "))
}

/// "Your Claude skills": the libraries, off until the user turns them on; then every skill with
/// its kind and marks, searched by name, words and marks.
fn library(ui: &mut egui::Ui, state: &mut UiState, actions: &mut Vec<Action>) {
    let t = TOKENS;
    ui.label(kit::text("Your Claude skills", font::body_strong(), t.text));
    let sources = state.settings.list("skills.sources");
    if sources.is_empty() {
        ui.add(
            egui::Label::new(kit::text(
                "CraftCrew can offer a session the skills you keep for Claude Code and other agents (~/.claude/skills, ~/.agents/skills). \
                 They are only read, and none is given to an agent unless a session chooses it.",
                font::small(),
                t.muted,
            ))
            .wrap(),
        );
        if ui.add(Button::secondary("Look in my skill folders").small()).clicked() {
            let list: Vec<String> = SOURCES.iter().map(|s| (*s).to_owned()).collect();
            actions.push(Action::SetConfig("skills.sources".into(), toml_list(&list)));
        }
        return;
    }
    let view = &mut state.skills_view;
    let Some(found_all) = view.library.as_ref() else {
        ui.label(kit::text("Looking…", font::small(), t.muted));
        return;
    };
    ui.horizontal_wrapped(|ui| {
        for source in &found_all.sources {
            let count = if !source.found {
                "not there".to_owned()
            } else if source.skills == 1 {
                "1 skill".to_owned()
            } else {
                format!("{} skills", source.skills)
            };
            ui.label(kit::text(format!("{} · {count}", source.path), font::small(), t.muted));
        }
        if ui.add(Button::ghost("Stop looking").small()).on_hover_text("Sessions that chose one of these skills go on without it.").clicked() {
            actions.push(Action::SetConfig("skills.sources".into(), "[]".into()));
        }
    });
    search_field(ui, &mut view.search, "craftcrew-skill-library-search", "Search your skills: a name, a word, text, needs programs, API key…");
    let shown = found(found_all, &view.search);
    let text = found_all.skills.iter().filter(|s| s.kind == SkillKind::Text).count();
    egui::ScrollArea::vertical()
        .id_salt("skill-library")
        // Inside the screen's own scroll area the room left is whatever is under the fold: ask
        // for the whole height, and shrink to the rows there are.
        .min_scrolled_height(LIBRARY_MAX_HEIGHT)
        .max_height(LIBRARY_MAX_HEIGHT)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            for skill in &shown {
                ui.horizontal(|ui| {
                    let color = if skill.kind == SkillKind::Text { t.text } else { t.faint };
                    ui.label(kit::text(&skill.id, font::small_strong(), color)).on_hover_text(details(skill));
                    badges(ui, skill);
                    ui.add(egui::Label::new(kit::text(&skill.description, font::small(), t.faint)).truncate()).on_hover_text(details(skill));
                });
            }
        });
    let note = if shown.is_empty() && !found_all.skills.is_empty() {
        "No skill matches.".to_owned()
    } else {
        format!(
            "{} of {} shown; {text} are text. A session chooses a text one under Skills; the others need programs, which a skill may not run.",
            shown.len(),
            found_all.skills.len()
        )
    };
    ui.add(egui::Label::new(kit::text(note, font::small(), t.muted)).wrap());
    for problem in &found_all.problems {
        ui.add(egui::Label::new(kit::text(format!("Not a skill: {problem}"), font::small(), t.faint)).wrap());
    }
}

/// What a session's choice is called in a line: "auto", "1 skill", "3 skills".
pub fn summary(chosen: Option<&[String]>) -> String {
    match chosen {
        None => "auto".to_owned(),
        Some([_]) => "1 skill".to_owned(),
        Some(list) => format!("{} skills", list.len()),
    }
}

/// "Skills · auto" / "Skills · 3".
pub fn chip_label(chosen: Option<&[String]>) -> String {
    match chosen {
        None => "Skills · auto".to_owned(),
        Some(list) => format!("Skills · {}", list.len()),
    }
}

/// The chip that shows or hides a session's skill choices.
pub fn chip(ui: &mut egui::Ui, state: &mut UiState, chosen: Option<&[String]>) {
    if state.sessions.skills.is_none() {
        return;
    }
    let hint = "How-tos the agent gets in the session's folder. Auto: the ones that fit each message. A change counts from the next message.";
    let chip = Chip::new(chip_label(chosen)).selected(state.sessions.skills_open).height(30.0);
    if ui.add(chip).on_hover_text(hint).clicked() {
        state.sessions.skills_open = !state.sessions.skills_open;
        state.sessions.skills_all = false;
    }
}

/// One row of the panel: what a box is for, by the name a choice takes.
struct Row<'a> {
    id: &'a str,
    description: &'a str,
    /// Why the agent gets it without a choice ("always", "with promo-video").
    why: Option<String>,
    /// From a library.
    library: Option<&'a FoundSkill>,
}

/// A session's skills: with no choice, what the message being written would be given and why;
/// with one, the chosen skills; every skill (and the text skills of the libraries) on "Show all".
/// `Some(choice)` when it changed (`None` in it: auto again).
pub fn panel(ui: &mut egui::Ui, state: &mut UiState, chosen: Option<&[String]>) -> Option<Option<Vec<String>>> {
    let t = TOKENS;
    let all: &[SkillInfo] = state.sessions.skills.as_deref()?;
    let key = preview_request(state).to_string();
    let preview = state.skills_view.preview_for(&key);
    let previewed: &[PreviewSkill] = preview.map_or(&[], |p| p.skills.as_slice());
    // The skills the next message gets: the choice, or what fits the message.
    let current: Vec<String> = match chosen {
        Some(list) => list.to_vec(),
        None => previewed.iter().map(|s| s.name.clone()).collect(),
    };
    let every = state.sessions.skills_all;
    let query = if every { state.skills_view.picker_search.clone() } else { String::new() };
    let empty = SkillsFound::default();
    let library = state.skills_view.library.as_ref().unwrap_or(&empty);
    // What the next message gets comes first, in its order: a skill the lists do not have (a
    // library that was turned off, the narrator's own) is still a row, so it can be taken off.
    let mut rows: Vec<Row<'_>> = Vec::new();
    for id in &current {
        let previewed = previewed.iter().find(|p| p.name == *id).filter(|_| chosen.is_none());
        let found = library.skills.iter().find(|s| s.kind == SkillKind::Text && (s.id == *id || s.also.contains(id)));
        let listed = all.iter().find(|s| s.name == *id || id.strip_prefix("builtin:") == Some(s.name.as_str()));
        let description = found
            .map(|s| s.description.as_str())
            .or(listed.map(|s| s.description.as_str()))
            .or(previewed.map(|p| p.description.as_str()))
            .unwrap_or("not found: the agent goes on without it");
        rows.push(Row { id, description, why: previewed.map(|p| p.why.label()), library: found });
    }
    if every {
        for skill in all {
            if !current.iter().any(|c| *c == skill.name || c.strip_prefix("builtin:") == Some(skill.name.as_str())) {
                rows.push(Row { id: &skill.name, description: &skill.description, why: None, library: None });
            }
        }
        for skill in library.skills.iter().filter(|s| s.kind == SkillKind::Text) {
            if !current.iter().any(|c| *c == skill.id || skill.also.contains(c)) {
                rows.push(Row { id: &skill.id, description: &skill.description, why: None, library: Some(skill) });
            }
        }
        rows.retain(|row| matches(&query, &row.library.map_or_else(|| format!("{} {}", row.id, row.description), haystack)));
    }
    let needs_programs = library.skills.iter().filter(|s| s.kind == SkillKind::NeedsPrograms).count();
    let total = all.len() + library.skills.len() - needs_programs;
    let mut changed = None;
    let (mut toggle_all, mut hide) = (false, false);
    // Written back below: the rows still borrow the view here.
    let mut search = query.clone();
    let no_message = state.prompt.text.trim().is_empty();
    kit::inset().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 6.0;
        let note = if chosen.is_some() { CHOSEN_NOTE } else { AUTO_NOTE };
        ui.add(egui::Label::new(kit::text(note, font::small(), t.muted)).wrap());
        if chosen.is_none() && !every {
            let line = match preview {
                Some(p) if no_message => format!("With no message yet: {} of {} skills.", p.skills.len(), p.of),
                Some(p) => format!("For the message you are writing: {} of {} skills.", p.skills.len(), p.of),
                None => "…".to_owned(),
            };
            ui.label(kit::text(line, font::small(), t.faint));
        }
        if every {
            search_field(ui, &mut search, "craftcrew-session-skills-search", "Search skills");
        }
        if all.is_empty() && library.skills.is_empty() {
            ui.label(kit::text("No skills.", font::small(), t.muted));
        }
        egui::ScrollArea::vertical().id_salt("session-skills").max_height(PANEL_MAX_HEIGHT).auto_shrink([false, true]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            for row in &rows {
                ui.horizontal(|ui| {
                    let mut on = current.iter().any(|c| c == row.id);
                    let hover = row.library.map_or_else(|| row.description.to_owned(), details);
                    if kit::checkbox(ui, &mut on, row.id).on_hover_text(hover).changed() {
                        let mut list: Vec<String> = current.iter().filter(|n| *n != row.id).cloned().collect();
                        if on {
                            list.push(row.id.to_owned());
                        }
                        changed = Some(Some(list));
                    }
                    if let Some(why) = &row.why {
                        ui.label(kit::text(why, font::small(), t.muted));
                    }
                    if let Some(skill) = row.library {
                        for flag in &skill.flags {
                            kit::badge_on(ui, if *flag == SkillFlag::ApiKey { Tone::Danger } else { Tone::Warning }, Mark::None, flag.label(), t.bg);
                        }
                    }
                    ui.add(egui::Label::new(kit::text(row.description, font::small(), t.faint)).truncate());
                });
            }
        });
        if every && needs_programs > 0 {
            let line = format!("{needs_programs} of your skills need programs and cannot be chosen (Settings › Skills says why).");
            ui.label(kit::text(line, font::small(), t.faint));
        }
        ui.horizontal(|ui| {
            if chosen.is_some() && ui.add(Button::ghost("Auto").small()).on_hover_text("Back to the skills that fit each message.").clicked() {
                changed = Some(None);
            }
            let label = if every { "Only the ones in use".to_owned() } else { format!("Show all {total}") };
            toggle_all = ui.add(Button::ghost(label).small()).clicked();
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                hide = ui.add(Button::ghost("Hide").small()).clicked();
            });
        });
    });
    state.skills_view.picker_search = search;
    if toggle_all {
        state.sessions.skills_all = !state.sessions.skills_all;
        state.skills_view.picker_search.clear();
    }
    if hide {
        state.sessions.skills_open = false;
        state.sessions.skills_all = false;
    }
    changed
}

/// The sample state's library (`--demo`): what the kinds and marks look like.
fn demo_library() -> SkillsFound {
    let skill = |id: &str, description: &str, kind: SkillKind, reason: Option<&str>, flags: &[SkillFlag], keys: &[&str]| {
        let (source, name) = id.split_once(':').unwrap_or(("claude", id));
        FoundSkill {
            id: id.to_owned(),
            name: name.to_owned(),
            description: description.to_owned(),
            source: source.to_owned(),
            path: format!("~/.{source}/skills/{name}"),
            license: None,
            files: if kind == SkillKind::Text { 2 } else { 14 },
            kind,
            reason: reason.map(str::to_owned),
            flags: flags.to_vec(),
            keys: keys.iter().map(|k| (*k).to_owned()).collect(),
            left_out: Vec::new(),
            installed_as: if name == "ad-creative" { format!("{source}-{name}") } else { name.to_owned() },
            also: Vec::new(),
        }
    };
    let source =
        |id: &str, skills: usize| craftcrew_proto::skills::SkillSource { id: id.to_owned(), path: format!("~/.{id}/skills"), found: true, skills };
    SkillsFound {
        sources: vec![source("claude", 5), source("agents", 1)],
        skills: vec![
            skill("claude:ad-creative", "Ad copy variations for any paid platform.", SkillKind::Text, None, &[], &[]),
            skill("claude:brand-copywriter", "Brand voice and copy rules for every piece.", SkillKind::Text, None, &[], &[]),
            skill(
                "claude:ffmpeg-usage",
                "Recipes for ffmpeg: cut, join, loudness.",
                SkillKind::NeedsPrograms,
                Some("it has files that are not text: scripts/probe.sh"),
                &[],
                &[],
            ),
            skill(
                "claude:hyperframes",
                "HTML to video compositions.",
                SkillKind::NeedsPrograms,
                Some("it has files that are not text: package.json"),
                &[SkillFlag::SignIn, SkillFlag::Telemetry],
                &[],
            ),
            skill("claude:talking-head", "A talking-head video from a script.", SkillKind::Text, None, &[SkillFlag::ApiKey], &["ELEVENLABS_API_KEY"]),
            skill("agents:viral-hook-creator", "Hooks for posts, threads and videos.", SkillKind::Text, None, &[], &[]),
        ],
        problems: Vec::new(),
    }
}

/// The sample state's preview.
fn demo_preview() -> SkillsPreview {
    let skill = |name: &str, description: &str, why: SkillWhy| PreviewSkill { name: name.to_owned(), description: description.to_owned(), why };
    SkillsPreview {
        skills: vec![
            skill("craftcrew-basics", "How to work in the apps through CraftCrew.", SkillWhy::Core),
            skill("brand-kit", "The brand in brand.json.", SkillWhy::Fits),
        ],
        chars: 140,
        budget: 6000,
        of: 3,
        left_out: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_choice_is_named_by_what_the_agent_gets() {
        assert_eq!(chip_label(None), "Skills · auto");
        assert_eq!(chip_label(Some(&["a".into(), "b".into()])), "Skills · 2");
        assert_eq!(chip_label(Some(&[])), "Skills · 0");
        assert_eq!((summary(None), summary(Some(&["a".into()])), summary(Some(&[]))), ("auto".into(), "1 skill".into(), "0 skills".into()));
        assert_eq!(toml_list(&["~/.claude/skills".into(), "x".into()]), "[\"~/.claude/skills\", \"x\"]");
    }

    #[test]
    fn the_library_is_searched_by_name_words_and_marks() {
        let library = demo_library();
        let ids = |q: &str| found(&library, q).iter().map(|s| s.id.as_str()).collect::<Vec<_>>();
        assert_eq!(ids("").len(), 6);
        assert_eq!(ids("hook"), ["agents:viral-hook-creator"]);
        assert_eq!(ids("needs programs"), ["claude:ffmpeg-usage", "claude:hyperframes"]);
        assert_eq!(ids("ELEVENLABS"), ["claude:talking-head"]);
        assert_eq!(ids("api key"), ["claude:talking-head"]);
        assert_eq!(ids("claude: copy"), ["claude:ad-creative", "claude:brand-copywriter"]);
        assert!(ids("no such thing").is_empty());
        assert!(details(&library.skills[2]).contains("Not given to agents: it has files that are not text: scripts/probe.sh."));
        assert!(details(&library.skills[0]).contains("Given as claude-ad-creative"));
    }

    #[test]
    fn a_preview_counts_only_for_its_request() {
        let mut view = SkillsView { asked_preview: Some("a".into()), ..Default::default() };
        view.previewed("a".into(), Some(demo_preview()));
        assert!(view.asked_preview.is_none() && view.preview_for("a").is_some() && view.preview_for("b").is_none());
        // A failed one leaves what was known, and the next request may go.
        view.asked_preview = Some("b".into());
        view.previewed("b".into(), None);
        assert!(view.asked_preview.is_none() && view.preview_for("a").is_some());
    }
}

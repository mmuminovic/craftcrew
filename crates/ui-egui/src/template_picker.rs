//! The composer's prompt templates (`templates.list`): a "Template" button whose popover lists
//! them (a search, a chip per category, each template with its name and when to pick it), and
//! the chosen one as a chip above the controls. With a template the message says what the user
//! wants in their own words; the daemon sends the agent the template's brief with it and adds its
//! skills (`sessions.send {template}`). A template made for phases turns "Plan first" on.

use craftcrew_proto::ipc::TemplateInfo;
use egui::text::{LayoutJob, TextFormat, TextWrapping};
use egui::{Align, Color32, CornerRadius, Frame, Layout, Margin, Rect, RichText, Sense, Stroke, StrokeKind, Vec2, pos2, vec2};

use crate::icons::{self, Icon};
use crate::kit::{self, Button, Chip};
use crate::state::UiState;
use crate::theme::{RADIUS, TOKENS, font, mix};

/// What the button says on hover.
pub const HINT: &str = "Start from a ready brief: pick a template, then write what you want in your own words. The agent shapes your request into the template, fills its fields from your words and the material, and gets the skills it needs.";

/// The popover's width.
const WIDTH: f32 = 460.0;
/// The list's height: at most, and at least on a window too small for it.
const LIST_MAX: f32 = 380.0;
const LIST_MIN: f32 = 120.0;
/// The height of what is under the list: the line, the note (two lines at most) and the buttons.
const FOOTER: f32 = 110.0;

/// The categories in the order of the list (the order the daemon sends).
pub fn categories(all: &[TemplateInfo]) -> Vec<&str> {
    let mut out: Vec<&str> = Vec::new();
    for t in all {
        if !out.contains(&t.category.as_str()) {
            out.push(&t.category);
        }
    }
    out
}

/// The templates of `category` (`None`: all) that contain every word of `query` in their name,
/// category, description, skills or id.
pub fn matching<'a>(all: &'a [TemplateInfo], category: Option<&str>, query: &str) -> Vec<&'a TemplateInfo> {
    let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
    all.iter()
        .filter(|t| category.is_none_or(|c| t.category == c))
        .filter(|t| {
            if words.is_empty() {
                return true;
            }
            let text = format!("{} {} {} {} {}", t.name, t.category, t.description, t.skills.join(" "), t.id).to_lowercase();
            words.iter().all(|w| text.contains(w))
        })
        .collect()
}

/// Choose `id` (or none) for the next message. A template made for phases turns "Plan first" on;
/// what a template turned on goes off again with it (another template, or none), while the user's
/// own "Plan first" stays as they set it.
pub fn choose(state: &mut UiState, id: Option<String>) {
    let phases = id.as_deref().and_then(|id| state.sessions.templates.as_ref()?.iter().find(|t| t.id == id)).is_some_and(|t| t.plan_first);
    if state.prompt.plan_first_by_template {
        state.prompt.plan_first = false;
        state.prompt.plan_first_by_template = false;
    }
    if phases && !state.prompt.plan_first {
        state.prompt.plan_first = true;
        state.prompt.plan_first_by_template = true;
    }
    if id.is_some() {
        // A template shapes work.
        state.prompt.talk = false;
    }
    state.prompt.template = id;
    state.prompt.error = None;
}

/// No template for the next message.
pub fn clear(state: &mut UiState) {
    if state.prompt.template.is_some() {
        choose(state, None);
    }
}

/// The "Template" button and its popover, in the composer's main row. Nothing while the daemon
/// offers no templates.
pub fn button(ui: &mut egui::Ui, state: &mut UiState) {
    let t = TOKENS;
    let Some(count) = state.sessions.templates.as_ref().map(Vec::len).filter(|n| *n > 0) else { return };
    let chosen = state.prompt_template().map(|t| t.name.clone());
    // The chip above the controls names the chosen one in full; here only that one is chosen.
    let label = "Template".to_owned();
    let galley = ui.painter().layout_no_wrap(label.clone(), font::body_strong(), Color32::PLACEHOLDER);
    let w = 10.0 + 16.0 + 8.0 + galley.size().x + 6.0 + 16.0 + 10.0;
    let (rect, response) = ui.allocate_exact_size(vec2(w, 32.0), Sense::click());
    let popup_id = egui::Id::new(POPUP);
    let open = egui::Popup::is_id_open(ui.ctx(), popup_id);
    let name = match &chosen {
        Some(n) => format!("Template: {n}"),
        None => "Template".to_owned(),
    };
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &name));
    let painter = ui.painter();
    let on = chosen.is_some();
    let fill = if open || on {
        mix(t.accent, t.panel, 0.18)
    } else if response.hovered() {
        t.hover
    } else {
        t.raised
    };
    painter.rect_filled(rect, CornerRadius::same(RADIUS), fill);
    painter.rect_stroke(rect, CornerRadius::same(RADIUS), Stroke::new(1.0, if open || on { t.accent } else { t.line_strong }), StrokeKind::Inside);
    let mut x = rect.left() + 10.0;
    icons::paint(
        painter,
        Rect::from_center_size(pos2(x + 8.0, rect.center().y), Vec2::splat(16.0)),
        Icon::Layers,
        if on { t.accent_text } else { t.muted },
        1.6,
    );
    x += 16.0 + 8.0;
    let gw = galley.size().x;
    painter.galley(pos2(x, rect.center().y - galley.size().y / 2.0), galley, t.text);
    x += gw + 6.0;
    let chevron = if open { Icon::ChevronUp } else { Icon::ChevronDown };
    icons::paint(painter, Rect::from_center_size(pos2(x + 8.0, rect.center().y), Vec2::splat(14.0)), chevron, t.muted, 1.6);
    let response = response.on_hover_text(HINT);
    egui::Popup::menu(&response)
        .id(popup_id)
        .align(egui::RectAlign::TOP_START)
        .align_alternatives(&[egui::RectAlign::BOTTOM_START])
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .frame(kit::popup().inner_margin(Margin::same(0)))
        .show(|ui| popover(ui, state, count));
}

/// The id of the composer's template list.
pub const POPUP: &str = "craftcrew-template-picker";
const SEARCH: &str = "craftcrew-template-picker-search";
const CATEGORY: &str = "craftcrew-template-picker-category";

/// Open the composer's template list from elsewhere (the start screen's "All templates"), on
/// `category` (`None`: all), with an empty search.
pub fn open(ctx: &egui::Context, category: Option<String>) {
    ctx.data_mut(|d| {
        d.insert_temp(egui::Id::new(SEARCH), String::new());
        d.insert_temp(egui::Id::new(CATEGORY), category);
    });
    egui::Popup::open_id(ctx, egui::Id::new(POPUP));
}

fn popover(ui: &mut egui::Ui, state: &mut UiState, count: usize) {
    let t = TOKENS;
    ui.set_width(WIDTH);
    ui.spacing_mut().item_spacing.y = 0.0;
    let search_id = egui::Id::new(SEARCH);
    let category_id = egui::Id::new(CATEGORY);
    let mut query: String = ui.data(|d| d.get_temp(search_id)).unwrap_or_default();
    let mut category: Option<String> = ui.data(|d| d.get_temp(category_id)).unwrap_or_default();
    let mut picked: Option<Option<String>> = None;
    let all = state.sessions.templates.clone().unwrap_or_default();
    Frame::NONE.inner_margin(Margin { left: 16, right: 16, top: 14, bottom: 10 }).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 10.0;
        ui.horizontal(|ui| {
            ui.label(kit::text("Templates", font::subheading(), t.text));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(kit::text(format!("{count} ready briefs"), font::small(), t.faint));
            });
        });
        Frame::NONE
            .fill(t.bg)
            .stroke(Stroke::new(1.0, t.line_strong))
            .corner_radius(CornerRadius::same(RADIUS))
            .inner_margin(Margin::symmetric(10, 6))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    icons::show(ui, Icon::Search, 16.0, t.faint);
                    let field = egui::TextEdit::singleline(&mut query)
                        .id_salt("craftcrew-template-picker-search-field")
                        .hint_text(kit::text("Search templates: perfume, UGC, poster, 9:16…", font::body(), t.faint))
                        .frame(egui::Frame::NONE)
                        .font(font::body())
                        .desired_width(f32::INFINITY);
                    if ui.add(field).changed() {
                        ui.data_mut(|d| d.insert_temp(search_id, query.clone()));
                    }
                });
            });
        // A chip per category, with how many it has.
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            if ui.add(Chip::new("All").selected(category.is_none()).height(26.0)).clicked() {
                category = None;
            }
            for c in categories(&all) {
                let n = all.iter().filter(|t| t.category == c).count();
                let on = category.as_deref() == Some(c);
                if ui.add(Chip::new(c).count(n).selected(on).height(26.0)).clicked() {
                    category = if on { None } else { Some(c.to_owned()) };
                }
            }
        });
        ui.data_mut(|d| d.insert_temp(category_id, category.clone()));
        let rows = matching(&all, category.as_deref(), &query);
        // A fixed height: the popover stays where it is while a search or a category changes the
        // list. On a small window, with many categories above it, the list gets what is left, so
        // "Done" stays on screen.
        let above = ui.min_rect().height() + 14.0 + 10.0;
        let room = ui.ctx().content_rect().height() - 16.0 - above - FOOTER;
        let height = room.clamp(LIST_MIN, LIST_MAX);
        egui::ScrollArea::vertical().id_salt("craftcrew-template-picker-list").max_height(height).auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            if rows.is_empty() {
                ui.add_space(8.0);
                ui.label(kit::text("No template matches. Your own go in ~/.craftcrew/templates/<id>.md.", font::small(), t.faint));
                return;
            }
            // Headers while the list has several categories.
            let headers = category.is_none() && query.trim().is_empty();
            let mut last: Option<&str> = None;
            for row in rows {
                if headers && last != Some(row.category.as_str()) {
                    ui.add_space(8.0);
                    ui.label(kit::text(&row.category, font::small_strong(), t.faint));
                    ui.add_space(2.0);
                    last = Some(&row.category);
                }
                let on = state.prompt.template.as_deref() == Some(row.id.as_str());
                if template_row(ui, row, on).clicked() {
                    picked = Some(if on { None } else { Some(row.id.clone()) });
                }
            }
        });
    });
    let line = ui.available_rect_before_wrap();
    ui.painter().hline(line.x_range(), line.top(), Stroke::new(1.0, t.line_strong));
    Frame::NONE.inner_margin(Margin { left: 16, right: 12, top: 10, bottom: 12 }).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 8.0;
        let note = match state.prompt_template() {
            Some(chosen) => format!("{}: write what you want, and the agent shapes it into this brief.", chosen.name),
            None => "Pick one, then write what you want: the agent shapes it into the template.".to_owned(),
        };
        ui.add(egui::Label::new(kit::text(note, font::small(), t.faint)).wrap());
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.add(Button::primary("Done").small()).clicked() {
                    ui.close();
                }
                if ui.add_enabled(state.prompt.template.is_some(), Button::ghost("No template").small()).clicked() {
                    picked = Some(None);
                }
            });
        });
    });
    if let Some(choice) = picked {
        let close = choice.is_some();
        choose(state, choice);
        if close {
            ui.close();
        }
    }
}

/// One template in the list: its name and, under it, when to pick it (cut to one line; all of it
/// on hover, with its skills and fields).
pub(crate) fn template_row(ui: &mut egui::Ui, row: &TemplateInfo, on: bool) -> egui::Response {
    let t = TOKENS;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 48.0), Sense::hover());
    // The same template may be listed twice in a frame (the start screen and the open list).
    let response = ui.interact(rect, ui.id().with(("craftcrew-template-row", &row.id)), Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, on, &row.name));
    let painter = ui.painter();
    if on {
        painter.rect_filled(rect.expand2(vec2(6.0, 0.0)), CornerRadius::same(RADIUS), mix(t.accent, t.panel, 0.16));
    } else if response.hovered() {
        painter.rect_filled(rect.expand2(vec2(6.0, 0.0)), CornerRadius::same(RADIUS), t.hover);
    }
    let right = if on { 28.0 } else { 6.0 };
    let width = (rect.width() - 8.0 - right).max(40.0);
    let line = |text: &str, font: egui::FontId, color: Color32| {
        let mut job = LayoutJob::default();
        job.append(text, 0.0, TextFormat { font_id: font, color, ..TextFormat::default() });
        job.wrap = TextWrapping::truncate_at_width(width);
        job
    };
    let name = painter.layout_job(line(&row.name, font::body_strong(), t.text));
    painter.galley(pos2(rect.left() + 4.0, rect.top() + 6.0), name, t.text);
    let mut about = row.description.clone();
    if !row.builtin {
        about = format!("Yours · {about}");
    }
    let about = painter.layout_job(line(&about, font::small(), t.faint));
    painter.galley(pos2(rect.left() + 4.0, rect.top() + 27.0), about, t.faint);
    if on {
        icons::paint(painter, Rect::from_center_size(pos2(rect.right() - 14.0, rect.center().y), Vec2::splat(16.0)), Icon::Check, t.accent_text, 2.0);
    }
    response.on_hover_ui(|ui| details(ui, row))
}

/// A template's description, skills and fields (the row's and the chip's hover).
fn details(ui: &mut egui::Ui, row: &TemplateInfo) {
    let t = TOKENS;
    ui.set_max_width(360.0);
    ui.spacing_mut().item_spacing.y = 6.0;
    ui.label(kit::text(&row.name, font::body_strong(), t.text));
    if !row.description.is_empty() {
        ui.add(egui::Label::new(kit::text(&row.description, font::small(), t.muted)).wrap());
    }
    if !row.skills.is_empty() {
        ui.add(egui::Label::new(kit::text(format!("Skills: {}", row.skills.join(", ")), font::small(), t.faint)).wrap());
    }
    if !row.fields.is_empty() {
        let fields: Vec<String> = row.fields.iter().take(12).map(|f| f.to_lowercase().replace('_', " ")).collect();
        let more = if row.fields.len() > 12 { ", …" } else { "" };
        ui.add(egui::Label::new(kit::text(format!("Filled from your request: {}{more}", fields.join(", ")), font::small(), t.faint)).wrap());
    }
    if row.plan_first {
        ui.label(kit::text("Works in phases: turns Plan first on.", font::small(), t.faint));
    }
    if row.generator {
        // The daemon's own words, by what this computer can generate; an older daemon sends none.
        let note = row.generator_note.as_deref().unwrap_or(GENERATOR_NOTE);
        ui.add(egui::Label::new(kit::text(note, font::small(), crate::kit::Tone::Warning.color())).wrap());
    }
}

/// Said of a template whose brief has prompts for an AI image or video tool when the daemon
/// does not say it itself (`TemplateInfo.generator_note`: with a picture generator on this
/// computer, only the clips and the music are the user's to make).
pub const GENERATOR_NOTE: &str =
    "Needs your AI image or video tool: CraftCrew writes the prompts and builds the rest in the apps, it makes no picture or video from a prompt.";

/// The chosen template as a chip above the controls ("Template: <name> ×"), its details on hover.
pub fn chip(ui: &mut egui::Ui, state: &mut UiState) {
    let t = TOKENS;
    let Some(row) = state.prompt_template().cloned() else { return };
    let mut remove = false;
    Frame::NONE
        .fill(mix(t.accent, t.panel, 0.14))
        .stroke(Stroke::new(1.0, mix(t.accent, t.bg, 0.55)))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(Margin { left: 10, right: 4, top: 2, bottom: 2 })
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                icons::show(ui, Icon::Layers, 14.0, t.accent_text);
                ui.label(kit::text(format!("Template: {}", row.name), font::small_strong(), t.text)).on_hover_ui(|ui| details(ui, &row));
                let x = ui
                    .add(egui::Button::new(RichText::new("×").size(14.0).color(t.muted)).frame(false))
                    .on_hover_text("No template: the session's work goes without it from the next message on");
                if x.clicked() {
                    remove = true;
                }
            });
        });
    if remove {
        choose(state, None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn template(id: &str, name: &str, category: &str, plan_first: bool) -> TemplateInfo {
        TemplateInfo {
            generator: false,
            generator_note: None,
            id: id.into(),
            name: name.into(),
            category: category.into(),
            description: format!("About {name}."),
            skills: vec!["spec-ad".into()],
            plan_first,
            builtin: true,
            fields: vec!["PRODUCT".into()],
            body: None,
        }
    }

    #[test]
    fn categories_keep_their_order_and_a_search_needs_every_word() {
        let all = vec![
            template("spec-hero", "Hero reveal (15 s)", "Spec ad", false),
            template("ugc-review", "Honest review", "UGC video", false),
            template("spec-perfume", "Perfume film (30 s)", "Spec ad", false),
            template("campaign-launch", "App launch", "Full campaigns", true),
        ];
        assert_eq!(categories(&all), ["Spec ad", "UGC video", "Full campaigns"]);
        let ids = |v: Vec<&TemplateInfo>| v.into_iter().map(|t| t.id.as_str()).collect::<Vec<_>>().join(" ");
        assert_eq!(ids(matching(&all, Some("Spec ad"), "")), "spec-hero spec-perfume");
        assert_eq!(ids(matching(&all, None, "PERFUME 30")), "spec-perfume");
        assert_eq!(ids(matching(&all, None, "spec-ad")), "spec-hero ugc-review spec-perfume campaign-launch");
        assert_eq!(ids(matching(&all, Some("UGC video"), "perfume")), "");
    }

    #[test]
    fn a_template_for_phases_turns_plan_first_on() {
        let mut state = UiState::default();
        state.sessions.templates =
            Some(vec![template("spec-hero", "Hero", "Spec ad", false), template("campaign-launch", "Launch", "Full campaigns", true)]);
        choose(&mut state, Some("spec-hero".into()));
        assert!(!state.prompt.plan_first);
        assert_eq!(state.prompt_template().map(|t| t.name.as_str()), Some("Hero"));
        choose(&mut state, Some("campaign-launch".into()));
        assert!(state.prompt.plan_first);
        // What the template turned on goes off with it: a small job after it is not planned.
        choose(&mut state, Some("spec-hero".into()));
        assert!(!state.prompt.plan_first && !state.prompt.plan_first_by_template);
        choose(&mut state, Some("campaign-launch".into()));
        choose(&mut state, None);
        assert_eq!(state.prompt.template, None);
        assert!(!state.prompt.plan_first);
        // The user's own Plan first stays, whatever template comes and goes.
        state.prompt.plan_first = true;
        choose(&mut state, Some("campaign-launch".into()));
        clear(&mut state);
        assert!(state.prompt.plan_first, "turning it off is the user's choice");
        // A template shapes work: no "Talk only" with it.
        state.prompt.talk = true;
        choose(&mut state, Some("spec-hero".into()));
        assert!(!state.prompt.talk);
    }
}

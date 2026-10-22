//! Picking an agent's model and effort from what its CLI offers (`agents.models`, kept in
//! `UiState::catalogs`): the prompt bar's pickers and the defaults in Settings › Subscriptions
//! share them. "Default" (no value) leaves the choice to `[agents.<agent>]`, then the CLI.
//!
//! The catalog is asked for the first time a list is opened (`UiState::want_models`), not on every
//! frame; a CLI that is missing shows its error inside the list, and only "Default" is offered.

use craftcrew_proto::AgentKind;
use craftcrew_proto::ipc::AgentModels;
use egui::RichText;

use crate::state::Catalog;
use crate::theme::TOKENS;
use crate::voice_picker::LIST_MAX;

/// The width of a closed picker in the prompt bar.
pub const COMPACT_WIDTH: f32 = 150.0;

/// The efforts `model` takes: its own; the agent's for a model the list does not name (or none
/// chosen); `None` when it takes none (a Gemini slug with its effort in its name: no picker).
pub fn efforts_for(catalog: &AgentModels, model: Option<&str>) -> Option<Vec<String>> {
    match model.and_then(|m| catalog.models.iter().find(|x| x.id == m)) {
        Some(m) if m.efforts.is_empty() => None,
        Some(m) => Some(m.efforts.clone()),
        None => Some(catalog.efforts.clone()),
    }
}

/// The effort the CLI uses for `model` when none is given, if it says.
pub fn default_effort(catalog: &AgentModels, model: Option<&str>) -> Option<String> {
    match model.and_then(|m| catalog.models.iter().find(|x| x.id == m)) {
        Some(m) => m.default_effort.clone(),
        None => catalog.default_effort.clone(),
    }
}

/// A model's name as the list shows it (`GPT-6.1-Sol`), or the id itself.
pub fn model_name(catalog: Option<&AgentModels>, id: &str) -> String {
    catalog.and_then(|c| c.models.iter().find(|m| m.id == id)).map_or_else(|| id.to_owned(), |m| m.name.clone())
}

/// Whether `id` is a model the catalog lists.
pub fn listed(catalog: Option<&AgentModels>, id: &str) -> bool {
    catalog.is_some_and(|c| c.models.iter().any(|m| m.id == id))
}

/// What a picker answers this frame.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Picked {
    /// The list was opened: its catalog is needed.
    pub opened: bool,
    /// `Some(None)`: "Default"; `Some(Some(v))`: `v`.
    pub value: Option<Option<String>>,
    /// "Other…" (a full model name, Claude only).
    pub other: bool,
}

/// The closed picker: a button as `PermissionSelect`'s ("Opus  ⏷"), whose list opens above it
/// (the prompt bar sits at the bottom of the window), or below when there is no room.
///
/// egui sizes a popup once, when it opens; a list opened while its catalog was loading would keep
/// that small size and spill off the window once the models come. So the list's id says whether
/// the catalog is `ready`, and an open list is opened again, measured anew, when it gets ready.
fn picker<R>(ui: &mut egui::Ui, id: &str, text: &str, width: f32, hover: &str, ready: bool, list: impl FnOnce(&mut egui::Ui) -> R) -> Option<R> {
    let response = select_button(ui, text, width, 32.0).on_hover_text(hover);
    let popup_id = ui.id().with(("model-picker", id, ready));
    let before = ui.id().with(("model-picker", id, !ready));
    if ready && egui::Popup::is_id_open(ui.ctx(), before) {
        egui::Popup::close_id(ui.ctx(), before);
        egui::Popup::open_id(ui.ctx(), popup_id);
    }
    egui::Popup::menu(&response)
        .id(popup_id)
        .align(egui::RectAlign::TOP_START)
        .align_alternatives(&[egui::RectAlign::BOTTOM_START, egui::RectAlign::TOP_END, egui::RectAlign::BOTTOM_END])
        .show(|ui| {
            ui.set_min_width(width.max(180.0));
            egui::ScrollArea::vertical().max_height(320.0).show(ui, list).inner
        })
        .map(|r| r.inner)
}

/// A closed select in the style guide's look: `raised`, a border, the text cut to `width`, a
/// chevron. Its name for the tests and screen readers stays "<text>  ⏷".
pub fn select_button(ui: &mut egui::Ui, text: &str, width: f32, height: f32) -> egui::Response {
    use egui::{Color32, CornerRadius, Rect, Sense, Stroke, StrokeKind, Vec2, pos2, vec2};
    let t = TOKENS;
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    let enabled = ui.is_enabled();
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, format!("{text}  ⏷")));
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let open = egui::Popup::is_any_open(ui.ctx()) && response.hovered();
        painter.rect_filled(rect, CornerRadius::same(crate::theme::RADIUS), if response.hovered() || open { t.hover } else { t.raised });
        painter.rect_stroke(rect, CornerRadius::same(crate::theme::RADIUS), Stroke::new(1.0, t.line_strong), StrokeKind::Inside);
        let room = (width - 12.0 - 26.0).max(10.0);
        let mut galley = painter.layout_no_wrap(text.to_owned(), crate::theme::font::small_strong(), Color32::PLACEHOLDER);
        if galley.size().x > room {
            // Cut to fit, with an ellipsis.
            let mut job = egui::text::LayoutJob::single_section(
                text.to_owned(),
                egui::TextFormat::simple(crate::theme::font::small_strong(), Color32::PLACEHOLDER),
            );
            job.wrap = egui::text::TextWrapping::truncate_at_width(room);
            galley = ui.fonts_mut(|f| f.layout_job(job));
        }
        painter.galley(pos2(rect.left() + 12.0, rect.center().y - galley.size().y / 2.0), galley, if enabled { t.text } else { t.faint });
        crate::icons::paint(
            painter,
            Rect::from_center_size(pos2(rect.right() - 16.0, rect.center().y), Vec2::splat(14.0)),
            crate::icons::Icon::ChevronDown,
            t.faint,
            1.6,
        );
    }
    response
}

/// The model list of `agent`: "Default (<default_label>)", the catalog's models (name, the id on
/// hover), and for Claude "Other…" for a full name. A catalog that is loading or failed says so in
/// the list.
pub fn model_combo(
    ui: &mut egui::Ui,
    id: &str,
    agent: AgentKind,
    catalog: Option<&Catalog>,
    current: Option<&str>,
    default_label: &str,
    width: f32,
) -> Picked {
    let t = TOKENS;
    let loaded = match catalog {
        Some(Catalog::Loaded(c)) => Some(c),
        _ => None,
    };
    let selected = current.map_or_else(|| format!("Default ({default_label})"), |m| model_name(loaded, m));
    let hover = format!("{}'s model (`craftcrew agents models`)", crate::state::agent_name(agent));
    let ready = !matches!(catalog, None | Some(Catalog::Loading));
    picker(ui, id, &selected, width, &hover, ready, |ui| {
        let mut picked = Picked { opened: true, ..Picked::default() };
        if ui.selectable_label(current.is_none(), format!("Default ({default_label})")).clicked() {
            picked.value = Some(None);
        }
        match catalog {
            None | Some(Catalog::Loading) => {
                ui.label(RichText::new("Loading models…").size(11.5).color(t.muted));
            }
            Some(Catalog::Failed(e)) => {
                ui.label(RichText::new(format!("{e} — `craftcrew doctor`")).size(11.5).color(t.warn));
            }
            Some(Catalog::Loaded(c)) => {
                if let Some(e) = &c.error {
                    ui.label(RichText::new(format!("{e} — `craftcrew doctor`")).size(11.5).color(t.warn));
                }
                for (n, m) in c.models.iter().enumerate() {
                    if n == LIST_MAX {
                        break;
                    }
                    if ui.selectable_label(current == Some(m.id.as_str()), &m.name).on_hover_text(&m.id).clicked() {
                        picked.value = Some(Some(m.id.clone()));
                    }
                }
            }
        }
        if agent == AgentKind::Claude {
            let custom = current.is_some_and(|m| !listed(loaded, m));
            if ui.selectable_label(custom, "Other…").on_hover_text("A full model name, e.g. claude-opus-4-6-20260101").clicked() {
                picked.other = true;
            }
        }
        picked
    })
    .unwrap_or_default()
}

/// The effort list: "Default (<default_label>)", then `efforts`, the CLI's default for the model
/// marked "(default)".
/// `ready`: the efforts come from a loaded catalog (see [`picker`]).
#[allow(clippy::too_many_arguments)]
pub fn effort_combo(
    ui: &mut egui::Ui,
    id: &str,
    efforts: &[String],
    cli_default: Option<&str>,
    current: Option<&str>,
    default_label: &str,
    width: f32,
    ready: bool,
) -> Picked {
    let label = |e: &str| if Some(e) == cli_default { format!("{e} (default)") } else { e.to_owned() };
    let selected = format!("Effort: {}", current.map_or_else(|| format!("Default ({default_label})"), str::to_owned));
    picker(ui, id, &selected, width, "How hard the model thinks: more effort is slower and uses more of the plan", ready, |ui| {
        let mut picked = Picked { opened: true, ..Picked::default() };
        if ui.selectable_label(current.is_none(), format!("Default ({default_label})")).clicked() {
            picked.value = Some(None);
        }
        for e in efforts {
            if ui.selectable_label(current == Some(e.as_str()), label(e)).clicked() {
                picked.value = Some(Some(e.clone()));
            }
        }
        picked
    })
    .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use craftcrew_proto::ipc::{AgentModel, CatalogSource};

    use super::*;

    fn catalog() -> AgentModels {
        let model = |id: &str, efforts: &[&str], default: Option<&str>| AgentModel {
            id: id.into(),
            name: id.to_uppercase(),
            efforts: efforts.iter().map(|e| (*e).to_owned()).collect(),
            default_effort: default.map(str::to_owned),
        };
        AgentModels {
            agent: AgentKind::Gemini,
            models: vec![model("gemini-3.8-flash-high", &[], None), model("claude-sonnet-4-6", &["low", "max"], Some("low"))],
            efforts: vec!["low".into(), "medium".into(), "max".into()],
            default_effort: None,
            source: CatalogSource::Cli,
            cli_version: None,
            error: None,
        }
    }

    #[test]
    fn efforts_of_a_model() {
        let c = catalog();
        assert_eq!(efforts_for(&c, Some("gemini-3.8-flash-high")), None, "the effort is in its name");
        assert_eq!(efforts_for(&c, Some("claude-sonnet-4-6")), Some(vec!["low".into(), "max".into()]));
        assert_eq!(efforts_for(&c, Some("not-listed")), Some(c.efforts.clone()), "the agent's");
        assert_eq!(efforts_for(&c, None), Some(c.efforts.clone()));
        assert_eq!(default_effort(&c, Some("claude-sonnet-4-6")).as_deref(), Some("low"));
        assert_eq!(model_name(Some(&c), "claude-sonnet-4-6"), "CLAUDE-SONNET-4-6");
        assert_eq!(model_name(None, "x"), "x");
    }
}

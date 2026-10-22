//! `PermissionSelect`: the choice of a permission mode, the same in the prompt bar, Transfer,
//! Recipes and Settings. The names are `PermissionMode::label()`; "Dangerously skip permissions" is
//! red with a warning icon and says what it hands the agent CLIs.

use craftcrew_proto::PermissionMode;
use egui::{Color32, CornerRadius, Rect, Sense, Stroke, StrokeKind, Vec2, pos2, vec2};

use crate::icons::{self, Icon};
use crate::theme::{RADIUS, TOKENS, font, mix};

/// What dangerous mode means, on hover.
pub const DANGEROUS_TOOLTIP: &str =
    "Claude: `--dangerously-skip-permissions`, Codex: `--dangerously-bypass-approvals-and-sandbox`; the apps ask nothing.";

/// The modes in the order they are offered.
pub const MODES: [PermissionMode; 4] = [PermissionMode::Read, PermissionMode::Standard, PermissionMode::Auto, PermissionMode::Dangerous];

/// A button showing `mode` like the style guide's select (red when dangerous, with its warning
/// icon); its menu changes it. `changed()` on the response when it did.
pub fn permission_select(ui: &mut egui::Ui, id_salt: &str, mode: &mut PermissionMode) -> egui::Response {
    permission_select_sized(ui, id_salt, mode, None)
}

/// [`permission_select`] of a fixed `width`.
pub fn permission_select_sized(ui: &mut egui::Ui, id_salt: &str, mode: &mut PermissionMode, width: Option<f32>) -> egui::Response {
    let t = TOKENS;
    let dangerous = mode.is_dangerous();
    let text = mode.label();
    let galley = ui.painter().layout_no_wrap(text.to_owned(), if dangerous { font::body_strong() } else { font::body() }, Color32::PLACEHOLDER);
    let lead = if dangerous { 24.0 } else { 0.0 };
    let w = width.unwrap_or(12.0 + lead + galley.size().x + 12.0 + 20.0);
    let (rect, response) = ui.allocate_exact_size(vec2(w, 32.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), text));
    let painter = ui.painter();
    let (fill, stroke, color) = if dangerous {
        (mix(t.danger, t.raised, 0.1), mix(t.danger, t.bg, 0.55), mix(t.danger, Color32::WHITE, 0.65))
    } else {
        (if response.hovered() { t.hover } else { t.raised }, t.line_strong, t.text)
    };
    painter.rect_filled(rect, CornerRadius::same(RADIUS), fill);
    painter.rect_stroke(rect, CornerRadius::same(RADIUS), Stroke::new(1.0, stroke), StrokeKind::Inside);
    let mut x = rect.left() + 12.0;
    if dangerous {
        icons::paint(painter, Rect::from_center_size(pos2(x + 8.0, rect.center().y), Vec2::splat(16.0)), Icon::Alert, t.danger, 1.6);
        x += lead;
    }
    painter.galley(pos2(x, rect.center().y - galley.size().y / 2.0), galley, color);
    icons::paint(painter, Rect::from_center_size(pos2(rect.right() - 18.0, rect.center().y), Vec2::splat(16.0)), Icon::ChevronDown, t.faint, 1.6);
    let mut response = if dangerous { response.on_hover_text(DANGEROUS_TOOLTIP) } else { response.on_hover_text(mode.description()) };
    let mut changed = false;
    egui::Popup::menu(&response).id(ui.id().with(("permission-select", id_salt))).show(|ui| {
        ui.set_min_width(w.max(300.0));
        for option in MODES {
            let selected = *mode == option;
            let (rect, item) = ui.allocate_exact_size(vec2(ui.available_width(), 44.0), Sense::click());
            item.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selected, option.label()));
            if item.hovered() || selected {
                ui.painter().rect_filled(rect, CornerRadius::same(RADIUS), if selected { mix(t.accent, t.raised, 0.18) } else { t.hover });
            }
            let color = if option.is_dangerous() { t.danger } else { t.text };
            ui.painter().text(rect.left_top() + vec2(10.0, 7.0), egui::Align2::LEFT_TOP, option.label(), font::body_strong(), color);
            ui.painter().text(
                rect.left_bottom() + vec2(10.0, -7.0),
                egui::Align2::LEFT_BOTTOM,
                crate::kit::middle_truncate(option.description(), 52),
                font::caption_regular(),
                t.faint,
            );
            if selected {
                icons::paint(
                    ui.painter(),
                    Rect::from_center_size(rect.right_center() - vec2(16.0, 0.0), Vec2::splat(14.0)),
                    Icon::Check,
                    t.accent_hover,
                    2.0,
                );
            }
            let item = if option.is_dangerous() { item.on_hover_text(DANGEROUS_TOOLTIP) } else { item.on_hover_text(option.description()) };
            if item.clicked() && !selected {
                *mode = option;
                changed = true;
                ui.close();
            }
        }
    });
    if changed {
        response.mark_changed();
    }
    response
}

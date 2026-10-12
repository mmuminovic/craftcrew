//! `DangerBadge`: the red „SKIP PERMISSIONS“ pill, wherever an agent works in dangerous mode (the
//! top bar with how many, each card, each task). Always the same look, always with what it means
//! on hover.

use egui::{Color32, CornerRadius, FontId, Frame, Margin, RichText, Stroke};

use crate::permission_select::DANGEROUS_TOOLTIP;
use crate::theme::TOKENS;

pub const SKIP: &str = "SKIP PERMISSIONS";

/// The text of the badge: „SKIP PERMISSIONS“, or „SKIP PERMISSIONS · 2“ with a count.
pub fn text(count: Option<usize>) -> String {
    count.map_or_else(|| SKIP.to_owned(), |n| format!("{SKIP} · {n}"))
}

/// The badge as a widget.
pub fn danger_badge(ui: &mut egui::Ui, count: Option<usize>) -> egui::Response {
    let t = TOKENS;
    Frame::NONE
        .fill(t.danger.gamma_multiply(0.16))
        .stroke(Stroke::new(1.0, t.danger.gamma_multiply(0.7)))
        .corner_radius(CornerRadius::same(255))
        .inner_margin(Margin::symmetric(8, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(text(count)).size(11.0).strong().color(t.danger));
        })
        .response
        .on_hover_text(DANGEROUS_TOOLTIP)
}

/// The badge painted at `right_center` (rows drawn with a painter, like the task list); returns
/// its width.
pub fn paint(painter: &egui::Painter, right_center: egui::Pos2) -> f32 {
    let t = TOKENS;
    let galley = painter.layout_no_wrap(SKIP.to_owned(), FontId::proportional(9.5), t.danger);
    let size = galley.size() + egui::vec2(10.0, 4.0);
    let rect = egui::Rect::from_min_size(right_center - egui::vec2(size.x, size.y / 2.0), size);
    painter.rect(
        rect,
        CornerRadius::same(255),
        t.danger.gamma_multiply(0.16),
        Stroke::new(1.0, t.danger.gamma_multiply(0.7)),
        egui::StrokeKind::Inside,
    );
    painter.galley(rect.center() - galley.size() / 2.0, galley, Color32::PLACEHOLDER);
    size.x
}

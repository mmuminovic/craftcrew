//! `DangerBadge`: "Skip permissions" in red, wherever an agent works in dangerous mode (an app's
//! card, a task's details, the audit). Always the same look, always with what it means on hover. In
//! lists drawn with a painter it is a small red warning icon ([`paint`]), as the redesign has it.

use egui::{Rect, Vec2};

use crate::icons::{self, Icon};
use crate::kit::{self, Mark, Tone};
use crate::permission_select::DANGEROUS_TOOLTIP;
use crate::theme::TOKENS;

pub const SKIP: &str = "Skip permissions";

/// The text of the badge: "Skip permissions", or "Skip permissions · 2" with a count.
pub fn text(count: Option<usize>) -> String {
    count.map_or_else(|| SKIP.to_owned(), |n| format!("{SKIP} · {n}"))
}

/// The badge as a widget.
pub fn danger_badge(ui: &mut egui::Ui, count: Option<usize>) -> egui::Response {
    kit::badge(ui, Tone::Danger, Mark::Icon(Icon::Alert), text(count)).on_hover_text(DANGEROUS_TOOLTIP)
}

/// The warning icon painted with its left side at `left_center` (rows drawn with a painter, like
/// the task list); returns its width.
pub fn paint(painter: &egui::Painter, left_center: egui::Pos2) -> f32 {
    let rect = Rect::from_min_size(left_center - egui::vec2(0.0, 8.0), Vec2::splat(16.0));
    icons::paint(painter, rect, Icon::Alert, TOKENS.danger, 1.6);
    16.0
}

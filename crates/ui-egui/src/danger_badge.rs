//! `DangerBadge`: "Skip permissions" in red, wherever an agent works in dangerous mode (an app's
//! card, a task's details, the audit). Always the same look, always with what it means on hover. In
//! lists drawn with a painter it is a small red warning icon ([`paint`]), as the redesign has it.

use egui::{Rect, Vec2};

use crate::icons::{self, Icon};
use crate::kit::{self, Mark, Tone};
use crate::permission_select::DANGEROUS_TOOLTIP;
use crate::theme::TOKENS;

pub const SKIP: &str = "Skip permissions";

/// The tone of "Dangerously skip permissions" wherever the window shows it: red, the colour kept
/// for what destroys (`theme.rs`). Not amber in one place and red in the next.
pub const TONE: Tone = Tone::Danger;

/// The colours of that mode, for what is drawn with a painter: one place to change them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// Behind a chip or a pill.
    pub fill: egui::Color32,
    /// Its outline.
    pub stroke: egui::Color32,
    /// Words.
    pub text: egui::Color32,
    /// The warning icon, and words on a raised surface.
    pub strong: egui::Color32,
}

/// [`Look`] from the theme's danger tokens.
pub fn look() -> Look {
    let t = TOKENS;
    Look { fill: t.danger_soft, stroke: crate::theme::mix(t.danger, t.bg, 0.45), text: t.danger_text, strong: t.danger }
}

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
    icons::paint(painter, rect, Icon::Alert, look().strong, 1.6);
    16.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skip_permissions_is_red_from_one_place() {
        let t = TOKENS;
        assert_eq!(TONE, Tone::Danger);
        assert_eq!(look(), Look { fill: t.danger_soft, stroke: crate::theme::mix(t.danger, t.bg, 0.45), text: t.danger_text, strong: t.danger });
        assert_ne!(look().text, t.warn_text);
        // No screen colours the mode itself: a line of code that speaks of the dangerous mode has
        // no amber and no red token of its own in it, only this module's look.
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut found = Vec::new();
        for entry in std::fs::read_dir(&src).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|e| e != "rs") || path.file_name().is_some_and(|n| n == "danger_badge.rs") {
                continue;
            }
            for (n, line) in std::fs::read_to_string(&path).unwrap().lines().enumerate() {
                let code = line.split("//").next().unwrap_or_default().to_lowercase();
                let colours = ["t.warn", "tone::warning", "t.danger", "tokens.danger", "tokens.warn"];
                if code.contains("dangerous") && colours.iter().any(|c| code.contains(c)) {
                    found.push(format!("{}:{}: {}", path.display(), n + 1, line.trim()));
                }
            }
        }
        assert!(found.is_empty(), "these take the colour from danger_badge::look():\n{}", found.join("\n"));
    }
}

//! `PermissionSelect`: the choice of a permission mode, the same in the prompt bar, Transfer and
//! Recipes. The names are `PermissionMode::label_sr()`; „Dangerously skip permissions“ is red
//! and says what it hands the agent CLIs.

use egui::{CornerRadius, RichText, Stroke};
use orkestar_proto::PermissionMode;

use crate::theme::TOKENS;

/// What dangerous mode means, on hover.
pub const DANGEROUS_TOOLTIP: &str =
    "Claude: `--dangerously-skip-permissions`, Codex: `--dangerously-bypass-approvals-and-sandbox`; u aplikacijama se ništa ne pita.";

/// The modes in the order they are offered.
pub const MODES: [PermissionMode; 4] = [PermissionMode::Read, PermissionMode::Standard, PermissionMode::Auto, PermissionMode::Dangerous];

fn label(mode: PermissionMode, text: &str, size: f32) -> RichText {
    let text = RichText::new(text).size(size);
    if mode.is_dangerous() { text.color(TOKENS.danger).strong() } else { text.color(TOKENS.text) }
}

/// A button showing `mode`; its menu changes it. `changed()` on the response when it did.
pub fn permission_select(ui: &mut egui::Ui, id_salt: &str, mode: &mut PermissionMode) -> egui::Response {
    let t = TOKENS;
    let dangerous = mode.is_dangerous();
    let button = egui::Button::new(label(*mode, &format!("{}  ⏷", mode.label_sr()), 13.0))
        .fill(t.raised)
        .stroke(Stroke::new(1.0, if dangerous { t.danger } else { t.line }))
        .corner_radius(CornerRadius::same(7))
        .wrap_mode(egui::TextWrapMode::Extend);
    let mut response = ui.add(button);
    response = if dangerous { response.on_hover_text(DANGEROUS_TOOLTIP) } else { response.on_hover_text(mode.description_sr()) };
    let mut changed = false;
    egui::Popup::menu(&response).id(ui.id().with(("permission-select", id_salt))).show(|ui| {
        ui.set_min_width(280.0);
        for option in MODES {
            let text = label(option, option.label_sr(), 13.0);
            let mut item = ui.add(egui::Button::selectable(*mode == option, text).wrap_mode(egui::TextWrapMode::Extend));
            item = if option.is_dangerous() { item.on_hover_text(DANGEROUS_TOOLTIP) } else { item.on_hover_text(option.description_sr()) };
            ui.label(RichText::new(option.description_sr()).size(11.0).color(t.muted));
            if item.clicked() && *mode != option {
                *mode = option;
                changed = true;
            }
            ui.add_space(2.0);
        }
    });
    if changed {
        response.mark_changed();
    }
    response
}

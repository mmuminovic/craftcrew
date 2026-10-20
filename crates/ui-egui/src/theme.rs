//! Design tokens (the window of the sketch, https://claude.ai/artifact/HN8PgRUxtcBiDSzCi9NHeB:
//! `--w-*`) and the egui style, set the way the Craft apps set theirs: egui's dark visuals, the
//! widget states colored through `craft_ui::theme::WidgetPalette`.

use egui::{Color32, CornerRadius, FontFamily, FontId, Stroke, TextStyle, Visuals};

/// All colors the UI uses. Never hard-code a color in a widget.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tokens {
    /// Behind the screens.
    pub bg: Color32,
    /// Top bar, left menu, cards.
    pub panel: Color32,
    /// Raised: the selected menu item, buttons.
    pub raised: Color32,
    pub line: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
    pub ok: Color32,
    pub warn: Color32,
    pub danger: Color32,
    pub claude: Color32,
    pub codex: Color32,
    pub gemini: Color32,
}

pub const TOKENS: Tokens = Tokens {
    bg: Color32::from_rgb(0x14, 0x16, 0x19),
    panel: Color32::from_rgb(0x1b, 0x1e, 0x22),
    raised: Color32::from_rgb(0x24, 0x28, 0x2d),
    line: Color32::from_rgb(0x2f, 0x34, 0x3b),
    text: Color32::from_rgb(0xe3, 0xe6, 0xea),
    muted: Color32::from_rgb(0x8b, 0x93, 0x9d),
    accent: Color32::from_rgb(0x5d, 0x9d, 0xf0),
    on_accent: Color32::from_rgb(0x0b, 0x14, 0x24),
    ok: Color32::from_rgb(0x62, 0xc2, 0x83),
    warn: Color32::from_rgb(0xd8, 0xa7, 0x48),
    danger: Color32::from_rgb(0xec, 0x5d, 0x55),
    claude: Color32::from_rgb(0xe5, 0x9d, 0x66),
    codex: Color32::from_rgb(0x5f, 0xc8, 0xcd),
    gemini: Color32::from_rgb(0x7b, 0x9c, 0xf2),
};

/// Corner radius of buttons and menu items.
pub const RADIUS: u8 = 6;

/// Apply the tokens to egui's global style.
pub fn apply(ctx: &egui::Context) {
    let t = TOKENS;
    let mut v = Visuals::dark();
    v.panel_fill = t.panel;
    v.window_fill = t.panel;
    v.extreme_bg_color = t.bg;
    v.faint_bg_color = t.raised;
    v.window_stroke = Stroke::new(1.0, t.line);
    v.window_corner_radius = CornerRadius::same(8);
    v.menu_corner_radius = CornerRadius::same(8);
    v.selection.bg_fill = t.accent.gamma_multiply(0.55);
    v.selection.stroke = Stroke::new(1.0, t.accent);
    v.hyperlink_color = t.accent;
    v.override_text_color = Some(t.text);
    let w = &mut v.widgets;
    craft_ui::theme::WidgetPalette { noninteractive: t.panel, inactive: t.raised, hovered: t.line, active: t.raised, open: t.line }.apply_to(
        w,
        CornerRadius::same(RADIUS),
        Stroke::new(1.0, t.text),
    );
    w.noninteractive.bg_stroke = Stroke::new(1.0, t.line);
    w.inactive.bg_stroke = Stroke::new(1.0, t.line);
    w.hovered.bg_stroke = Stroke::new(1.0, t.muted);
    w.active.bg_stroke = Stroke::new(1.0, t.accent);
    ctx.set_visuals(v);
    ctx.set_fonts(fonts());
    ctx.global_style_mut(|s| {
        s.spacing.item_spacing = egui::vec2(8.0, 6.0);
        s.spacing.button_padding = egui::vec2(10.0, 4.0);
        s.spacing.interact_size = egui::vec2(24.0, 26.0);
        s.text_styles = [
            (TextStyle::Small, FontId::proportional(11.0)),
            (TextStyle::Body, FontId::proportional(13.0)),
            (TextStyle::Button, FontId::proportional(13.0)),
            (TextStyle::Heading, FontId::proportional(16.0)),
            (TextStyle::Monospace, FontId::new(11.5, FontFamily::Monospace)),
        ]
        .into();
        s.animation_time = 0.08;
    });
}

/// egui's fonts, with the monospace one behind the proportional: it has the arrows (`→`) and
/// marks the proportional font lacks, so a task title like "Transfer PhotoCraft → VectorCraft"
/// reads right.
pub fn fonts() -> egui::FontDefinitions {
    let mut fonts = egui::FontDefinitions::default();
    let mono = fonts.families.get(&FontFamily::Monospace).and_then(|f| f.first()).cloned();
    if let (Some(mono), Some(proportional)) = (mono, fonts.families.get_mut(&FontFamily::Proportional))
        && !proportional.contains(&mono)
    {
        proportional.push(mono);
    }
    fonts
}

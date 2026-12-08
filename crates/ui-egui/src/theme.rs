//! Design tokens and egui's style, after the redesign drawn in FigCraft (`craftcrew-ui.figcraft`,
//! its "Design system" page; the frame and the screens before it: `craftcrew-redesign.fig`): a dark
//! neutral palette from back to front, one accent (violet), amber for warnings and red only for
//! what destroys, soft tints for badges, Inter for the interface and a monospace face for ids,
//! versions and commands, an 8 pt grid. The widget states are coloured through
//! `craft_ui::theme::WidgetPalette`, as the Craft apps do.

use std::sync::Arc;

use craftcrew_proto::CraftApp;
use egui::{Color32, CornerRadius, FontData, FontFamily, FontId, Stroke, TextStyle, Visuals};

/// All colours the UI uses. Never hard-code a colour in a widget.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tokens {
    /// Behind the screens (the window): `bg/app`.
    pub bg: Color32,
    /// The left sidebar and the sessions' list: `bg/sidebar`.
    pub sidebar: Color32,
    /// Cards and panels on the window: `surface/1`.
    pub panel: Color32,
    /// Raised: secondary buttons, inputs, the selected list row: `surface/2`.
    pub raised: Color32,
    /// Under the pointer: `surface/3`.
    pub hover: Color32,
    /// Borders and separators: `border/subtle`.
    pub line: Color32,
    /// Borders of controls (buttons, chips, inputs): `border/default`.
    pub line_strong: Color32,
    pub text: Color32,
    /// Secondary text: descriptions, labels.
    pub muted: Color32,
    /// Quiet text: captions, timestamps, hints.
    pub faint: Color32,
    pub accent: Color32,
    /// The accent under the pointer (a primary button's fill).
    pub accent_hover: Color32,
    /// The accent as text and icons on the dark surfaces: `accent/text`.
    pub accent_text: Color32,
    /// The accent's tint behind a selected item.
    pub accent_soft: Color32,
    /// Text and icons on the accent.
    pub on_accent: Color32,
    pub ok: Color32,
    /// Amber: warnings.
    pub warn: Color32,
    /// Amber text on the dark surfaces.
    pub warn_text: Color32,
    /// Red: only what destroys or failed, and the permission mode that skips every question
    /// (`danger_badge::look`).
    pub danger: Color32,
    /// Red text on the dark surfaces.
    pub danger_text: Color32,
    pub info: Color32,
    pub ok_soft: Color32,
    pub warn_soft: Color32,
    pub danger_soft: Color32,
    pub info_soft: Color32,
    pub claude: Color32,
    pub codex: Color32,
    pub gemini: Color32,
}

/// `color` at `alpha` over the window's background, opaque (the design's `*/subtle` tints).
const fn tint(r: u8, g: u8, b: u8, alpha: u16) -> Color32 {
    // bg/app is #0E0E12.
    Color32::from_rgb(over(r, 0x0e, alpha), over(g, 0x0e, alpha), over(b, 0x12, alpha))
}

/// One channel of `c` at `alpha` % over `base`.
#[allow(clippy::cast_possible_truncation)]
const fn over(c: u8, base: u8, alpha: u16) -> u8 {
    ((c as u16 * alpha + base as u16 * (100 - alpha)) / 100) as u8
}

pub const TOKENS: Tokens = Tokens {
    bg: Color32::from_rgb(0x0e, 0x0e, 0x12),
    sidebar: Color32::from_rgb(0x12, 0x12, 0x17),
    panel: Color32::from_rgb(0x17, 0x17, 0x1d),
    raised: Color32::from_rgb(0x1f, 0x1f, 0x27),
    hover: Color32::from_rgb(0x27, 0x27, 0x31),
    line: Color32::from_rgb(0x22, 0x22, 0x2a),
    line_strong: Color32::from_rgb(0x2c, 0x2c, 0x36),
    text: Color32::from_rgb(0xed, 0xed, 0xf2),
    muted: Color32::from_rgb(0xb4, 0xb4, 0xbf),
    faint: Color32::from_rgb(0x8c, 0x8c, 0x99),
    accent: Color32::from_rgb(0x6d, 0x4f, 0xf5),
    accent_hover: Color32::from_rgb(0x7c, 0x61, 0xff),
    accent_text: Color32::from_rgb(0xb3, 0xa3, 0xff),
    accent_soft: tint(0x7c, 0x61, 0xff, 16),
    on_accent: Color32::WHITE,
    ok: Color32::from_rgb(0x3d, 0xbe, 0x7f),
    warn: Color32::from_rgb(0xf5, 0xa5, 0x24),
    warn_text: Color32::from_rgb(0xff, 0xc7, 0x68),
    danger: Color32::from_rgb(0xe5, 0x48, 0x4d),
    danger_text: Color32::from_rgb(0xff, 0x85, 0x89),
    info: Color32::from_rgb(0x60, 0xa5, 0xfa),
    ok_soft: tint(0x3d, 0xbe, 0x7f, 14),
    warn_soft: tint(0xf5, 0xa5, 0x24, 12),
    danger_soft: tint(0xe5, 0x48, 0x4d, 12),
    info_soft: tint(0x60, 0xa5, 0xfa, 14),
    claude: Color32::from_rgb(0xe5, 0x9d, 0x66),
    codex: Color32::from_rgb(0x5f, 0xc8, 0xcd),
    gemini: Color32::from_rgb(0x7b, 0x9c, 0xf2),
};

/// Corner radius of buttons, inputs and list rows (the style guide's M).
pub const RADIUS: u8 = 8;
/// Corner radius of cards (L).
pub const CARD_RADIUS: u8 = 12;

/// What a file is, for the colour of its tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileKind {
    Folder,
    Image,
    /// SVG, PDF, EPS and VectorCraft's own.
    Vector,
    /// FigCraft's.
    Design,
    Video,
    /// Sound and captions.
    Audio,
    Other,
}

/// Each kind of file's colour, for its tile (`PNG`, `SVG`, a folder).
pub const fn file_color(kind: FileKind) -> Color32 {
    match kind {
        FileKind::Folder => Color32::from_rgb(0x9a, 0x8f, 0xff),
        FileKind::Image => Color32::from_rgb(0x2d, 0xd4, 0xbf),
        FileKind::Vector => Color32::from_rgb(0xfb, 0x92, 0x3c),
        FileKind::Design => Color32::from_rgb(0xa3, 0xe6, 0x35),
        FileKind::Video => Color32::from_rgb(0xfb, 0x71, 0x85),
        FileKind::Audio => Color32::from_rgb(0xfa, 0xcc, 0x15),
        FileKind::Other => Color32::from_rgb(0x94, 0xa3, 0xb8),
    }
}

/// Each app's colour, for its icon tile (`Vc`, `Ph`, …): the design's `app/*` colours.
pub fn app_color(app: CraftApp) -> Color32 {
    match app {
        CraftApp::VectorCraft => Color32::from_rgb(0xf5, 0x9e, 0x0b),
        CraftApp::PhotoCraft => Color32::from_rgb(0x60, 0xa5, 0xfa),
        CraftApp::LightCraft => Color32::from_rgb(0x2d, 0xd4, 0xbf),
        CraftApp::DesignCraft => Color32::from_rgb(0xf4, 0x72, 0xb6),
        CraftApp::EffectCraft => Color32::from_rgb(0xa7, 0x8b, 0xfa),
        CraftApp::FilmCraft => Color32::from_rgb(0xfb, 0x71, 0x85),
        CraftApp::FigCraft => Color32::from_rgb(0x34, 0xd3, 0x99),
        CraftApp::SoundCraft => Color32::from_rgb(0xea, 0xb3, 0x08),
        CraftApp::DeckCraft => Color32::from_rgb(0xfd, 0xba, 0x74),
        CraftApp::GridCraft => Color32::from_rgb(0x4a, 0xde, 0x80),
        CraftApp::WordCraft => Color32::from_rgb(0x5b, 0x9b, 0xff),
        CraftApp::PdfCraft => Color32::from_rgb(0xf8, 0x71, 0x71),
        CraftApp::CADCraft => Color32::from_rgb(0x94, 0xa3, 0xb8),
        CraftApp::SolidCraft => Color32::from_rgb(0x22, 0xd3, 0xee),
        CraftApp::TextureCraft => Color32::from_rgb(0xd9, 0x77, 0x06),
        CraftApp::MaterialCraft => Color32::from_rgb(0x67, 0xe8, 0xf9),
        CraftApp::AniCraft => Color32::from_rgb(0xa3, 0xe6, 0x35),
    }
}

/// `color` laid over `base` at `amount` (0: `base`, 1: `color`), opaque.
pub fn mix(color: Color32, base: Color32, amount: f32) -> Color32 {
    let m = |a: u8, b: u8| (f32::from(a) * amount + f32::from(b) * (1.0 - amount)).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgb(m(color.r(), base.r()), m(color.g(), base.g()), m(color.b(), base.b()))
}

/// The weights of Inter, as font families (egui has no weights: each is its own face).
pub mod weight {
    use egui::FontFamily;

    pub fn medium() -> FontFamily {
        FontFamily::Name("inter-medium".into())
    }

    pub fn semibold() -> FontFamily {
        FontFamily::Name("inter-semibold".into())
    }

    pub fn bold() -> FontFamily {
        FontFamily::Name("inter-bold".into())
    }
}

/// The type scale: display 28, title 22, heading 17, subheading 15, body 13, small 12, caption
/// 11 (caps), mono 12.
pub mod font {
    use egui::{FontFamily, FontId};

    use super::weight;

    pub fn display() -> FontId {
        FontId::new(28.0, weight::bold())
    }
    /// 20, semibold: a screen's or a session's title (`Type/Title`).
    pub fn title() -> FontId {
        FontId::new(20.0, weight::semibold())
    }
    pub fn heading() -> FontId {
        FontId::new(17.0, weight::semibold())
    }
    pub fn subheading() -> FontId {
        FontId::new(15.0, weight::semibold())
    }
    pub fn body() -> FontId {
        FontId::new(13.0, FontFamily::Proportional)
    }
    pub fn body_strong() -> FontId {
        FontId::new(13.0, weight::medium())
    }
    pub fn small() -> FontId {
        FontId::new(12.0, FontFamily::Proportional)
    }
    pub fn small_strong() -> FontId {
        FontId::new(12.0, weight::medium())
    }
    pub fn caption() -> FontId {
        FontId::new(11.0, weight::semibold())
    }
    /// 11, regular: the quiet second line under a name.
    pub fn caption_regular() -> FontId {
        FontId::new(11.0, FontFamily::Proportional)
    }
    pub fn mono() -> FontId {
        FontId::new(12.0, FontFamily::Monospace)
    }
}

/// Apply the tokens to egui's global style.
pub fn apply(ctx: &egui::Context) {
    let t = TOKENS;
    let mut v = Visuals::dark();
    v.panel_fill = t.bg;
    v.window_fill = t.panel;
    v.extreme_bg_color = t.raised;
    v.faint_bg_color = t.raised;
    v.code_bg_color = t.raised;
    v.window_stroke = Stroke::new(1.0, t.line_strong);
    v.window_corner_radius = CornerRadius::same(CARD_RADIUS);
    v.menu_corner_radius = CornerRadius::same(10);
    v.selection.bg_fill = t.accent.gamma_multiply(0.45);
    v.selection.stroke = Stroke::new(1.0, t.accent_text);
    v.hyperlink_color = t.accent_text;
    v.override_text_color = Some(t.text);
    v.warn_fg_color = t.warn;
    v.error_fg_color = t.danger;
    let w = &mut v.widgets;
    craft_ui::theme::WidgetPalette { noninteractive: t.panel, inactive: t.raised, hovered: t.hover, active: t.hover, open: t.hover }.apply_to(
        w,
        CornerRadius::same(RADIUS),
        Stroke::new(1.0, t.text),
    );
    w.noninteractive.bg_stroke = Stroke::new(1.0, t.line);
    w.noninteractive.fg_stroke = Stroke::new(1.0, t.muted);
    w.inactive.bg_stroke = Stroke::new(1.0, t.line_strong);
    w.inactive.fg_stroke = Stroke::new(1.0, t.text);
    w.hovered.bg_stroke = Stroke::new(1.0, t.line_strong);
    w.active.bg_stroke = Stroke::new(1.0, t.accent);
    w.open.bg_stroke = Stroke::new(1.0, t.line_strong);
    ctx.set_visuals(v);
    ctx.set_fonts(fonts());
    ctx.global_style_mut(|s| {
        s.spacing.item_spacing = egui::vec2(8.0, 8.0);
        s.spacing.button_padding = egui::vec2(12.0, 6.0);
        s.spacing.interact_size = egui::vec2(24.0, 28.0);
        s.spacing.menu_margin = egui::Margin::same(6);
        s.text_styles = [
            (TextStyle::Small, FontId::proportional(11.0)),
            (TextStyle::Body, FontId::proportional(13.0)),
            (TextStyle::Button, FontId::proportional(13.0)),
            (TextStyle::Heading, FontId::new(17.0, weight::semibold())),
            (TextStyle::Monospace, FontId::new(12.0, FontFamily::Monospace)),
        ]
        .into();
        s.animation_time = 0.08;
    });
}

const INTER_REGULAR: &[u8] = include_bytes!("../../../assets/fonts/inter/Inter-Regular.ttf");
const INTER_MEDIUM: &[u8] = include_bytes!("../../../assets/fonts/inter/Inter-Medium.ttf");
const INTER_SEMIBOLD: &[u8] = include_bytes!("../../../assets/fonts/inter/Inter-SemiBold.ttf");
const INTER_BOLD: &[u8] = include_bytes!("../../../assets/fonts/inter/Inter-Bold.ttf");

/// Inter (SIL Open Font License, `assets/fonts/inter/LICENSE.txt`) in front of egui's fonts, each
/// weight its own family; egui's fonts stay behind it for what Inter lacks (emoji), and the
/// monospace one behind the proportional for the arrows and marks.
pub fn fonts() -> egui::FontDefinitions {
    let mut fonts = egui::FontDefinitions::default();
    let fallback: Vec<String> = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let mono = fonts.families.get(&FontFamily::Monospace).and_then(|f| f.first()).cloned();
    for (name, bytes) in [("inter", INTER_REGULAR), ("inter-medium", INTER_MEDIUM), ("inter-semibold", INTER_SEMIBOLD), ("inter-bold", INTER_BOLD)] {
        fonts.font_data.insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
        let mut family = vec![name.to_owned()];
        family.extend(fallback.iter().cloned());
        family.extend(mono.clone());
        let key = if name == "inter" { FontFamily::Proportional } else { FontFamily::Name(name.into()) };
        fonts.families.insert(key, family);
    }
    fonts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixing_and_fonts() {
        assert_eq!(mix(Color32::WHITE, Color32::BLACK, 0.5), Color32::from_rgb(128, 128, 128));
        assert_eq!(mix(TOKENS.accent, TOKENS.bg, 1.0), TOKENS.accent);
        let fonts = fonts();
        assert_eq!(fonts.families.get(&FontFamily::Proportional).and_then(|f| f.first()).map(String::as_str), Some("inter"));
        assert!(fonts.families.contains_key(&weight::semibold()));
    }
}

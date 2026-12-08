//! The controls of the redesign's style guide (`craftcrew-redesign.fig` › `00-style-guide`):
//! buttons (primary, secondary, ghost, danger; small, medium, large; icon buttons), chips, status
//! badges, the segmented control, toggle, checkbox and radio, cards, app and file tiles, path chips,
//! banners, empty states and the page header. Every screen draws with these, so the look is one.
//!
//! Each control tells egui what it is (`widget_info`), so the tests and screen readers find a button
//! by its label as before.

use craftcrew_proto::CraftApp;
use egui::text::{LayoutJob, TextFormat};
use egui::{
    Align, Align2, Color32, CornerRadius, FontId, Frame, Id, Layout, Margin, Rect, Response, RichText, Sense, Stroke, StrokeKind, Ui, Vec2, Widget,
    WidgetInfo, WidgetType, pos2, vec2,
};

use crate::icons::{self, Icon};
use crate::theme::{CARD_RADIUS, RADIUS, TOKENS, app_color, font, mix};

/// `text` in `font` and `color`.
pub fn text(text: impl Into<String>, font: FontId, color: Color32) -> RichText {
    RichText::new(text.into()).font(font).color(color)
}

// ---- buttons ----------------------------------------------------------------------------------

/// A button's look: one primary action per view, secondary for the rest, ghost for quiet ones,
/// danger for what deletes or stops.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

/// A button's height: 28, 32 or 36.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    Small,
    Medium,
    Large,
}

impl Size {
    pub fn height(self) -> f32 {
        match self {
            Size::Small => 28.0,
            Size::Medium => 32.0,
            Size::Large => 36.0,
        }
    }

    fn padding(self) -> f32 {
        if self == Size::Large { 14.0 } else { 12.0 }
    }
}

/// The colours of a button: fill, border, text, icon.
fn button_colors(kind: Kind, hovered: bool, enabled: bool) -> (Option<Color32>, Option<Color32>, Color32, Color32) {
    let t = TOKENS;
    if !enabled {
        return (Some(t.raised), None, t.faint, t.faint);
    }
    match (kind, hovered) {
        (Kind::Primary, false) => (Some(t.accent), None, t.on_accent, t.on_accent),
        (Kind::Primary, true) => (Some(t.accent_hover), None, t.on_accent, t.on_accent),
        (Kind::Secondary, false) => (Some(t.raised), Some(t.line_strong), t.text, t.muted),
        (Kind::Secondary, true) => (Some(t.hover), Some(t.line_strong), t.text, t.text),
        (Kind::Ghost, false) => (None, None, t.muted, t.muted),
        (Kind::Ghost, true) => (Some(t.raised), None, t.text, t.text),
        (Kind::Danger, false) => (Some(t.danger_soft), Some(mix(t.danger, t.bg, 0.45)), t.danger_text, t.danger_text),
        (Kind::Danger, true) => (Some(mix(t.danger, t.bg, 0.22)), Some(mix(t.danger, t.bg, 0.6)), t.danger_text, t.danger_text),
    }
}

/// A button of the style guide.
pub struct Button {
    kind: Kind,
    size: Size,
    icon: Option<Icon>,
    label: String,
    kbd: Option<String>,
    width: Option<f32>,
}

impl Button {
    pub fn new(kind: Kind, label: impl Into<String>) -> Self {
        Self { kind, size: Size::Medium, icon: None, label: label.into(), kbd: None, width: None }
    }

    pub fn primary(label: impl Into<String>) -> Self {
        Self::new(Kind::Primary, label)
    }

    pub fn secondary(label: impl Into<String>) -> Self {
        Self::new(Kind::Secondary, label)
    }

    pub fn ghost(label: impl Into<String>) -> Self {
        Self::new(Kind::Ghost, label)
    }

    pub fn danger(label: impl Into<String>) -> Self {
        Self::new(Kind::Danger, label)
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn small(self) -> Self {
        self.size(Size::Small)
    }

    pub fn large(self) -> Self {
        self.size(Size::Large)
    }

    /// The shortcut after the label (`⌘N`), quiet.
    pub fn kbd(mut self, kbd: impl Into<String>) -> Self {
        self.kbd = Some(kbd.into());
        self
    }

    /// A fixed width; the content is centred in it.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
}

impl Widget for Button {
    fn ui(self, ui: &mut Ui) -> Response {
        let h = self.size.height();
        let pad = self.size.padding();
        let label_font = if self.kind == Kind::Primary { FontId::new(13.0, crate::theme::weight::semibold()) } else { font::body_strong() };
        let galley = (!self.label.is_empty()).then(|| ui.painter().layout_no_wrap(self.label.clone(), label_font, Color32::PLACEHOLDER));
        let kbd = self
            .kbd
            .as_ref()
            .map(|k| ui.painter().layout_no_wrap(k.clone(), FontId::new(11.0, crate::theme::weight::medium()), Color32::PLACEHOLDER));
        let icon_w = if self.icon.is_some() { 16.0 + if galley.is_some() { 8.0 } else { 0.0 } } else { 0.0 };
        let content = icon_w + galley.as_ref().map_or(0.0, |g| g.size().x) + kbd.as_ref().map_or(0.0, |k| 10.0 + k.size().x);
        let w = self.width.unwrap_or(content + pad * 2.0).max(h);
        let (rect, response) = ui.allocate_exact_size(vec2(w, h), Sense::click());
        let enabled = ui.is_enabled();
        response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, &self.label));
        if ui.is_rect_visible(rect) {
            let hovered = response.hovered() || response.has_focus();
            let (fill, stroke, color, icon_color) = button_colors(self.kind, hovered, enabled);
            let painter = ui.painter();
            if let Some(fill) = fill {
                painter.rect_filled(rect, CornerRadius::same(RADIUS), fill);
            }
            if let Some(stroke) = stroke {
                painter.rect_stroke(rect, CornerRadius::same(RADIUS), Stroke::new(1.0, stroke), StrokeKind::Inside);
            }
            if response.has_focus() {
                painter.rect_stroke(rect.expand(2.0), CornerRadius::same(RADIUS + 2), Stroke::new(1.5, TOKENS.accent_text), StrokeKind::Outside);
            }
            let mut x = if self.width.is_some() { rect.center().x - content / 2.0 } else { rect.left() + pad };
            if let Some(icon) = self.icon {
                icons::paint(painter, Rect::from_min_size(pos2(x, rect.center().y - 8.0), Vec2::splat(16.0)), icon, icon_color, 1.6);
                x += icon_w;
            }
            if let Some(g) = galley {
                let size = g.size();
                painter.galley(pos2(x, rect.center().y - size.y / 2.0), g, color);
                x += size.x;
            }
            if let Some(k) = kbd {
                let kc = if self.kind == Kind::Primary && enabled { mix(Color32::WHITE, TOKENS.accent, 0.7) } else { TOKENS.faint };
                let size = k.size();
                painter.galley(pos2(x + 10.0, rect.center().y - size.y / 2.0), k, kc);
            }
        }
        response.on_hover_cursor(if enabled { egui::CursorIcon::PointingHand } else { egui::CursorIcon::Default })
    }
}

/// A square button with an icon: ghost (no fill until hovered) or secondary.
pub struct IconButton {
    icon: Icon,
    hint: String,
    size: f32,
    secondary: bool,
    color: Option<Color32>,
    selected: bool,
    filled: bool,
}

impl IconButton {
    /// `hint` is its name for people (shown on hover) and for the tests.
    pub fn new(icon: Icon, hint: impl Into<String>) -> Self {
        Self { icon, hint: hint.into(), size: 32.0, secondary: false, color: None, selected: false, filled: false }
    }

    /// The accent's fill: the view's one primary action as an icon (the folded sidebar's "+").
    pub fn filled(mut self) -> Self {
        self.filled = true;
        self
    }

    pub fn secondary(mut self) -> Self {
        self.secondary = true;
        self
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn color(mut self, color: Color32) -> Self {
        self.color = Some(color);
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
}

impl Widget for IconButton {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = TOKENS;
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(self.size), Sense::click());
        let enabled = ui.is_enabled();
        response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, &self.hint));
        if ui.is_rect_visible(rect) {
            let hovered = response.hovered() && enabled;
            let painter = ui.painter();
            let fill = match (self.filled, self.secondary, hovered || self.selected) {
                (true, _, false) => Some(t.accent),
                (true, _, true) => Some(t.accent_hover),
                (false, _, true) => Some(t.hover),
                (false, true, false) => Some(t.raised),
                (false, false, false) => None,
            };
            if let Some(fill) = fill {
                painter.rect_filled(rect, CornerRadius::same(RADIUS), fill);
            }
            if self.secondary {
                painter.rect_stroke(rect, CornerRadius::same(RADIUS), Stroke::new(1.0, t.line_strong), StrokeKind::Inside);
            }
            let color = match (enabled, self.filled) {
                (false, _) => t.faint,
                (true, true) => t.on_accent,
                (true, false) => self.color.unwrap_or(if hovered || self.selected { t.text } else { t.muted }),
            };
            let s = (self.size * 0.5).clamp(12.0, 16.0);
            icons::paint(painter, Rect::from_center_size(rect.center(), Vec2::splat(s)), self.icon, color, 1.6);
        }
        response.on_hover_text(&self.hint)
    }
}

// ---- chips and badges -------------------------------------------------------------------------

/// What a chip shows before its text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lead {
    None,
    Icon(Icon, Option<Color32>),
    App(CraftApp),
    Dot(Color32),
}

/// A filter chip (a pill): its label, an optional count, selected or not.
pub struct Chip {
    label: String,
    selected: bool,
    count: Option<String>,
    lead: Lead,
    height: f32,
    trailing: Option<Icon>,
}

impl Chip {
    pub fn new(label: impl Into<String>) -> Self {
        Self { label: label.into(), selected: false, count: None, lead: Lead::None, height: 28.0, trailing: None }
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn count(mut self, count: impl ToString) -> Self {
        self.count = Some(count.to_string());
        self
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.lead = Lead::Icon(icon, None);
        self
    }

    pub fn icon_colored(mut self, icon: Icon, color: Color32) -> Self {
        self.lead = Lead::Icon(icon, Some(color));
        self
    }

    pub fn app(mut self, app: CraftApp) -> Self {
        self.lead = Lead::App(app);
        self
    }

    pub fn dot(mut self, color: Color32) -> Self {
        self.lead = Lead::Dot(color);
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// An icon after the text (a chevron for a chip that opens a list).
    pub fn trailing(mut self, icon: Icon) -> Self {
        self.trailing = Some(icon);
        self
    }
}

impl Widget for Chip {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = TOKENS;
        let h = self.height;
        let galley = ui.painter().layout_no_wrap(self.label.clone(), font::small_strong(), Color32::PLACEHOLDER);
        let count = self
            .count
            .as_ref()
            .map(|c| ui.painter().layout_no_wrap(c.clone(), FontId::new(11.0, crate::theme::weight::semibold()), Color32::PLACEHOLDER));
        let lead_w = match self.lead {
            Lead::None => 0.0,
            Lead::Dot(_) => 14.0,
            Lead::Icon(..) | Lead::App(_) => 22.0,
        };
        let w = 12.0 + lead_w + galley.size().x + count.as_ref().map_or(0.0, |c| 6.0 + c.size().x) + self.trailing.map_or(0.0, |_| 20.0) + 12.0;
        let (rect, response) = ui.allocate_exact_size(vec2(w, h), Sense::click());
        let enabled = ui.is_enabled();
        response.widget_info(|| WidgetInfo::selected(WidgetType::SelectableLabel, enabled, self.selected, &self.label));
        if ui.is_rect_visible(rect) {
            let painter = ui.painter();
            let hovered = response.hovered() && enabled;
            let radius = CornerRadius::same((h / 2.0) as u8);
            if self.selected {
                painter.rect_filled(rect, radius, mix(t.accent, t.bg, 0.2));
                painter.rect_stroke(rect, radius, Stroke::new(1.0, mix(t.accent, t.bg, 0.7)), StrokeKind::Inside);
            } else {
                if hovered {
                    painter.rect_filled(rect, radius, t.raised);
                }
                painter.rect_stroke(rect, radius, Stroke::new(1.0, t.line_strong), StrokeKind::Inside);
            }
            let mut x = rect.left() + 12.0;
            let cy = rect.center().y;
            match self.lead {
                Lead::None => {}
                Lead::Dot(color) => {
                    painter.circle_filled(pos2(x + 4.0, cy), 4.0, color);
                    x += 14.0;
                }
                Lead::Icon(icon, color) => {
                    let c = color.unwrap_or(if self.selected { t.accent_text } else { t.muted });
                    icons::paint(painter, Rect::from_center_size(pos2(x + 6.0, cy), Vec2::splat(14.0)), icon, c, 1.6);
                    x += 22.0;
                }
                Lead::App(app) => {
                    paint_app_tile(painter, Rect::from_min_size(pos2(x - 2.0, cy - 9.0), Vec2::splat(18.0)), app);
                    x += 22.0;
                }
            }
            let color = if self.selected || hovered { t.text } else { t.muted };
            let size = galley.size();
            painter.galley(pos2(x, cy - size.y / 2.0), galley, color);
            x += size.x;
            if let Some(c) = count {
                let size = c.size();
                painter.galley(pos2(x + 6.0, cy - size.y / 2.0), c, if self.selected { t.accent_text } else { t.faint });
                x += 6.0 + size.x;
            }
            if let Some(icon) = self.trailing {
                icons::paint(painter, Rect::from_center_size(pos2(x + 12.0, cy), Vec2::splat(14.0)), icon, t.muted, 1.6);
            }
        }
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    }
}

/// A status colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Neutral,
    Accent,
    Info,
    Success,
    Warning,
    Danger,
}

impl Tone {
    /// The tone's own colour (dots, icons).
    pub fn color(self) -> Color32 {
        let t = TOKENS;
        match self {
            Tone::Neutral => t.faint,
            Tone::Accent => t.accent_text,
            Tone::Info => t.info,
            Tone::Success => t.ok,
            Tone::Warning => t.warn,
            Tone::Danger => t.danger,
        }
    }

    /// Behind a badge, on `base`.
    pub fn soft(self, base: Color32) -> Color32 {
        match self {
            Tone::Neutral => TOKENS.hover,
            other => mix(other.color(), base, 0.17),
        }
    }

    /// A badge's text.
    pub fn text(self) -> Color32 {
        match self {
            Tone::Neutral => TOKENS.muted,
            other => mix(other.color(), Color32::WHITE, 0.65),
        }
    }
}

/// What a badge shows before its text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    None,
    Dot,
    Icon(Icon),
}

/// A status badge (`● Running`, `✓ Done`, `✕ Failed`): a pill in the tone's soft colour.
pub fn badge(ui: &mut Ui, tone: Tone, mark: Mark, label: impl Into<String>) -> Response {
    badge_on(ui, tone, mark, label, TOKENS.panel)
}

/// A badge on a surface other than a card's.
pub fn badge_on(ui: &mut Ui, tone: Tone, mark: Mark, label: impl Into<String>, base: Color32) -> Response {
    let label = label.into();
    let galley = ui.painter().layout_no_wrap(label.clone(), font::small_strong(), Color32::PLACEHOLDER);
    let lead = match mark {
        Mark::None => 0.0,
        Mark::Dot => 13.0,
        Mark::Icon(_) => 15.0,
    };
    let h = 22.0;
    let w = 8.0 + lead + galley.size().x + 9.0;
    let (rect, response) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, &label));
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        painter.rect_filled(rect, CornerRadius::same(11), tone.soft(base));
        let cy = rect.center().y;
        let mut x = rect.left() + 8.0;
        match mark {
            Mark::None => {}
            Mark::Dot => {
                painter.circle_filled(pos2(x + 3.5, cy), 3.5, tone.color());
                x += 13.0;
            }
            Mark::Icon(icon) => {
                icons::paint(painter, Rect::from_center_size(pos2(x + 5.0, cy), Vec2::splat(12.0)), icon, tone.color(), 2.0);
                x += 15.0;
            }
        }
        let size = galley.size();
        painter.galley(pos2(x, cy - size.y / 2.0), galley, tone.text());
    }
    response
}

/// A task state as the style guide's status badge: its tone, mark, label and icon (the list's
/// status icon).
pub fn task_state(state: craftcrew_proto::TaskState) -> (Tone, Mark, &'static str, Icon) {
    use craftcrew_proto::TaskState;
    match state {
        TaskState::Queued => (Tone::Neutral, Mark::Dot, "Queued", Icon::Clock),
        TaskState::Running => (Tone::Info, Mark::Dot, "Running", Icon::Clock),
        TaskState::WaitingApproval => (Tone::Warning, Mark::Dot, "Needs approval", Icon::Alert),
        TaskState::Done => (Tone::Success, Mark::Icon(Icon::Check), "Done", Icon::CheckCircle),
        TaskState::Failed => (Tone::Danger, Mark::Icon(Icon::X), "Failed", Icon::XCircle),
        TaskState::Limited => (Tone::Warning, Mark::Icon(Icon::Gauge), "Plan limit", Icon::Gauge),
        TaskState::Cancelled => (Tone::Neutral, Mark::Icon(Icon::SlashCircle), "Cancelled", Icon::SlashCircle),
    }
}

/// [`task_state`] as a badge.
pub fn state_badge(ui: &mut Ui, state: craftcrew_proto::TaskState) -> Response {
    let (tone, mark, label, _) = task_state(state);
    badge(ui, tone, mark, label)
}

/// A small count in a pill (`6`), accent when `strong`.
pub fn count_pill(ui: &mut Ui, count: impl ToString, strong: bool) -> Response {
    let t = TOKENS;
    let galley = ui.painter().layout_no_wrap(count.to_string(), FontId::new(11.0, crate::theme::weight::semibold()), Color32::PLACEHOLDER);
    let size = vec2((galley.size().x + 12.0).max(18.0), 18.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(9), if strong { t.accent } else { t.hover });
    painter.galley(rect.center() - galley.size() / 2.0, galley, if strong { t.on_accent } else { t.muted });
    response
}

/// A keyboard shortcut in a small cap (`⌘K`).
pub fn kbd(ui: &mut Ui, keys: &str) -> Response {
    let t = TOKENS;
    let galley = ui.painter().layout_no_wrap(keys.to_owned(), FontId::new(11.0, crate::theme::weight::medium()), Color32::PLACEHOLDER);
    let (rect, response) = ui.allocate_exact_size(vec2(galley.size().x + 10.0, 20.0), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(5), t.hover);
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, t.faint);
    response
}

/// A block of a wrapping row (`horizontal_wrapped`) whose content is a frame or a row of its own:
/// egui wraps what it knows the width of, so the block is given the width it had in the pass
/// before (`guess` in the first) and the row is laid out again when that was wrong. `key` tells
/// the blocks of the window apart.
pub fn wrap_block<R>(ui: &mut Ui, key: impl std::hash::Hash + std::fmt::Debug, guess: Vec2, add: impl FnOnce(&mut Ui) -> R) -> R {
    let id = Id::new(("craftcrew-wrap-block", key));
    let width = ui.data(|d| d.get_temp::<f32>(id)).unwrap_or(guess.x);
    let inner = ui.allocate_ui_with_layout(vec2(width, guess.y), Layout::left_to_right(Align::Center), add);
    let actual = inner.response.rect.width();
    if (actual - width).abs() > 0.5 {
        ui.data_mut(|d| d.insert_temp(id, actual));
        ui.ctx().request_discard("a wrapping block's width is known now");
    }
    inner.inner
}

// ---- selection controls -----------------------------------------------------------------------

/// A segmented control: `options` side by side, `selected` raised. Returns the one clicked.
pub fn segmented(ui: &mut Ui, options: &[&str], selected: usize) -> Option<usize> {
    segmented_sized(ui, options, selected, 28.0)
}

/// [`segmented`] of height `h`.
pub fn segmented_sized(ui: &mut Ui, options: &[&str], selected: usize, h: f32) -> Option<usize> {
    let t = TOKENS;
    let galleys: Vec<_> = options.iter().map(|o| ui.painter().layout_no_wrap((*o).to_owned(), font::small_strong(), Color32::PLACEHOLDER)).collect();
    let widths: Vec<f32> = galleys.iter().map(|g| g.size().x + 20.0).collect();
    let total = widths.iter().sum::<f32>() + 4.0;
    let (rect, _) = ui.allocate_exact_size(vec2(total, h), Sense::hover());
    let painter = ui.painter().clone();
    painter.rect_filled(rect, CornerRadius::same(RADIUS), t.raised);
    painter.rect_stroke(rect, CornerRadius::same(RADIUS), Stroke::new(1.0, t.line), StrokeKind::Inside);
    let mut x = rect.left() + 2.0;
    let mut clicked = None;
    for (i, (galley, w)) in galleys.into_iter().zip(widths).enumerate() {
        let seg = Rect::from_min_size(pos2(x, rect.top() + 2.0), vec2(w, h - 4.0));
        let label = options.get(i).copied().unwrap_or_default();
        let response = ui.interact(seg, ui.id().with(("segmented", label, i)), Sense::click());
        response.widget_info(|| WidgetInfo::selected(WidgetType::SelectableLabel, ui.is_enabled(), i == selected, label));
        if i == selected {
            painter.rect_filled(seg, CornerRadius::same(6), t.hover);
            painter.rect_stroke(seg, CornerRadius::same(6), Stroke::new(1.0, t.line_strong), StrokeKind::Inside);
        } else if response.hovered() {
            painter.rect_filled(seg, CornerRadius::same(6), mix(t.hover, t.raised, 0.5));
        }
        let color = if i == selected {
            t.text
        } else if response.hovered() {
            t.muted
        } else {
            t.faint
        };
        painter.galley(seg.center() - galley.size() / 2.0, galley, color);
        if response.clicked() {
            clicked = Some(i);
        }
        x += w;
    }
    clicked
}

/// A toggle switch (34 × 20). `label` names it for the tests.
pub fn toggle(ui: &mut Ui, on: &mut bool, label: &str) -> Response {
    let (rect, mut response) = ui.allocate_exact_size(vec2(34.0, 20.0), Sense::click());
    let enabled = ui.is_enabled();
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let value = *on;
    response.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, enabled, value, label));
    paint_switch(ui, rect, response.id, *on, enabled);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A toggle switch with its label beside it, as one widget: the label clicks too, and on a
/// narrow row the two wrap together. `ui.add_enabled(on, Switch::new(…))` disables it without a
/// nested `Ui` (one would not wrap).
pub struct Switch<'a> {
    on: &'a mut bool,
    label: &'a str,
}

impl<'a> Switch<'a> {
    pub fn new(on: &'a mut bool, label: &'a str) -> Self {
        Self { on, label }
    }
}

impl Widget for Switch<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = TOKENS;
        let galley = ui.painter().layout_no_wrap(self.label.to_owned(), font::body(), Color32::PLACEHOLDER);
        let (rect, mut response) = ui.allocate_exact_size(vec2(34.0 + 8.0 + galley.size().x, 24.0), Sense::click());
        let enabled = ui.is_enabled();
        if response.clicked() {
            *self.on = !*self.on;
            response.mark_changed();
        }
        let value = *self.on;
        response.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, enabled, value, self.label));
        let knob = Rect::from_min_size(pos2(rect.left(), rect.center().y - 10.0), vec2(34.0, 20.0));
        paint_switch(ui, knob, response.id, value, enabled);
        let color = if !enabled {
            t.faint
        } else if response.hovered() || value {
            t.text
        } else {
            t.muted
        };
        ui.painter().galley(pos2(knob.right() + 8.0, rect.center().y - galley.size().y / 2.0), galley, color);
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    }
}

/// The switch itself in `rect` (34 × 20), its knob sliding to the right when on.
fn paint_switch(ui: &Ui, rect: Rect, id: egui::Id, on: bool, enabled: bool) {
    let t = TOKENS;
    let how_on = ui.ctx().animate_bool_responsive(id, on);
    let painter = ui.painter();
    let fill = if on { t.accent } else { t.hover };
    painter.rect_filled(rect, CornerRadius::same(10), if enabled { fill } else { t.raised });
    if !on {
        painter.rect_stroke(rect, CornerRadius::same(10), Stroke::new(1.0, t.line_strong), StrokeKind::Inside);
    }
    let x = egui::lerp(rect.left() + 10.0..=rect.right() - 10.0, how_on);
    painter.circle_filled(pos2(x, rect.center().y), 7.0, if on { Color32::WHITE } else { t.muted });
}

/// A checkbox (16 × 16) with its label.
pub fn checkbox(ui: &mut Ui, on: &mut bool, label: &str) -> Response {
    let t = TOKENS;
    let galley = (!label.is_empty()).then(|| ui.painter().layout_no_wrap(label.to_owned(), font::body(), Color32::PLACEHOLDER));
    let w = 16.0 + galley.as_ref().map_or(0.0, |g| 8.0 + g.size().x);
    let (rect, mut response) = ui.allocate_exact_size(vec2(w, 20.0), Sense::click());
    let enabled = ui.is_enabled();
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let value = *on;
    response.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, enabled, value, label));
    let painter = ui.painter();
    let bx = Rect::from_min_size(pos2(rect.left(), rect.center().y - 8.0), Vec2::splat(16.0));
    if *on {
        painter.rect_filled(bx, CornerRadius::same(4), if enabled { t.accent } else { t.hover });
        icons::paint(painter, bx.shrink(2.0), Icon::Check, Color32::WHITE, 2.2);
    } else {
        painter.rect_filled(bx, CornerRadius::same(4), t.raised);
        painter.rect_stroke(
            bx,
            CornerRadius::same(4),
            Stroke::new(1.0, if response.hovered() { t.muted } else { t.line_strong }),
            StrokeKind::Inside,
        );
    }
    if let Some(g) = galley {
        painter.galley(pos2(bx.right() + 8.0, rect.center().y - g.size().y / 2.0), g, if enabled { t.text } else { t.faint });
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A radio dot (16 × 16); clicked when chosen.
pub fn radio(ui: &mut Ui, on: bool, label: &str) -> Response {
    let t = TOKENS;
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::click());
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::selected(WidgetType::RadioButton, enabled, on, label));
    let painter = ui.painter();
    if on {
        painter.circle_filled(rect.center(), 8.0, if enabled { t.accent } else { t.hover });
        painter.circle_filled(rect.center(), 3.0, Color32::WHITE);
    } else {
        painter.circle_filled(rect.center(), 8.0, t.raised);
        painter.circle_stroke(rect.center(), 7.5, Stroke::new(1.0, t.line_strong));
    }
    response
}

// ---- surfaces ---------------------------------------------------------------------------------

/// A card: the surface colour, a border, rounded (12), 16 inside.
pub fn card() -> Frame {
    Frame::NONE.fill(TOKENS.panel).stroke(Stroke::new(1.0, TOKENS.line)).corner_radius(CornerRadius::same(CARD_RADIUS)).inner_margin(Margin::same(16))
}

/// A selected card or row: the accent's tint and a violet border.
pub fn card_selected() -> Frame {
    card().fill(mix(TOKENS.accent, TOKENS.panel, 0.16)).stroke(Stroke::new(1.0, mix(TOKENS.accent, TOKENS.bg, 0.75)))
}

/// A raised inner box (inside a card): `raised`, a border, rounded 10.
pub fn inset() -> Frame {
    Frame::NONE.fill(TOKENS.raised).stroke(Stroke::new(1.0, TOKENS.line)).corner_radius(CornerRadius::same(10)).inner_margin(Margin::same(12))
}

/// A popup / menu panel: raised, a strong border.
pub fn popup() -> Frame {
    Frame::NONE
        .fill(TOKENS.raised)
        .stroke(Stroke::new(1.0, TOKENS.line_strong))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(6))
        .shadow(egui::Shadow { offset: [0, 8], blur: 24, spread: 0, color: Color32::from_black_alpha(110) })
}

/// A section caption in small caps (`WORK`, `FILES · 13`).
pub fn caption(ui: &mut Ui, caption: &str) -> Response {
    ui.label(caption_text(caption, TOKENS.faint))
}

/// A caption's text, uppercase with a little letter spacing.
pub fn caption_text(caption: &str, color: Color32) -> LayoutJob {
    let mut job = LayoutJob::default();
    job.append(&caption.to_uppercase(), 0.0, TextFormat { font_id: font::caption(), color, extra_letter_spacing: 0.6, ..TextFormat::default() });
    job
}

/// A screen's title (22) with a line under it (13, muted), and room on the right for `actions`.
pub fn page_header(ui: &mut Ui, title: &str, subtitle: Option<&str>, actions: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.label(text(title, font::title(), TOKENS.text));
            if let Some(subtitle) = subtitle {
                ui.label(text(subtitle, font::body(), TOKENS.muted));
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), actions);
    });
    ui.add_space(16.0);
}

/// A thin full-width message: an icon, the text, and an optional action on the right; `true`
/// when the action was clicked.
pub fn banner(ui: &mut Ui, tone: Tone, icon: Icon, message: impl Into<String>, action: Option<&str>) -> bool {
    let t = TOKENS;
    let mut clicked = false;
    let fill = mix(tone.color(), t.bg, 0.12);
    let stroke = mix(tone.color(), t.bg, 0.35);
    Frame::NONE.fill(fill).stroke(Stroke::new(1.0, stroke)).corner_radius(CornerRadius::same(10)).inner_margin(Margin::symmetric(14, 9)).show(
        ui,
        |ui| {
            ui.horizontal(|ui| {
                icons::show(ui, icon, 16.0, tone.color());
                ui.add_space(4.0);
                let right = if action.is_some() { 80.0 } else { 0.0 };
                ui.add(egui::Label::new(text(message, font::body(), mix(tone.color(), Color32::WHITE, 0.35).gamma_multiply(1.0))).wrap())
                    .on_hover_cursor(egui::CursorIcon::Default);
                if let Some(action) = action {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.set_min_width(right);
                        let link = ui.add(egui::Label::new(text(action, font::body_strong(), t.accent_text)).sense(Sense::click()));
                        link.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, action));
                        if link.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            clicked = true;
                        }
                    });
                }
            });
        },
    );
    clicked
}

/// One quiet line above the composer: an icon, the words and, when given, an action on the right
/// (a link). `tone`: amber for a warning (the permission mode that skips every question), neutral
/// for information. Returns whether the action was clicked.
pub fn hint_line(ui: &mut Ui, tone: Tone, icon: Icon, message: impl Into<String>, action: Option<&str>) -> bool {
    let t = TOKENS;
    let (icon_color, color) = match tone {
        Tone::Warning => (t.warn, t.warn_text),
        Tone::Danger => (t.danger, t.danger_text),
        _ => (t.faint, t.faint),
    };
    let mut clicked = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        icons::show(ui, icon, 14.0, icon_color);
        let right = if action.is_some() { 64.0 } else { 0.0 };
        let width = (ui.available_width() - right).max(40.0);
        ui.allocate_ui(vec2(width, 18.0), |ui| ui.add(egui::Label::new(text(message, font::small(), color)).wrap()));
        if let Some(action) = action {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let link = ui.add(egui::Label::new(text(action, font::small_strong(), color)).sense(Sense::click()));
                link.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, action));
                if link.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    clicked = true;
                }
            });
        }
    });
    clicked
}

/// An empty state: a round icon, a title and one line of help, centred.
pub fn empty_state(ui: &mut Ui, icon: Icon, title: &str, help: &str) {
    let t = TOKENS;
    ui.vertical_centered(|ui| {
        ui.add_space(16.0);
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(56.0), Sense::hover());
        ui.painter().circle_filled(rect.center(), 28.0, t.raised);
        ui.painter().circle_stroke(rect.center(), 27.5, Stroke::new(1.0, t.line_strong));
        icons::paint(ui.painter(), Rect::from_center_size(rect.center(), Vec2::splat(22.0)), icon, t.muted, 1.6);
        ui.add_space(8.0);
        ui.label(text(title, font::subheading(), t.text));
        ui.label(text(help, font::body(), t.muted));
        ui.add_space(16.0);
    });
}

/// A list that could not be loaded, in the list's own place: what did not work (`error`, in plain
/// words) and "Retry". Returns `true` when Retry was clicked.
pub fn load_error(ui: &mut Ui, error: &str) -> bool {
    let t = TOKENS;
    let mut retry = false;
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 8.0;
        ui.horizontal_top(|ui| {
            icons::show(ui, Icon::Alert, 16.0, t.danger);
            ui.add(egui::Label::new(text(error, font::body(), t.danger_text)).wrap());
        });
        retry = ui.add(Button::secondary("Retry").icon(Icon::Refresh).small()).on_hover_text("Asks the daemon again.").clicked();
    });
    retry
}

// ---- tiles ------------------------------------------------------------------------------------

/// The two letters of an app (`Vc`).
pub fn app_letters(app: CraftApp) -> &'static str {
    match app {
        CraftApp::VectorCraft => "Vc",
        CraftApp::PhotoCraft => "Ph",
        CraftApp::LightCraft => "Lt",
        CraftApp::DesignCraft => "Ds",
        CraftApp::EffectCraft => "Fx",
        CraftApp::FilmCraft => "Fm",
        CraftApp::FigCraft => "Fg",
        CraftApp::SoundCraft => "Sd",
        CraftApp::DeckCraft => "Dk",
        CraftApp::GridCraft => "Gr",
        CraftApp::WordCraft => "Wd",
        CraftApp::PdfCraft => "Pd",
        CraftApp::CADCraft => "Cd",
        CraftApp::SolidCraft => "So",
        CraftApp::TextureCraft => "Tx",
        CraftApp::MaterialCraft => "Mt",
        CraftApp::AniCraft => "An",
    }
}

/// An app's tile at `rect`: its colour, its letters.
pub fn paint_app_tile(painter: &egui::Painter, rect: Rect, app: CraftApp) {
    let col = app_color(app);
    let size = rect.width();
    // The design's app badge: the app's colour at 16 % behind its letters in the colour itself.
    let radius = CornerRadius::same((size * 0.25) as u8);
    painter.rect_filled(rect, radius, mix(col, TOKENS.bg, 0.16));
    let letters = if size >= 24.0 { 0.4 } else { 0.5 };
    painter.text(rect.center(), Align2::CENTER_CENTER, app_letters(app), FontId::new(size * letters, crate::theme::weight::semibold()), col);
}

/// An app's tile of `size` in the layout.
pub fn app_tile(ui: &mut Ui, app: CraftApp, size: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    paint_app_tile(ui.painter(), rect, app);
    response
}

/// A file's tile by its name's extension (`PNG`, `SVG`, a folder icon for `dir`).
pub fn file_tile(ui: &mut Ui, name: &str, dir: bool, size: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    paint_file_tile(ui.painter(), rect, name, dir);
    response
}

/// The same tile, painted in the square `rect`.
pub fn paint_file_tile(painter: &egui::Painter, rect: Rect, name: &str, dir: bool) {
    let size = rect.width();
    let ext = if dir { String::new() } else { name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default() };
    use crate::theme::FileKind;
    let short = || ext.chars().take(3).collect::<String>().to_uppercase();
    let (kind, label) = match ext.as_str() {
        _ if dir => (FileKind::Folder, String::new()),
        e if crate::thumbs::is_image_extension(e) => (FileKind::Image, ext.to_uppercase()),
        "svg" | "vectorcraft" | "pdf" | "eps" => (FileKind::Vector, if ext == "vectorcraft" { "VC".into() } else { ext.to_uppercase() }),
        "fig" | "figcraft" => (FileKind::Design, "FIG".into()),
        "mp4" | "mov" | "webm" | "filmcraft" => (FileKind::Video, short()),
        "wav" | "mp3" | "flac" | "srt" => (FileKind::Audio, ext.to_uppercase()),
        _ => (FileKind::Other, short()),
    };
    // As the app tiles: the kind's colour at 16 % behind its letters in the colour itself.
    let col = crate::theme::file_color(kind);
    painter.rect_filled(rect, CornerRadius::same((size * 0.25) as u8), mix(col, TOKENS.bg, 0.16));
    if dir {
        icons::paint(painter, Rect::from_center_size(rect.center(), Vec2::splat(size * 0.58)), Icon::Folder, col, 1.6);
    } else {
        let scale = if label.chars().count() <= 2 { 0.3 } else { 0.27 };
        painter.text(rect.center(), Align2::CENTER_CENTER, label, FontId::new(size * scale, crate::theme::weight::bold()), col);
    }
}

/// What a path chip was asked to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathAction {
    Reveal,
}

/// A long path shortened to `name` in a chip, with Copy (copies `full`) and Reveal in Finder;
/// the full path on hover.
pub fn path_chip(ui: &mut Ui, name: &str, full: &str) -> Option<PathAction> {
    let t = TOKENS;
    let mut action = None;
    Frame::NONE.fill(t.raised).stroke(Stroke::new(1.0, t.line)).corner_radius(CornerRadius::same(6)).inner_margin(Margin::symmetric(8, 3)).show(
        ui,
        |ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.horizontal(|ui| {
                icons::show(ui, Icon::Folder, 14.0, t.faint);
                ui.label(text(name, font::mono(), t.muted)).on_hover_text(full);
                if ui.add(IconButton::new(Icon::Copy, format!("Copy {full}")).size(20.0)).clicked() {
                    ui.ctx().copy_text(full.to_owned());
                }
                if ui.add(IconButton::new(Icon::Reveal, crate::platform::in_file_manager(&format!("Reveal {name}"))).size(20.0)).clicked() {
                    action = Some(PathAction::Reveal);
                }
            });
        },
    );
    action
}

/// The last part of a path, for a path chip (`~/.craftcrew/config.toml` → `config.toml`).
pub fn short_name(path: &str) -> &str {
    path.trim_end_matches(['/', '\\']).rsplit(['/', '\\']).next().filter(|n| !n.is_empty()).unwrap_or(path)
}

/// `text` cut in the middle to fit `chars` characters (`myfocusrul…-icon.png`).
pub fn middle_truncate(text: &str, chars: usize) -> String {
    let count = text.chars().count();
    if count <= chars || chars < 5 {
        return text.to_owned();
    }
    let keep = chars - 1;
    let head = keep / 2;
    let tail = keep - head;
    let start: String = text.chars().take(head).collect();
    let end: String = text.chars().skip(count - tail).collect();
    format!("{start}…{end}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_tones() {
        assert_eq!(short_name("/Users/x/.craftcrew/config.toml"), "config.toml");
        assert_eq!(short_name("/Users/x/CraftCrew/sessions/bzi4h3/"), "bzi4h3");
        assert_eq!(short_name(r"C:\Users\x\file.png"), "file.png");
        assert_eq!(middle_truncate("myfocusrules-logo-horizontal.png", 20), "myfocusru…zontal.png");
        assert_eq!(middle_truncate("short.png", 20), "short.png");
        assert_ne!(Tone::Danger.soft(TOKENS.panel), TOKENS.panel);
        assert_eq!(app_letters(CraftApp::SoundCraft), "Sd");
    }
}

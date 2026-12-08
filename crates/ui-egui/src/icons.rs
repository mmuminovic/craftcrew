//! The line icons of the redesign (`craftcrew-redesign.fig` › `00-style-guide` › Icons): 24 × 24
//! SVG paths drawn as strokes (1.6 px at 16 px, round ends), in any colour and size. The paths are
//! those of the design's generator; [`paint`] flattens them (lines, cubic curves, arcs) and caches
//! the result, so an icon is a few line segments per frame.

use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock, PoisonError};

use egui::{Color32, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, Vec2, pos2, vec2};

/// An icon of the set.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Icon {
    Message,
    Tasks,
    Book,
    Swap,
    Grid,
    Download,
    Sliders,
    Shield,
    Plus,
    Search,
    ChevronDown,
    ChevronRight,
    ChevronUp,
    Copy,
    Folder,
    File,
    Check,
    X,
    Alert,
    Play,
    Stop,
    More,
    Send,
    Clip,
    Clock,
    Refresh,
    Reveal,
    Image,
    Spark,
    Terminal,
    Undo,
    Bell,
    Gauge,
    Lock,
    Filter,
    ArrowRight,
    Pencil,
    Trash,
    Panel,
    Info,
    CheckCircle,
    XCircle,
    SlashCircle,
    Agent,
    Layers,
    Eye,
    Resize,
    Scale,
    Wand,
    Camera,
    Repeat,
    Film,
    Megaphone,
}
impl Icon {
    /// Every icon, for the style guide test.
    pub const ALL: [Icon; 53] = [
        Icon::Message,
        Icon::Tasks,
        Icon::Book,
        Icon::Swap,
        Icon::Grid,
        Icon::Download,
        Icon::Sliders,
        Icon::Shield,
        Icon::Plus,
        Icon::Search,
        Icon::ChevronDown,
        Icon::ChevronRight,
        Icon::ChevronUp,
        Icon::Copy,
        Icon::Folder,
        Icon::File,
        Icon::Check,
        Icon::X,
        Icon::Alert,
        Icon::Play,
        Icon::Stop,
        Icon::More,
        Icon::Send,
        Icon::Clip,
        Icon::Clock,
        Icon::Refresh,
        Icon::Reveal,
        Icon::Image,
        Icon::Spark,
        Icon::Terminal,
        Icon::Undo,
        Icon::Bell,
        Icon::Gauge,
        Icon::Lock,
        Icon::Filter,
        Icon::ArrowRight,
        Icon::Pencil,
        Icon::Trash,
        Icon::Panel,
        Icon::Info,
        Icon::CheckCircle,
        Icon::XCircle,
        Icon::SlashCircle,
        Icon::Agent,
        Icon::Layers,
        Icon::Eye,
        Icon::Resize,
        Icon::Scale,
        Icon::Wand,
        Icon::Camera,
        Icon::Repeat,
        Icon::Film,
        Icon::Megaphone,
    ];

    /// The SVG path (24 × 24, stroked) of the icon, as `build/gen.py` of the redesign draws it.
    pub fn path(self) -> &'static str {
        match self {
            Icon::Message => "M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z",
            Icon::Tasks => "M3 6l2 2 4-4M3 16l2 2 4-4M13 6h8M13 12h8M13 18h8",
            Icon::Book => "M2 4h6a4 4 0 0 1 4 4v13a3 3 0 0 0-3-3H2zM22 4h-6a4 4 0 0 0-4 4v13a3 3 0 0 1 3-3h7z",
            Icon::Swap => "M8 3L4 7l4 4M4 7h16M16 21l4-4-4-4M20 17H4",
            Icon::Grid => "M3 3h7v7H3zM14 3h7v7h-7zM14 14h7v7h-7zM3 14h7v7H3z",
            Icon::Download => "M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4M7 10l5 5 5-5M12 15V3",
            Icon::Sliders => "M4 21v-7M4 10V3M12 21v-9M12 8V3M20 21v-5M20 12V3M1 14h6M9 8h6M17 16h6",
            Icon::Shield => "M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z",
            Icon::Plus => "M12 5v14M5 12h14",
            Icon::Search => "M11 3a8 8 0 1 0 0 16a8 8 0 1 0 0-16zM21 21l-4.3-4.3",
            Icon::ChevronDown => "M6 9l6 6 6-6",
            Icon::ChevronRight => "M9 6l6 6-6 6",
            Icon::ChevronUp => "M6 15l6-6 6 6",
            Icon::Copy => "M9 9h11v11H9zM5 15H4V4h11v1",
            Icon::Folder => "M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z",
            Icon::File => "M14 3H6a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V9zM14 3v6h6",
            Icon::Check => "M20 6L9 17l-5-5",
            Icon::X => "M18 6L6 18M6 6l12 12",
            Icon::Alert => "M10.3 3.9L1.8 18a2 2 0 0 0 1.7 3h17a2 2 0 0 0 1.7-3L13.7 3.9a2 2 0 0 0-3.4 0zM12 9v4M12 17h.01",
            Icon::Play => "M7 4l13 8-13 8z",
            Icon::Stop => "M6 6h12v12H6z",
            Icon::More => "M5 12h.01M12 12h.01M19 12h.01",
            Icon::Send => "M12 19V5M5 12l7-7 7 7",
            Icon::Clip => "M21.4 11.1l-9.2 9.2a6 6 0 0 1-8.5-8.5l9.2-9.2a4 4 0 0 1 5.7 5.7l-9.2 9.2a2 2 0 0 1-2.8-2.8l8.5-8.5",
            Icon::Clock => "M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18zM12 7v5l3 2",
            Icon::Refresh => "M21 12a9 9 0 1 1-2.6-6.4L21 8M21 3v5h-5",
            Icon::Reveal => "M15 3h6v6M10 14L21 3M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6",
            Icon::Image => {
                "M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2zM21 15l-5-5L5 21M8.5 7a1.5 1.5 0 1 0 0 3a1.5 1.5 0 1 0 0-3z"
            }
            Icon::Spark => "M12 3l1.9 5.1L19 10l-5.1 1.9L12 17l-1.9-5.1L5 10l5.1-1.9zM19 16l.8 2.2L22 19l-2.2.8L19 22l-.8-2.2L16 19l2.2-.8z",
            Icon::Terminal => "M4 17l6-6-6-6M12 19h8",
            Icon::Undo => "M3 12a9 9 0 1 0 2.6-6.4L3 8M3 3v5h5",
            Icon::Bell => "M6 8a6 6 0 0 1 12 0c0 7 3 9 3 9H3s3-2 3-9M10.3 21a1.9 1.9 0 0 0 3.4 0",
            Icon::Gauge => "M12 14l4-4M3.3 19a10 10 0 1 1 17.4 0",
            Icon::Lock => "M5 11h14v10H5zM8 11V7a4 4 0 0 1 8 0v4",
            Icon::Filter => "M22 3H2l8 9.5V19l4 2v-8.5z",
            Icon::ArrowRight => "M5 12h14M13 6l6 6-6 6",
            Icon::Pencil => "M17 3a2.8 2.8 0 1 1 4 4L7.5 20.5 2 22l1.5-5.5z",
            Icon::Trash => "M3 6h18M8 6V4h8v2M19 6l-1 14H6L5 6",
            Icon::Panel => "M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2zM15 3v18",
            Icon::Info => "M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18zM12 16v-5M12 8h.01",
            Icon::CheckCircle => "M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18zM8 12l3 3 5-6",
            Icon::XCircle => "M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18zM15 9l-6 6M9 9l6 6",
            Icon::SlashCircle => "M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18zM5.6 5.6l12.8 12.8",
            Icon::Agent => "M12 8V4H8M4 8h16v12H4zM2 14h2M20 14h2M9 13v2M15 13v2",
            Icon::Layers => "M12 2l10 5-10 5L2 7zM2 17l10 5 10-5M2 12l10 5 10-5",
            Icon::Eye => "M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7S2 12 2 12zM12 9a3 3 0 1 0 0 6a3 3 0 1 0 0-6z",
            Icon::Resize => "M15 3h6v6M9 21H3v-6M21 3l-7 7M3 21l7-7",
            Icon::Scale => "M16 16l3-8 3 8c-2 1.5-4 1.5-6 0zM2 16l3-8 3 8c-2 1.5-4 1.5-6 0zM7 21h10M12 3v18M3 7h18",
            Icon::Wand => "M15 4V2M15 16v-2M8 9h2M20 9h2M17.8 11.8L19 13M17.8 6.2L19 5M3 21l9-9M12.2 6.2L11 5",
            Icon::Camera => {
                "M4 7h3l2-3h6l2 3h3a1 1 0 0 1 1 1v11a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V8a1 1 0 0 1 1-1zM12 10a3.5 3.5 0 1 0 0 7a3.5 3.5 0 1 0 0-7z"
            }
            Icon::Repeat => "M17 2l4 4-4 4M3 11V9a3 3 0 0 1 3-3h15M7 22l-4-4 4-4M21 13v2a3 3 0 0 1-3 3H3",
            Icon::Film => "M4 3h16v18H4zM8 3v18M16 3v18M4 8h4M4 12h4M4 16h4M16 8h4M16 12h4M16 16h4",
            Icon::Megaphone => "M3 10v4h3l7 5V5L6 10zM16.5 8.5a5 5 0 0 1 0 7M19 6a8.5 8.5 0 0 1 0 12",
        }
    }
}

/// One stroke of a path: its points in the 24-unit box, and whether it closes.
type Stroke24 = (Vec<Pos2>, bool);

/// The flattened strokes of each icon drawn so far.
static FLAT: OnceLock<Mutex<BTreeMap<Icon, Vec<Stroke24>>>> = OnceLock::new();

/// Draw `icon` filling `rect` (a square), with lines of `width` at 16 px (scaled with the size).
pub fn paint(painter: &egui::Painter, rect: Rect, icon: Icon, color: Color32, width: f32) {
    let cache = FLAT.get_or_init(Mutex::default);
    let strokes = {
        let mut cache = cache.lock().unwrap_or_else(PoisonError::into_inner);
        cache.entry(icon).or_insert_with(|| flatten(icon.path())).clone()
    };
    let scale = rect.width().min(rect.height()) / 24.0;
    let origin = rect.center() - vec2(12.0, 12.0) * scale;
    let stroke_width = width * rect.width() / 16.0;
    let stroke = Stroke::new(stroke_width, color);
    for (points, closed) in strokes {
        let points: Vec<Pos2> = points.iter().map(|p| origin + p.to_vec2() * scale).collect();
        // A dot (`h.01`): a filled circle, as a round line end draws it.
        let span = points.iter().fold(Rect::NOTHING, |r, p| r.union(Rect::from_min_max(*p, *p)));
        if span.width().max(span.height()) < 0.5 {
            if let Some(p) = points.first() {
                let dot = if icon == Icon::More { 1.6 * scale * 1.15 } else { stroke_width * 0.75 };
                painter.circle_filled(*p, dot, color);
            }
            continue;
        }
        // Segment by segment with a round dot at each corner: round joins and ends, as the SVG
        // draws them (a path's own miter joins spike at a sharp turn, like the book's spine).
        let mut points = points;
        points.dedup_by(|a, b| (*a - *b).length() < 0.05);
        if closed && let Some(first) = points.first().copied() {
            points.push(first);
        }
        for pair in points.windows(2) {
            if let [a, b] = pair {
                painter.add(Shape::line_segment([*a, *b], stroke));
            }
        }
        for p in &points {
            painter.circle_filled(*p, stroke_width / 2.0, color);
        }
    }
}

/// An icon of `size` points in the layout, `color`; the response says if it was hovered.
pub fn show(ui: &mut Ui, icon: Icon, size: f32, color: Color32) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    paint(ui.painter(), rect, icon, color, 1.6);
    response
}

/// The numbers and commands of an SVG path.
struct Tokens<'a> {
    s: &'a [u8],
    i: usize,
}

impl Tokens<'_> {
    fn skip(&mut self) {
        while let Some(c) = self.s.get(self.i) {
            if c.is_ascii_whitespace() || *c == b',' {
                self.i += 1;
            } else {
                break;
            }
        }
    }

    /// The next command letter, if one comes next.
    fn command(&mut self) -> Option<u8> {
        self.skip();
        let c = *self.s.get(self.i)?;
        c.is_ascii_alphabetic().then(|| {
            self.i += 1;
            c
        })
    }

    fn at_number(&mut self) -> bool {
        self.skip();
        self.s.get(self.i).is_some_and(|c| c.is_ascii_digit() || matches!(c, b'-' | b'+' | b'.'))
    }

    fn number(&mut self) -> f32 {
        self.skip();
        let start = self.i;
        if matches!(self.s.get(self.i), Some(b'-' | b'+')) {
            self.i += 1;
        }
        let mut dot = false;
        while let Some(c) = self.s.get(self.i) {
            if c.is_ascii_digit() {
                self.i += 1;
            } else if *c == b'.' && !dot {
                dot = true;
                self.i += 1;
            } else {
                break;
            }
        }
        std::str::from_utf8(self.s.get(start..self.i).unwrap_or_default()).ok().and_then(|t| t.parse().ok()).unwrap_or(0.0)
    }

    /// An arc's flag: one digit, which may touch the next number.
    fn flag(&mut self) -> bool {
        self.skip();
        let c = self.s.get(self.i).copied();
        self.i += 1;
        c == Some(b'1')
    }
}

/// The strokes of an SVG path `d` (M, L, H, V, C, S, A, Z, absolute and relative).
pub fn flatten(d: &str) -> Vec<Stroke24> {
    let mut out: Vec<Stroke24> = Vec::new();
    let mut points: Vec<Pos2> = Vec::new();
    let mut tokens = Tokens { s: d.as_bytes(), i: 0 };
    let mut current = Pos2::ZERO;
    let mut start = Pos2::ZERO;
    let mut last_control: Option<Pos2> = None;
    let mut command = b'M';
    let finish = |points: &mut Vec<Pos2>, out: &mut Vec<Stroke24>, closed: bool| {
        if points.len() > 1 || (points.len() == 1 && !closed) {
            out.push((std::mem::take(points), closed));
        } else {
            points.clear();
        }
    };
    loop {
        if let Some(c) = tokens.command() {
            command = c;
            if c == b'Z' || c == b'z' {
                finish(&mut points, &mut out, true);
                current = start;
                last_control = None;
                continue;
            }
        } else if !tokens.at_number() {
            break;
        }
        let relative = command.is_ascii_lowercase();
        let base = if relative { current.to_vec2() } else { Vec2::ZERO };
        match command.to_ascii_uppercase() {
            b'M' => {
                finish(&mut points, &mut out, false);
                current = pos2(tokens.number(), tokens.number()) + base;
                start = current;
                points.push(current);
                // Further pairs are lines.
                command = if relative { b'l' } else { b'L' };
                last_control = None;
            }
            b'L' => {
                current = pos2(tokens.number(), tokens.number()) + base;
                points.push(current);
                last_control = None;
            }
            b'H' => {
                let x = tokens.number() + if relative { current.x } else { 0.0 };
                current = pos2(x, current.y);
                points.push(current);
                last_control = None;
            }
            b'V' => {
                let y = tokens.number() + if relative { current.y } else { 0.0 };
                current = pos2(current.x, y);
                points.push(current);
                last_control = None;
            }
            b'C' | b'S' => {
                let c1 = if command.eq_ignore_ascii_case(&b'C') {
                    pos2(tokens.number(), tokens.number()) + base
                } else {
                    last_control.map_or(current, |c| current + (current - c))
                };
                let c2 = pos2(tokens.number(), tokens.number()) + base;
                let end = pos2(tokens.number(), tokens.number()) + base;
                for k in 1..=12 {
                    let t = k as f32 / 12.0;
                    let u = 1.0 - t;
                    let p =
                        current.to_vec2() * u * u * u + c1.to_vec2() * 3.0 * u * u * t + c2.to_vec2() * 3.0 * u * t * t + end.to_vec2() * t * t * t;
                    points.push(p.to_pos2());
                }
                last_control = Some(c2);
                current = end;
            }
            b'A' => {
                let (rx, ry, rotation) = (tokens.number(), tokens.number(), tokens.number());
                let (large, sweep) = (tokens.flag(), tokens.flag());
                let end = pos2(tokens.number(), tokens.number()) + base;
                points.extend(arc(current, end, rx, ry, rotation, large, sweep));
                current = end;
                last_control = None;
            }
            _ => break,
        }
    }
    finish(&mut points, &mut out, false);
    out
}

/// The points of an SVG arc from `from` to `to` (endpoint parameterization, SVG 1.1 F.6.5).
fn arc(from: Pos2, to: Pos2, rx: f32, ry: f32, rotation: f32, large: bool, sweep: bool) -> Vec<Pos2> {
    if (from - to).length() < 1e-4 {
        return Vec::new();
    }
    let (mut rx, mut ry) = (rx.abs(), ry.abs());
    if rx < 1e-4 || ry < 1e-4 {
        return vec![to];
    }
    let phi = rotation.to_radians();
    let (sin, cos) = phi.sin_cos();
    let d = (from - to) / 2.0;
    let x1 = cos * d.x + sin * d.y;
    let y1 = -sin * d.x + cos * d.y;
    let lambda = (x1 * x1) / (rx * rx) + (y1 * y1) / (ry * ry);
    if lambda > 1.0 {
        rx *= lambda.sqrt();
        ry *= lambda.sqrt();
    }
    let num = (rx * rx * ry * ry - rx * rx * y1 * y1 - ry * ry * x1 * x1).max(0.0);
    let den = rx * rx * y1 * y1 + ry * ry * x1 * x1;
    let mut coef = if den > 0.0 { (num / den).sqrt() } else { 0.0 };
    if large == sweep {
        coef = -coef;
    }
    let cx1 = coef * rx * y1 / ry;
    let cy1 = -coef * ry * x1 / rx;
    let mid = (from.to_vec2() + to.to_vec2()) / 2.0;
    let center = vec2(cos * cx1 - sin * cy1, sin * cx1 + cos * cy1) + mid;
    let angle = |ux: f32, uy: f32, vx: f32, vy: f32| (ux * vy - uy * vx).atan2(ux * vx + uy * vy);
    let theta1 = angle(1.0, 0.0, (x1 - cx1) / rx, (y1 - cy1) / ry);
    let mut delta = angle((x1 - cx1) / rx, (y1 - cy1) / ry, (-x1 - cx1) / rx, (-y1 - cy1) / ry);
    if !sweep && delta > 0.0 {
        delta -= std::f32::consts::TAU;
    } else if sweep && delta < 0.0 {
        delta += std::f32::consts::TAU;
    }
    let steps = ((delta.abs() / std::f32::consts::TAU) * 48.0).ceil().max(2.0) as usize;
    (1..=steps)
        .map(|k| {
            let t = theta1 + delta * k as f32 / steps as f32;
            let (s, c) = t.sin_cos();
            pos2(cos * rx * c - sin * ry * s + center.x, sin * rx * c + cos * ry * s + center.y)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_flattens_inside_its_box() {
        for icon in Icon::ALL {
            let strokes = flatten(icon.path());
            assert!(!strokes.is_empty(), "{icon:?}");
            for (points, _) in &strokes {
                for p in points {
                    assert!((-1.0..=25.0).contains(&p.x) && (-1.0..=25.0).contains(&p.y), "{icon:?}: {p:?}");
                }
            }
        }
        // A circle of radius 8 around (11, 11) (the search lens): its points stay on it.
        let lens = flatten(Icon::Search.path());
        let (circle, closed) = lens.first().cloned().unwrap_or_default();
        assert!(closed);
        for p in circle {
            assert!(((p - pos2(11.0, 11.0)).length() - 8.0).abs() < 0.05, "{p:?}");
        }
        // "1.5 1.5" and "-4.3-4.3" read as two numbers each.
        assert_eq!(flatten("M21 21l-4.3-4.3").first().map(|s| s.0.clone()), Some(vec![pos2(21.0, 21.0), pos2(16.7, 16.7)]));
    }
}

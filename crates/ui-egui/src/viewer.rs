//! The picture viewer: one of a list of pictures shown large over the window, with its name, its
//! size in pixels and on disk, and what can be done with it.
//!
//! - the arrow keys (and the round buttons at the sides) go through the list, Esc closes;
//! - "Fit" and "100%" (the keys 0 and 1), the wheel zooms at the pointer, a drag moves the
//!   picture, a double click goes between the two;
//! - "Compare" puts a second picture beside it or under a slider: by default the version before
//!   it, else the picture before it in the list, and any other one from the "with" menu;
//! - "Show in Finder", "Transfer to…", "Use as material" (the picture joins the next message's
//!   material) and "Change this…" (the composer gets the picture and the start of a request);
//! - pictures that are versions of one another (`logo-v1.png` and `logo-v2.png`, or the same name
//!   in `v1/` and `v2/`) are one tile with their count in the strip at the bottom, with a chip
//!   per version and "Compare last two".
//!
//! The screens open it with [`open`] (a list and the picture clicked), [`open_path`] (one
//! picture; the others are the pictures beside it) or [`open_versions`]; [`version_row`] is one
//! row for a picture's versions in a list of files. Pictures are read by [`Thumbnails`]; what a
//! file is on disk (pixels, bytes) is read on a thread of its own.

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use egui::{Align, Align2, Color32, CornerRadius, Frame, Layout, Margin, Pos2, Rect, Sense, Stroke, StrokeKind, TextureHandle, Vec2, pos2, vec2};

use crate::icons::Icon;
use crate::kit::{self, Button, Chip, IconButton};
use crate::shell::Action;
use crate::state::{Connection, Screen, UiState};
use crate::theme::{CARD_RADIUS, RADIUS, TOKENS, font};
use crate::thumbs::{Preview, Thumbnails};

/// The widest a picture is kept for the viewer (pixels) while it fits the window.
pub const VIEW_WIDTH: usize = 1800;
/// The widest it is kept once it is shown larger than that.
pub const DETAIL_WIDTH: usize = 4096;
/// The smallest and largest zoom (screen pixels per picture pixel).
pub const MIN_ZOOM: f32 = 0.05;
pub const MAX_ZOOM: f32 = 16.0;

/// The window left free around the viewer.
const EDGE: f32 = 20.0;
const HEADER: f32 = 46.0;
const TOOLBAR: f32 = 44.0;
const STRIP: f32 = 76.0;
const TILE: f32 = 52.0;
/// The room left around a picture that fits.
const PAD: f32 = 16.0;
/// Below this width the actions are icons only.
const WIDE: f32 = 1130.0;

/// How the second picture is laid against the first.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CompareMode {
    /// Side by side, moved and zoomed together.
    #[default]
    Side,
    /// One over the other, each on its side of a line that is dragged.
    Slider,
}

/// The picture the shown one is compared with.
#[derive(Clone, Debug, PartialEq)]
pub struct Compare {
    pub with: String,
    pub mode: CompareMode,
    /// Where the slider's line stands across the picture, 0 (left) to 1.
    pub split: f32,
}

/// How large the picture is shown.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Zoom {
    /// Whole, as large as the room allows and never larger than its own pixels.
    #[default]
    Fit,
    /// Screen pixels per picture pixel: 1 is "100%".
    Scale(f32),
}

/// The open viewer.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ViewerState {
    /// The pictures the arrows go through, in the order they were given.
    pub paths: Vec<String>,
    /// Which of them is shown.
    pub index: usize,
    pub zoom: Zoom,
    /// How far the picture is moved from the middle (points); nothing while it fits.
    pub pan: Vec2,
    pub compare: Option<Compare>,
    /// Its first frame is still to come: the keyboard leaves the field that had it.
    pub fresh: bool,
}

impl ViewerState {
    /// The picture shown.
    pub fn current(&self) -> Option<&str> {
        self.paths.get(self.index).map(String::as_str)
    }

    /// `by` pictures on (back for a negative number), around the ends. A comparison follows to
    /// the new picture's own versions, and ends when it has none.
    pub fn step(&mut self, by: isize) {
        let count = self.paths.len();
        if count < 2 {
            return;
        }
        self.index = (self.index as isize + by).rem_euclid(count as isize) as usize;
        self.settle();
    }

    /// Shows `path`, one of the list.
    pub fn show(&mut self, path: &str) {
        if let Some(i) = self.paths.iter().position(|p| p == path)
            && i != self.index
        {
            self.index = i;
            self.settle();
        }
    }

    /// Another picture is shown: it fits again, and a comparison goes to its own versions.
    fn settle(&mut self) {
        (self.zoom, self.pan) = (Zoom::Fit, Vec2::ZERO);
        let Some(compare) = self.compare.take() else { return };
        let Some(current) = self.current() else { return };
        let group = group_versions(&self.paths).into_iter().find(|g| g.holds(current));
        if let Some(with) = group.and_then(|g| g.before(current).or_else(|| g.after(current)).map(str::to_owned)) {
            self.compare = Some(Compare { with, ..compare });
        }
    }

    /// What "Compare" compares with: the version before the shown picture (for the first
    /// version the one after), else the picture before it in the list (for the first the next).
    pub fn partner(&self) -> Option<String> {
        let current = self.current()?;
        if let Some(group) = group_versions(&self.paths).into_iter().find(|g| g.holds(current))
            && let Some(other) = group.before(current).or_else(|| group.after(current))
        {
            return Some(other.to_owned());
        }
        self.index.checked_sub(1).and_then(|i| self.paths.get(i)).or_else(|| self.paths.get(self.index + 1)).cloned()
    }

    /// Compares the shown picture with `with` (one of the list, not itself).
    pub fn compare_with(&mut self, with: &str) {
        if self.current() == Some(with) {
            return;
        }
        let (mode, split) = self.compare.as_ref().map_or((CompareMode::default(), 0.5), |c| (c.mode, c.split));
        self.compare = Some(Compare { with: with.to_owned(), mode, split });
        (self.zoom, self.pan) = (Zoom::Fit, Vec2::ZERO);
    }

    /// "Compare": on with [`Self::partner`], or off.
    pub fn toggle_compare(&mut self) {
        if self.compare.take().is_some() {
            (self.zoom, self.pan) = (Zoom::Fit, Vec2::ZERO);
        } else if let Some(with) = self.partner() {
            self.compare_with(&with);
        }
    }

    /// The two pictures of a comparison as they are laid out, the earlier one first: by version
    /// when they are versions of one picture, else by their place in the list.
    pub fn sides(&self) -> Option<(String, String)> {
        let (current, with) = (self.current()?, self.compare.as_ref()?.with.as_str());
        let place = |path: &str| self.paths.iter().position(|p| p == path).unwrap_or(usize::MAX);
        let (a, b) = (version_of(current), version_of(with));
        let with_first = if a.0 == b.0 && a.1 != b.1 { b.1 < a.1 } else { place(with) < place(current) };
        Some(if with_first { (with.to_owned(), current.to_owned()) } else { (current.to_owned(), with.to_owned()) })
    }
}

// ---- versions ---------------------------------------------------------------------------------

/// The versions of one picture: the same name with `-v1`, `-v2` after it, or in folders `v1/`,
/// `v2/`. A picture that has no other version is a group of one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Versions {
    /// The name without the version: `logo.png` for `logo-v2.png` and for `v2/logo.png`.
    pub name: String,
    /// The version and the path, oldest first. A picture without a version beside numbered
    /// ones (`logo.png` beside `logo-v2.png`) is version 0.
    pub versions: Vec<(u32, String)>,
}

impl Versions {
    pub fn len(&self) -> usize {
        self.versions.len()
    }

    pub fn is_empty(&self) -> bool {
        self.versions.is_empty()
    }

    /// The newest version.
    pub fn latest(&self) -> Option<&str> {
        self.versions.last().map(|(_, p)| p.as_str())
    }

    /// The two newest versions, the older one first.
    pub fn last_two(&self) -> Option<(&str, &str)> {
        let mut newest = self.versions.iter().rev().map(|(_, p)| p.as_str());
        let (new, old) = (newest.next()?, newest.next()?);
        Some((old, new))
    }

    pub fn holds(&self, path: &str) -> bool {
        self.versions.iter().any(|(_, p)| p == path)
    }

    /// The version before `path`.
    pub fn before(&self, path: &str) -> Option<&str> {
        let i = self.versions.iter().position(|(_, p)| p == path)?;
        self.versions.get(i.checked_sub(1)?).map(|(_, p)| p.as_str())
    }

    /// The version after `path`.
    pub fn after(&self, path: &str) -> Option<&str> {
        let i = self.versions.iter().position(|(_, p)| p == path)?;
        self.versions.get(i + 1).map(|(_, p)| p.as_str())
    }

    /// "3 versions".
    pub fn count_text(&self) -> String {
        format!("{} versions", self.len())
    }
}

/// How a version is named on a chip: "v2", and "original" for the picture without a number.
pub fn version_label(n: u32) -> String {
    if n == 0 { "original".to_owned() } else { format!("v{n}") }
}

/// `paths` as groups of versions, in the order each group's first picture came; in a group the
/// oldest version is first. A path given twice counts once.
pub fn group_versions<S: AsRef<str>>(paths: &[S]) -> Vec<Versions> {
    let mut groups: Vec<(String, Versions)> = Vec::new();
    for path in paths {
        let path = path.as_ref();
        let (key, n) = version_of(path);
        match groups.iter_mut().find(|(k, _)| *k == key) {
            Some((_, group)) => {
                if !group.holds(path) {
                    group.versions.push((n, path.to_owned()));
                }
            }
            None => {
                let name = kit::short_name(&key).to_owned();
                groups.push((key, Versions { name, versions: vec![(n, path.to_owned())] }));
            }
        }
    }
    groups
        .into_iter()
        .map(|(_, mut group)| {
            group.versions.sort_by_key(|(n, _)| *n);
            group
        })
        .collect()
}

/// What `path` is a version of (the path without its version, `/` between its parts) and which
/// one: the nearest folder named `v<N>` above the file, else `-v<N>` (or `_v<N>`, ` v<N>`,
/// `.v<N>`) at the end of the name before its extension. Without either: itself, version 0.
pub fn version_of(path: &str) -> (String, u32) {
    let parts: Vec<&str> = path.split(['/', '\\']).collect();
    let (dirs, file) = parts.split_at(parts.len().saturating_sub(1));
    if let Some((at, n)) = dirs.iter().enumerate().rev().find_map(|(i, dir)| folder_version(dir).map(|n| (i, n))) {
        let key: Vec<&str> = parts.iter().enumerate().map(|(i, part)| if i == at { "v*" } else { part }).collect();
        return (key.join("/"), n);
    }
    let name = file.first().copied().unwrap_or_default();
    let (stem, ext) = match name.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() => (stem, Some(ext)),
        _ => (name, None),
    };
    let Some((base, n)) = stem_version(stem) else { return (parts.join("/"), 0) };
    let mut key = dirs.join("/");
    if !dirs.is_empty() {
        key.push('/');
    }
    key.push_str(base);
    if let Some(ext) = ext {
        key.push('.');
        key.push_str(ext);
    }
    (key, n)
}

/// `v2`, `V10`: the number of a version folder.
fn folder_version(dir: &str) -> Option<u32> {
    let digits = dir.strip_prefix(['v', 'V'])?;
    (!digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())).then(|| digits.parse().ok()).flatten()
}

/// `logo-v2` → (`logo`, 2).
fn stem_version(stem: &str) -> Option<(&str, u32)> {
    let at = stem.trim_end_matches(|c: char| c.is_ascii_digit()).len();
    let (head, digits) = (stem.get(..at)?, stem.get(at..)?);
    let base = head.strip_suffix(['v', 'V'])?.strip_suffix(['-', '_', ' ', '.'])?;
    if base.is_empty() || digits.is_empty() {
        return None;
    }
    Some((base, digits.parse().ok()?))
}

/// What tells `path` from the other pictures of `among`: its name, with its folder before it
/// when another one has the same name (`v1/logo.png`).
pub fn label(path: &str, among: &[String]) -> String {
    let name = kit::short_name(path);
    if among.iter().filter(|p| kit::short_name(p) == name).count() < 2 {
        return name.to_owned();
    }
    match Path::new(path).parent().and_then(|d| d.file_name()).and_then(|d| d.to_str()) {
        Some(dir) => format!("{dir}/{name}"),
        None => name.to_owned(),
    }
}

// ---- opening ----------------------------------------------------------------------------------

/// Opens the viewer on `paths[index]`; the arrows go through the pictures of `paths` (what is
/// no picture the window can show is left out, except the one asked for). Nothing for an empty
/// list or an index outside it.
pub fn open<S: AsRef<str>>(state: &mut UiState, paths: &[S], index: usize) {
    let Some(chosen) = paths.get(index).map(AsRef::as_ref) else { return };
    let mut kept: Vec<String> = Vec::new();
    for path in paths.iter().map(AsRef::as_ref) {
        if (path == chosen || crate::thumbs::is_image(path)) && !kept.iter().any(|k| k == path) {
            kept.push(path.to_owned());
        }
    }
    let index = kept.iter().position(|p| p == chosen).unwrap_or(0);
    state.viewer = Some(ViewerState { paths: kept, index, fresh: true, ..ViewerState::default() });
}

/// Opens the viewer on `path`. The arrows go through the pictures beside it that the window
/// knows of: the screenshots of the message or task that took it, else the pictures of the same
/// folder among the open session's and task's files.
pub fn open_path(state: &mut UiState, path: &str) {
    let set = beside(state, path);
    let index = set.iter().position(|p| p == path).unwrap_or(0);
    open(state, &set, index);
}

/// Opens the viewer on the newest of `group`'s versions, compared with the one before it.
pub fn open_versions(state: &mut UiState, group: &Versions) {
    let paths: Vec<&str> = group.versions.iter().map(|(_, p)| p.as_str()).collect();
    open(state, &paths, paths.len().saturating_sub(1));
    if let Some(v) = &mut state.viewer
        && let Some(with) = v.partner()
    {
        v.compare_with(&with);
    }
}

/// The pictures that go with `path`, itself among them.
fn beside(state: &UiState, path: &str) -> Vec<String> {
    let shots = |events: &[craftcrew_proto::AgentEvent]| -> Vec<String> {
        events.iter().filter_map(|e| if let craftcrew_proto::AgentEvent::Screenshot { path, .. } = e { Some(path.clone()) } else { None }).collect()
    };
    let view = state.sessions.view.as_ref();
    if let Some(found) = view.into_iter().flat_map(|v| &v.info.messages).map(|m| shots(&m.events)).find(|s| s.iter().any(|p| p == path)) {
        return found;
    }
    if let Some(detail) = state.detail.as_ref().filter(|d| d.shots.iter().any(|p| p == path)) {
        return detail.shots.clone();
    }
    let folder = Path::new(path).parent();
    let listed = view.into_iter().flat_map(|v| &v.files).chain(state.detail.iter().flat_map(|d| &d.files));
    let mut set: Vec<String> = Vec::new();
    for f in listed {
        if !f.dir && crate::thumbs::is_image(&f.path) && Path::new(&f.path).parent() == folder && !set.contains(&f.path) {
            set.push(f.path.clone());
        }
    }
    if !set.iter().any(|p| p == path) {
        set = vec![path.to_owned()];
    }
    set
}

/// "Use as material": `path` joins the next message's material (once).
pub fn use_as_material(state: &mut UiState, path: &str) {
    // The demo's pictures are made in memory: there is no file to check.
    if state.connection == Connection::Demo {
        if !state.prompt.folders.iter().any(|p| p == path) {
            state.prompt.folders.push(path.to_owned());
        }
    } else {
        state.add_material([std::path::PathBuf::from(path)]);
    }
}

/// "Change this…": the composer gets the picture as material and the start of the request, and
/// the keyboard. What was already written there stays above it.
pub fn change_this(state: &mut UiState, path: &str) {
    use_as_material(state, path);
    let text = &mut state.prompt.text;
    if text.trim().is_empty() {
        text.clear();
    } else if !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str(&format!("Change {}: ", kit::short_name(path)));
    state.screen = Screen::Sessions;
    state.focus_composer = true;
}

// ---- what a file is ---------------------------------------------------------------------------

/// What a picture is on disk.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Facts {
    /// Its width and height in pixels, as stored (before a photo is turned as its EXIF says).
    pub size: Option<[u32; 2]>,
    pub bytes: Option<u64>,
}

/// The size on disk and the pixels of `path` (only the file's head is read for the pixels).
pub fn read_facts(path: &Path) -> Facts {
    let bytes = std::fs::metadata(path).ok().map(|m| m.len());
    let size = image::ImageReader::open(path).ok().and_then(|r| r.with_guessed_format().ok()).and_then(|r| r.into_dimensions().ok());
    Facts { size: size.map(|(w, h)| [w, h]), bytes }
}

/// "1600 × 1200 · 2.4 MB", with what is known.
pub fn facts_text(size: Option<Vec2>, bytes: Option<u64>) -> String {
    let mut parts = Vec::new();
    if let Some(size) = size {
        parts.push(format!("{} × {}", size.x.round() as u32, size.y.round() as u32));
    }
    if let Some(bytes) = bytes {
        parts.push(crate::task_detail::size_text(bytes));
    }
    parts.join(" · ")
}

/// The facts read so far, by path; `None` while a thread reads.
type Known = Arc<Mutex<HashMap<String, Option<Facts>>>>;

fn known(ctx: &egui::Context) -> Known {
    ctx.data_mut(|d| d.get_temp_mut_or_default::<Known>(egui::Id::new("craftcrew-viewer-facts")).clone())
}

/// The facts of `path`, once read; the first ask starts reading them.
fn facts(ctx: &egui::Context, path: &str) -> Option<Facts> {
    let known = known(ctx);
    {
        let mut map = known.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(found) = map.get(path) {
            return *found;
        }
        map.insert(path.to_owned(), None);
    }
    let (ctx, path) = (ctx.clone(), path.to_owned());
    let started = std::thread::Builder::new().name("viewer-facts".into()).spawn(move || {
        let read = read_facts(Path::new(&path));
        known.lock().unwrap_or_else(PoisonError::into_inner).insert(path, Some(read));
        ctx.request_repaint();
    });
    if let Err(e) = started {
        log::warn!("viewer: no thread to read a file's size: {e}");
    }
    None
}

// ---- the window -------------------------------------------------------------------------------

/// One picture as it can be drawn now.
struct Pic {
    path: String,
    texture: Option<TextureHandle>,
    failed: bool,
    /// Its own size in pixels: the file's, else the texture's.
    natural: Option<Vec2>,
    bytes: Option<u64>,
}

impl Pic {
    fn load(ctx: &egui::Context, thumbs: &mut Thumbnails, path: &str) -> Self {
        let (texture, failed) = match thumbs.preview(ctx, path, VIEW_WIDTH) {
            Preview::Ready(texture) => (Some(texture.clone()), false),
            Preview::Loading => (None, false),
            Preview::Failed => (None, true),
        };
        let facts = facts(ctx, path).unwrap_or_default();
        let shown = texture.as_ref().map(TextureHandle::size_vec2);
        let natural = match (facts.size, shown) {
            // A photo turned by its EXIF: the texture is upright, the stored size is not.
            (Some([w, h]), Some(s)) if (w > h) != (s.x > s.y) && w != h => Some(vec2(h as f32, w as f32)),
            (Some([w, h]), _) => Some(vec2(w as f32, h as f32)),
            (None, shown) => shown,
        };
        Self { path: path.to_owned(), texture, failed, natural, bytes: facts.bytes }
    }

    /// The texture to draw at `width` screen pixels: the larger one once the picture is shown
    /// larger than the usual one holds, and is there.
    fn texture_for(&self, ctx: &egui::Context, thumbs: &mut Thumbnails, width: f32) -> Option<TextureHandle> {
        let usual = self.texture.as_ref()?;
        let more_in_file = self.natural.is_some_and(|n| n.x > usual.size_vec2().x * 1.05);
        if more_in_file
            && width > usual.size_vec2().x * 1.1
            && let Preview::Ready(detail) = thumbs.preview(ctx, &self.path, DETAIL_WIDTH)
        {
            return Some(detail.clone());
        }
        Some(usual.clone())
    }
}

/// What the buttons asked for, done once the viewer is back in the state.
#[derive(Default)]
struct Ask {
    close: bool,
    reveal: bool,
    transfer: bool,
    material: bool,
    change: bool,
}

/// The scale at which `size` fits `room` (screen pixels per picture pixel), never above 1.
fn fit_zoom(room: Vec2, size: Vec2, pixels_per_point: f32) -> f32 {
    if size.x <= 0.0 || size.y <= 0.0 {
        return 1.0;
    }
    let room = (room - Vec2::splat(2.0 * PAD)).max(Vec2::splat(8.0)) * pixels_per_point;
    (room.x / size.x).min(room.y / size.y).min(1.0)
}

/// Where a picture of `size` pixels is drawn in `pane`, and its zoom.
fn place(pane: Rect, size: Vec2, zoom: Zoom, pan: Vec2, pixels_per_point: f32) -> (Rect, f32) {
    let (scale, pan) = match zoom {
        Zoom::Fit => (fit_zoom(pane.size(), size, pixels_per_point), Vec2::ZERO),
        Zoom::Scale(s) => (s, pan),
    };
    (Rect::from_center_size(pane.center() + pan, size * scale / pixels_per_point), scale)
}

/// Zooms by `factor` so that what is under `anchor` (the pointer, from the middle of its pane)
/// stays there; `fit` is the zoom the picture has while it fits.
fn zoom_about(v: &mut ViewerState, factor: f32, anchor: Vec2, fit: f32) {
    let (old, pan) = match v.zoom {
        Zoom::Fit => (fit, Vec2::ZERO),
        Zoom::Scale(s) => (s, v.pan),
    };
    if old <= 0.0 {
        return;
    }
    let new = (old * factor).clamp(MIN_ZOOM.min(fit), MAX_ZOOM);
    v.pan = anchor - (anchor - pan) * (new / old);
    v.zoom = Zoom::Scale(new);
}

/// The viewer's keys: the arrows, 0 (fit) and 1 (100%). Esc is the modal's.
fn keys(ctx: &egui::Context, v: &mut ViewerState) {
    // A field that has the keyboard (the composer behind) keeps its arrows and digits.
    if ctx.egui_wants_keyboard_input() {
        return;
    }
    let none = egui::Modifiers::NONE;
    let (left, right, fit, full) = ctx.input_mut(|i| {
        (
            i.consume_key(none, egui::Key::ArrowLeft),
            i.consume_key(none, egui::Key::ArrowRight),
            i.consume_key(none, egui::Key::Num0),
            i.consume_key(none, egui::Key::Num1),
        )
    });
    if left {
        v.step(-1);
    }
    if right {
        v.step(1);
    }
    if fit {
        (v.zoom, v.pan) = (Zoom::Fit, Vec2::ZERO);
    }
    if full {
        (v.zoom, v.pan) = (Zoom::Scale(1.0), Vec2::ZERO);
    }
}

/// The viewer over the window, when one is open.
pub fn show(ctx: &egui::Context, state: &mut UiState, thumbs: &mut Thumbnails, actions: &mut Vec<Action>) {
    let Some(mut v) = state.viewer.take() else { return };
    if v.current().is_none() {
        return;
    }
    if v.fresh {
        v.fresh = false;
        ctx.memory_mut(|m| {
            if let Some(id) = m.focused() {
                m.surrender_focus(id);
            }
        });
        // A file rewritten since it was last looked at is read again.
        known(ctx).lock().unwrap_or_else(PoisonError::into_inner).clear();
    }
    keys(ctx, &mut v);
    let Some(path) = v.current().map(str::to_owned) else { return };
    let in_material = state.prompt.folders.contains(&path);
    let t = TOKENS;
    let screen = ctx.content_rect();
    let size = vec2((screen.width() - 2.0 * EDGE).max(360.0), (screen.height() - 2.0 * EDGE).max(280.0));
    let mut ask = Ask::default();
    let modal = egui::Modal::new(egui::Id::new("craftcrew-viewer"))
        .backdrop_color(Color32::from_black_alpha(200))
        .frame(Frame::NONE.fill(t.bg).stroke(Stroke::new(1.0, t.line_strong)).corner_radius(CornerRadius::same(CARD_RADIUS)))
        .show(ctx, |ui| {
            let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
            let groups = group_versions(&v.paths);
            let (header_rect, rest) = rect.split_top_bottom_at_y(rect.top() + HEADER);
            let (toolbar_rect, rest) = rest.split_top_bottom_at_y(rest.top() + TOOLBAR);
            let (canvas_rect, strip_rect) = if v.paths.len() > 1 { rest.split_top_bottom_at_y(rest.bottom() - STRIP) } else { (rest, Rect::NOTHING) };

            let sides = v.sides();
            let main = Pic::load(ui.ctx(), thumbs, &path);
            let other = v.compare.as_ref().map(|c| Pic::load(ui.ctx(), thumbs, &c.with));
            let panes = panes(canvas_rect, v.compare.as_ref().map(|c| c.mode));
            let ppp = ui.ctx().pixels_per_point();
            let percent = main.natural.map(|n| place(panes.0, n, v.zoom, v.pan, ppp).1 * 100.0);

            header(ui, header_rect, &v, &main, other.as_ref(), sides.as_ref(), &mut ask);
            toolbar(ui, toolbar_rect, &mut v, percent, in_material, &mut ask);
            ui.painter().rect_filled(canvas_rect, CornerRadius::ZERO, t.sidebar);
            canvas(ui, canvas_rect, &mut v, thumbs, &main, other.as_ref(), sides.as_ref());
            if v.paths.len() > 1 {
                strip(ui, strip_rect, &mut v, thumbs, &groups);
            }
            for y in [header_rect.bottom(), toolbar_rect.bottom()] {
                ui.painter().hline(rect.x_range(), y, Stroke::new(1.0, t.line));
            }
        });
    if modal.should_close() || ask.close {
        return;
    }
    state.viewer = Some(v);
    if ask.reveal {
        actions.push(Action::Reveal(path.clone()));
    }
    if ask.material {
        if in_material {
            state.prompt.folders.retain(|p| *p != path);
        } else {
            use_as_material(state, &path);
        }
    }
    if ask.transfer {
        state.viewer = None;
        crate::transfer_screen::open_with_file(state, &path);
    }
    if ask.change {
        state.viewer = None;
        change_this(state, &path);
    }
}

/// A part of the viewer laid out by itself.
fn part(ui: &mut egui::Ui, rect: Rect, id: &str, layout: Layout) -> egui::Ui {
    let mut child = ui.new_child(egui::UiBuilder::new().id_salt(id).max_rect(rect).layout(layout));
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    child
}

/// The name (both names of a comparison), which picture of how many, its pixels and size; Close.
fn header(ui: &mut egui::Ui, rect: Rect, v: &ViewerState, main: &Pic, other: Option<&Pic>, sides: Option<&(String, String)>, ask: &mut Ask) {
    let t = TOKENS;
    let rect = rect.shrink2(vec2(14.0, 0.0));
    let mut right = part(ui, rect, "viewer-close", Layout::right_to_left(Align::Center));
    if right.add(IconButton::new(Icon::X, "Close the viewer").size(30.0)).clicked() {
        ask.close = true;
    }
    let left_rect = Rect::from_min_max(rect.min, pos2(right.min_rect().left() - 12.0, rect.bottom()));
    let mut left = part(ui, left_rect, "viewer-title", Layout::left_to_right(Align::Center));
    left.spacing_mut().item_spacing.x = 12.0;
    let title = match sides {
        Some((a, b)) => format!("Comparing {} and {}", label(a, &v.paths), label(b, &v.paths)),
        None => kit::middle_truncate(&label(&main.path, &v.paths), 64),
    };
    left.label(kit::text(title, font::heading(), t.text)).on_hover_text(&main.path);
    let mut facts = Vec::new();
    if v.paths.len() > 1 {
        facts.push(format!("{} of {}", v.index + 1, v.paths.len()));
    }
    if other.is_none() {
        let own = facts_text(main.natural, main.bytes);
        if !own.is_empty() {
            facts.push(own);
        }
    }
    if !facts.is_empty() {
        left.label(kit::text(facts.join(" · "), font::small(), t.muted));
    }
}

/// Fit, 100% and the zoom; Compare with its layout and its other picture; the actions.
fn toolbar(ui: &mut egui::Ui, rect: Rect, v: &mut ViewerState, percent: Option<f32>, in_material: bool, ask: &mut Ask) {
    let t = TOKENS;
    let wide = rect.width() >= WIDE;
    let rect = rect.shrink2(vec2(14.0, 0.0));
    let mut right = part(ui, rect, "viewer-actions", Layout::right_to_left(Align::Center));
    right.spacing_mut().item_spacing.x = 6.0;
    let change_hint = "Starts a message about this picture: it joins the material and the composer gets the keyboard.";
    let (material_text, material_icon, material_hint) = if in_material {
        ("In the material", Icon::Check, "This picture is in the next message's material. Click to take it out.")
    } else {
        ("Use as material", Icon::Clip, "Adds this picture to the next message's material.")
    };
    if wide {
        ask.change = right.add(Button::secondary("Change this…").icon(Icon::Pencil)).on_hover_text(change_hint).clicked();
        ask.material = right.add(Button::secondary(material_text).icon(material_icon)).on_hover_text(material_hint).clicked();
    } else {
        ask.change = right.add(IconButton::new(Icon::Pencil, "Change this…").secondary().size(30.0)).on_hover_text(change_hint).clicked();
        ask.material = right
            .add(IconButton::new(material_icon, material_text).secondary().selected(in_material).size(30.0))
            .on_hover_text(material_hint)
            .clicked();
    }
    ask.transfer = right.add(IconButton::new(Icon::Swap, "Transfer to…").secondary().size(30.0)).clicked();
    ask.reveal = right.add(IconButton::new(Icon::Reveal, crate::platform::in_file_manager("Show")).secondary().size(30.0)).clicked();

    let left_rect = Rect::from_min_max(rect.min, pos2(right.min_rect().left() - 12.0, rect.bottom()));
    let mut left = part(ui, left_rect, "viewer-zoom", Layout::left_to_right(Align::Center));
    left.spacing_mut().item_spacing.x = 10.0;
    let selected = match v.zoom {
        Zoom::Fit => 0,
        Zoom::Scale(s) if (s - 1.0).abs() < 0.001 => 1,
        Zoom::Scale(_) => usize::MAX,
    };
    match kit::segmented(&mut left, &["Fit", "100%"], selected) {
        Some(0) => (v.zoom, v.pan) = (Zoom::Fit, Vec2::ZERO),
        Some(_) => (v.zoom, v.pan) = (Zoom::Scale(1.0), Vec2::ZERO),
        None => {}
    }
    if let Some(percent) = percent {
        let (zoom_rect, _) = left.allocate_exact_size(vec2(44.0, 20.0), Sense::hover());
        left.painter().text(zoom_rect.left_center(), Align2::LEFT_CENTER, format!("{}%", percent.round() as u32), font::small(), t.muted);
    }
    let can_compare = v.compare.is_some() || v.partner().is_some();
    let chip = left
        .add_enabled(can_compare, Chip::new("Compare").icon(Icon::Layers).selected(v.compare.is_some()).height(28.0))
        .on_hover_text("Puts a second picture beside this one: the version before it, else the picture before it.")
        .on_disabled_hover_text("There is no other picture here to compare with.");
    if chip.clicked() {
        v.toggle_compare();
    }
    let Some(compare) = v.compare.clone() else { return };
    let mode = match kit::segmented(&mut left, &["Side by side", "Slider"], usize::from(compare.mode == CompareMode::Slider)) {
        Some(0) => CompareMode::Side,
        Some(_) => CompareMode::Slider,
        None => compare.mode,
    };
    if mode != compare.mode {
        (v.zoom, v.pan) = (Zoom::Fit, Vec2::ZERO);
    }
    if let Some(c) = &mut v.compare {
        c.mode = mode;
    }
    let others: Vec<String> = v.paths.iter().filter(|p| Some(p.as_str()) != v.current()).cloned().collect();
    if others.len() < 2 {
        return;
    }
    let with = left
        .add(Chip::new(format!("with {}", kit::middle_truncate(&label(&compare.with, &v.paths), 28))).trailing(Icon::ChevronDown).height(28.0))
        .on_hover_text("Choose the picture to compare with.");
    let mut chosen = None;
    egui::Popup::menu(&with).id(egui::Id::new("viewer-compare-with")).show(|ui| {
        ui.set_min_width(240.0);
        egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
            for other in &others {
                let name = label(other, &v.paths);
                let icon = if *other == compare.with { Icon::Check } else { Icon::Image };
                if ui.add(Button::ghost(kit::middle_truncate(&name, 30)).icon(icon).width(228.0)).on_hover_text(other).clicked() {
                    chosen = Some(other.clone());
                    ui.close();
                }
            }
        });
    });
    if let Some(with) = chosen {
        v.compare_with(&with);
    }
}

/// The room of the shown picture, and of the other one of a comparison.
fn panes(canvas: Rect, mode: Option<CompareMode>) -> (Rect, Option<Rect>) {
    match mode {
        None => (canvas, None),
        Some(CompareMode::Slider) => (canvas, Some(canvas)),
        Some(CompareMode::Side) => {
            let (left, right) = canvas.split_left_right_at_x(canvas.center().x);
            (right.with_min_x(right.left() + 1.0), Some(left.with_max_x(left.right() - 1.0)))
        }
    }
}

/// The picture (or the two of a comparison), moved and zoomed by the pointer; the buttons to the
/// picture before and after.
#[allow(clippy::too_many_arguments)]
fn canvas(
    ui: &mut egui::Ui,
    rect: Rect,
    v: &mut ViewerState,
    thumbs: &mut Thumbnails,
    main: &Pic,
    other: Option<&Pic>,
    sides: Option<&(String, String)>,
) {
    let t = TOKENS;
    let ppp = ui.ctx().pixels_per_point();
    let mode = v.compare.as_ref().map(|c| c.mode);
    // In a comparison the earlier picture is on the left, whichever of the two is "shown".
    let main_first = sides.is_some_and(|(first, _)| *first == main.path);
    let (second_pane, first_pane) = panes(rect, mode);
    let (main_pane, other_pane) = match (first_pane, main_first) {
        (Some(first), true) => (first, Some(second_pane)),
        (Some(first), false) => (second_pane, Some(first)),
        (None, _) => (second_pane, None),
    };

    let response = ui.interact(rect, ui.id().with("viewer-canvas"), Sense::click_and_drag());
    let fit = main.natural.map_or(1.0, |n| fit_zoom(main_pane.size(), n, ppp));
    if response.dragged() && main.natural.is_some() {
        if v.zoom == Zoom::Fit {
            v.zoom = Zoom::Scale(fit);
            v.pan = Vec2::ZERO;
        }
        v.pan += response.drag_delta();
    }
    if response.double_clicked() {
        (v.zoom, v.pan) = if v.zoom == Zoom::Fit { (Zoom::Scale(1.0), Vec2::ZERO) } else { (Zoom::Fit, Vec2::ZERO) };
    }
    if let Some(pointer) = response.hover_pos() {
        let (scroll, pinch) = ui.input(|i| (i.smooth_scroll_delta.y, i.zoom_delta()));
        let factor = pinch * (scroll * 0.004).exp();
        if (factor - 1.0).abs() > 0.0005 && main.natural.is_some() {
            let pane = other_pane.filter(|p| mode == Some(CompareMode::Side) && p.contains(pointer)).unwrap_or(main_pane);
            zoom_about(v, factor, pointer - pane.center(), fit);
        }
    }
    // The picture never leaves its room altogether.
    if let (Zoom::Scale(s), Some(n)) = (v.zoom, main.natural) {
        let limit = ((n * s / ppp - main_pane.size()) / 2.0).max(Vec2::ZERO) + Vec2::splat(48.0);
        v.pan = v.pan.clamp(-limit, limit);
    }
    if v.zoom != Zoom::Fit {
        ui.ctx().set_cursor_icon(if response.dragged() {
            egui::CursorIcon::Grabbing
        } else if response.hovered() {
            egui::CursorIcon::Grab
        } else {
            egui::CursorIcon::Default
        });
    }

    let main_rect = main.natural.map(|n| place(main_pane, n, v.zoom, v.pan, ppp).0);
    match (other, other_pane, mode) {
        (Some(other), Some(other_pane), Some(CompareMode::Side)) => {
            let other_rect = other.natural.map(|n| place(other_pane, n, v.zoom, v.pan, ppp).0);
            picture(ui, thumbs, other, other_pane, other_rect, other_pane);
            picture(ui, thumbs, main, main_pane, main_rect, main_pane);
            ui.painter().vline(rect.center().x, rect.y_range(), Stroke::new(2.0, t.line_strong));
            caption(ui, other_pane, false, other, &v.paths);
            caption(ui, main_pane, false, main, &v.paths);
        }
        (Some(other), Some(_), Some(CompareMode::Slider)) => {
            // Two pictures of one shape lie exactly over each other, whatever their pixels.
            let same_shape = match (main.natural, other.natural) {
                (Some(a), Some(b)) if a.y > 0.0 && b.y > 0.0 => ((a.x / a.y) - (b.x / b.y)).abs() < 0.02,
                _ => false,
            };
            let other_rect = if same_shape { main_rect } else { other.natural.map(|n| place(rect, n, v.zoom, v.pan, ppp).0) };
            let over = main_rect.or(other_rect).unwrap_or(rect).intersect(rect);
            let split = v.compare.as_ref().map_or(0.5, |c| c.split).clamp(0.0, 1.0);
            let x = over.left() + over.width() * split;
            let (left_clip, right_clip) = (rect.with_max_x(x), rect.with_min_x(x));
            let (left_pic, left_rect, right_pic, right_rect) =
                if main_first { (main, main_rect, other, other_rect) } else { (other, other_rect, main, main_rect) };
            picture(ui, thumbs, left_pic, rect, left_rect, left_clip);
            picture(ui, thumbs, right_pic, rect, right_rect, right_clip);
            slider(ui, rect, over, x, v);
            caption(ui, rect, false, left_pic, &v.paths);
            caption(ui, rect, true, right_pic, &v.paths);
        }
        _ => picture(ui, thumbs, main, main_pane, main_rect, main_pane),
    }

    if v.paths.len() > 1 {
        let y = rect.center().y;
        if nav(ui, pos2(rect.left() + 30.0, y), true) {
            v.step(-1);
        }
        if nav(ui, pos2(rect.right() - 30.0, y), false) {
            v.step(1);
        }
    }
}

/// One picture at `at` (inside `pane`, cut to `clip`), on a checkerboard that shows through
/// where it is transparent; a word while it loads or when it cannot be shown.
fn picture(ui: &mut egui::Ui, thumbs: &mut Thumbnails, pic: &Pic, pane: Rect, at: Option<Rect>, clip: Rect) {
    let t = TOKENS;
    let painter = ui.painter().with_clip_rect(clip.intersect(pane));
    let shown = at.and_then(|at| pic.texture_for(ui.ctx(), thumbs, at.width() * ui.ctx().pixels_per_point()).map(|texture| (at, texture)));
    let Some((at, texture)) = shown else {
        let tile = Rect::from_center_size(pane.center() - vec2(0.0, 14.0), Vec2::splat(72.0));
        crate::thumbs::paint_placeholder(&painter, tile, pic.failed);
        let words = if pic.failed {
            format!("This picture cannot be shown here. {} finds it for another app.", crate::platform::in_file_manager("Show"))
        } else {
            "Loading…".to_owned()
        };
        painter.text(pos2(pane.center().x, tile.bottom() + 14.0), Align2::CENTER_TOP, words, font::small(), t.muted);
        return;
    };
    let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    let cells = Rect::from_min_size(Pos2::ZERO, at.size() / (2.0 * CHECKER));
    painter.image(checker(ui.ctx()).id(), at, cells, Color32::WHITE);
    painter.image(texture.id(), at, whole, Color32::WHITE);
}

/// The side of one square of the checkerboard (points).
const CHECKER: f32 = 10.0;

/// The checkerboard's four squares as a texture that repeats.
fn checker(ctx: &egui::Context) -> TextureHandle {
    let id = egui::Id::new("craftcrew-viewer-checker");
    if let Some(texture) = ctx.data(|d| d.get_temp::<TextureHandle>(id)) {
        return texture;
    }
    let (a, b) = (Color32::from_rgb(0x2b, 0x2b, 0x33), Color32::from_rgb(0x36, 0x36, 0x40));
    let image = egui::ColorImage::new([2, 2], vec![a, b, b, a]);
    let options = egui::TextureOptions { wrap_mode: egui::TextureWrapMode::Repeat, ..egui::TextureOptions::NEAREST };
    let texture = ctx.load_texture("viewer-checker", image, options);
    ctx.data_mut(|d| d.insert_temp(id, texture.clone()));
    texture
}

/// The name of a compared picture, its version and its size, in a corner of its room.
fn caption(ui: &mut egui::Ui, pane: Rect, right: bool, pic: &Pic, among: &[String]) {
    let t = TOKENS;
    let name = label(&pic.path, among);
    let (_, n) = version_of(&pic.path);
    let mut facts = facts_text(pic.natural, pic.bytes);
    if n > 0 {
        facts = if facts.is_empty() { version_label(n) } else { format!("{} · {facts}", version_label(n)) };
    }
    let width = (pane.width() - 24.0).clamp(60.0, 320.0);
    let min = if right { pos2(pane.right() - 12.0 - width, pane.top() + 12.0) } else { pos2(pane.left() + 12.0, pane.top() + 12.0) };
    let layout = Layout::top_down(if right { Align::Max } else { Align::Min });
    let mut child = part(ui, Rect::from_min_size(min, vec2(width, 60.0)), &format!("viewer-caption-{right}-{}", pic.path), layout);
    Frame::NONE.fill(Color32::from_black_alpha(190)).corner_radius(CornerRadius::same(6)).inner_margin(Margin::symmetric(8, 5)).show(
        &mut child,
        |ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            ui.label(kit::text(kit::middle_truncate(&name, 36), font::small_strong(), t.text)).on_hover_text(&pic.path);
            if !facts.is_empty() {
                ui.label(kit::text(facts, font::caption_regular(), t.muted));
            }
        },
    );
}

/// The slider's line at `x` with its handle; a drag moves it across `over`.
fn slider(ui: &mut egui::Ui, canvas: Rect, over: Rect, x: f32, v: &mut ViewerState) {
    let t = TOKENS;
    let grip = Rect::from_center_size(pos2(x, canvas.center().y), vec2(28.0, canvas.height()));
    let response = ui.interact(grip, ui.id().with("viewer-slider"), Sense::drag()).on_hover_cursor(egui::CursorIcon::ResizeHorizontal);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Slider, true, "Comparison slider"));
    if response.dragged()
        && let Some(pointer) = response.interact_pointer_pos()
        && over.width() > 0.0
        && let Some(c) = &mut v.compare
    {
        c.split = ((pointer.x - over.left()) / over.width()).clamp(0.0, 1.0);
    }
    let painter = ui.painter().with_clip_rect(canvas);
    painter.vline(x, canvas.y_range(), Stroke::new(2.0, t.on_accent));
    let knob = pos2(x, canvas.center().y);
    painter.circle(knob, 13.0, t.accent, Stroke::new(2.0, t.on_accent));
    for side in [-1.0_f32, 1.0] {
        let tip = knob + vec2(side * 6.0, 0.0);
        painter.line_segment([tip - vec2(side * 3.5, 4.0), tip], Stroke::new(1.6, t.on_accent));
        painter.line_segment([tip - vec2(side * 3.5, -4.0), tip], Stroke::new(1.6, t.on_accent));
    }
}

/// A round button at a side of the picture: the picture before (`back`) or after.
fn nav(ui: &mut egui::Ui, center: Pos2, back: bool) -> bool {
    let t = TOKENS;
    let name = if back { "Previous picture" } else { "Next picture" };
    let rect = Rect::from_center_size(center, Vec2::splat(36.0));
    let response = ui.interact(rect, ui.id().with(("viewer-nav", back)), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
    let painter = ui.painter();
    painter.circle(center, 18.0, if response.hovered() { t.hover } else { Color32::from_black_alpha(170) }, Stroke::new(1.0, t.line_strong));
    let side = if back { -1.0 } else { 1.0 };
    let tip = center + vec2(side * 3.5, 0.0);
    let stroke = Stroke::new(1.8, if response.hovered() { t.text } else { t.muted });
    painter.line_segment([tip - vec2(side * 6.0, 6.5), tip], stroke);
    painter.line_segment([tip - vec2(side * 6.0, -6.5), tip], stroke);
    let key = if back { "←" } else { "→" };
    response.on_hover_text(format!("{name} ({key})")).on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

/// The strip at the bottom: a tile for each picture, the versions of one picture as one tile
/// with their count; on the right the shown picture's versions and "Compare last two".
fn strip(ui: &mut egui::Ui, rect: Rect, v: &mut ViewerState, thumbs: &mut Thumbnails, groups: &[Versions]) {
    let t = TOKENS;
    ui.painter().hline(rect.x_range(), rect.top(), Stroke::new(1.0, t.line));
    let rect = rect.shrink2(vec2(14.0, 0.0));
    let current = v.current().map(str::to_owned).unwrap_or_default();
    let own = groups.iter().find(|g| g.holds(&current)).filter(|g| g.len() > 1);
    let mut tiles_rect = rect;
    if let Some(group) = own {
        let mut right = part(ui, rect, "viewer-versions", Layout::right_to_left(Align::Center));
        right.spacing_mut().item_spacing.x = 6.0;
        if let Some((old, new)) = group.last_two()
            && right
                .add(Button::secondary("Compare last two").icon(Icon::Layers).small())
                .on_hover_text(format!("{} beside {}", label(old, &v.paths), label(new, &v.paths)))
                .clicked()
        {
            v.show(new);
            v.compare_with(old);
        }
        for (n, path) in group.versions.iter().rev() {
            if right.add(Chip::new(version_label(*n)).selected(*path == current).height(26.0)).on_hover_text(path).clicked() {
                v.show(path);
            }
        }
        right.label(kit::text(group.count_text(), font::small(), t.muted));
        tiles_rect = rect.with_max_x(right.min_rect().left() - 14.0);
    }
    let mut tiles = part(ui, tiles_rect, "viewer-tiles", Layout::left_to_right(Align::Center));
    egui::ScrollArea::horizontal().id_salt("viewer-strip").auto_shrink([false, false]).show(&mut tiles, |ui| {
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            for group in groups {
                let Some(latest) = group.latest() else { continue };
                let selected = group.holds(&current);
                // A group shows the version that is open, else its newest one.
                let shown = if selected { current.as_str() } else { latest };
                let name = if group.len() > 1 { format!("{} · {}", group.name, group.count_text()) } else { label(latest, &v.paths) };
                let response = tile(ui, thumbs, shown, &name, selected, (group.len() > 1).then_some(group.len()));
                if response.clicked() && !selected {
                    v.show(latest);
                    response.scroll_to_me(Some(Align::Center));
                }
            }
        });
    });
}

/// A picture as a square tile of the strip; `count`: how many versions it stands for.
fn tile(ui: &mut egui::Ui, thumbs: &mut Thumbnails, path: &str, name: &str, selected: bool, count: Option<usize>) -> egui::Response {
    let t = TOKENS;
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(TILE), Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Button, true, selected, name));
    if ui.is_rect_visible(rect) {
        ui.painter().rect_filled(rect, CornerRadius::same(RADIUS), t.raised);
        match thumbs.preview(ui.ctx(), path, crate::thumbs::MAX_WIDTH) {
            Preview::Ready(texture) => {
                let inner = rect.shrink(1.0);
                let uv = crate::apps_screen::cover_uv(texture.size_vec2(), inner.size());
                egui::Image::new((texture.id(), inner.size())).uv(uv).corner_radius(CornerRadius::same(RADIUS - 1)).paint_at(ui, inner);
            }
            Preview::Loading => crate::thumbs::paint_placeholder(ui.painter(), rect, false),
            Preview::Failed => crate::thumbs::paint_placeholder(ui.painter(), rect, true),
        }
        let stroke = if selected {
            Stroke::new(2.0, t.accent)
        } else if response.hovered() {
            Stroke::new(1.0, t.muted)
        } else {
            Stroke::new(1.0, t.line_strong)
        };
        ui.painter().rect_stroke(rect, CornerRadius::same(RADIUS), stroke, StrokeKind::Inside);
        if let Some(count) = count {
            let pill = Rect::from_min_size(rect.right_bottom() - vec2(22.0, 18.0), vec2(20.0, 16.0));
            ui.painter().rect_filled(pill, CornerRadius::same(8), t.accent);
            ui.painter().text(pill.center(), Align2::CENTER_CENTER, count.to_string(), font::caption(), t.on_accent);
        }
    }
    response.on_hover_text(name).on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// One row for a picture's versions in a list of files: the newest version's thumbnail, the
/// name, "3 versions" and "Compare" (the last two, side by side in the viewer). A click on the
/// rest of the row opens the newest version, with the others to step through.
pub fn version_row(ui: &mut egui::Ui, state: &mut UiState, thumbs: &mut Thumbnails, group: &Versions) -> egui::Response {
    let t = TOKENS;
    let Some(latest) = group.latest().map(str::to_owned) else {
        return ui.allocate_response(Vec2::ZERO, Sense::hover());
    };
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 44.0), Sense::click());
    let name = if group.len() > 1 { format!("{} · {}", group.name, group.count_text()) } else { group.name.clone() };
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &name));
    if response.hovered() {
        ui.painter().rect_filled(rect, CornerRadius::same(RADIUS), t.raised);
    }
    let mut row = part(ui, rect.shrink2(vec2(8.0, 0.0)), &format!("version-row-{latest}"), Layout::left_to_right(Align::Center));
    row.spacing_mut().item_spacing.x = 10.0;
    let (thumb, _) = row.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
    match thumbs.preview(row.ctx(), &latest, crate::thumbs::MAX_WIDTH) {
        Preview::Ready(texture) => {
            let uv = crate::apps_screen::cover_uv(texture.size_vec2(), thumb.size());
            egui::Image::new((texture.id(), thumb.size())).uv(uv).corner_radius(CornerRadius::same(5)).paint_at(&row, thumb);
        }
        Preview::Loading => crate::thumbs::paint_placeholder(row.painter(), thumb, false),
        Preview::Failed => crate::thumbs::paint_placeholder(row.painter(), thumb, true),
    }
    let compare_w = if group.len() > 1 { 96.0 } else { 0.0 };
    let chars = (((row.available_width() - compare_w - 96.0) / 7.2).floor() as usize).max(8);
    row.label(kit::text(kit::middle_truncate(&group.name, chars), font::body(), t.text));
    let mut compare = false;
    if group.len() > 1 {
        kit::count_pill(&mut row, group.count_text(), false);
        row.with_layout(Layout::right_to_left(Align::Center), |ui| {
            compare = ui.add(Button::ghost("Compare").icon(Icon::Layers).small()).on_hover_text("The two newest versions, side by side.").clicked();
        });
    }
    if compare {
        open_versions(state, group);
    } else if response.clicked() {
        let paths: Vec<&str> = group.versions.iter().map(|(_, p)| p.as_str()).collect();
        open(state, &paths, paths.len().saturating_sub(1));
    }
    response.on_hover_text(latest)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(list: &[&str]) -> Vec<String> {
        list.iter().map(|p| (*p).to_owned()).collect()
    }

    #[test]
    fn versions_are_read_from_the_name_and_from_the_folder() {
        assert_eq!(version_of("/s/logo-v2.png"), ("/s/logo.png".to_owned(), 2));
        assert_eq!(version_of("/s/logo_v10.png"), ("/s/logo.png".to_owned(), 10));
        assert_eq!(version_of("/s/Poster V3.jpg"), ("/s/Poster.jpg".to_owned(), 3));
        assert_eq!(version_of("/s/vectorcraft/v2/logo.png"), ("/s/vectorcraft/v*/logo.png".to_owned(), 2));
        assert_eq!(version_of(r"C:\s\photocraft\V1\shot.png"), ("C:/s/photocraft/v*/shot.png".to_owned(), 1));
        // The folder is the version; a number in the name under it is part of the name.
        assert_eq!(version_of("/s/vectorcraft/v2/logo-v3.png"), ("/s/vectorcraft/v*/logo-v3.png".to_owned(), 2));
        // No version: itself. A name that only looks like one is left alone.
        for plain in ["/s/logo.png", "/s/v2.png", "/s/nav2.png", "/s/logo-v.png", "/s/video/clip.png", "demo:vectorcraft.png", ".v2"] {
            assert_eq!(version_of(plain), (plain.to_owned(), 0), "{plain}");
        }
    }

    #[test]
    fn versions_of_one_picture_are_one_group_oldest_first() {
        let all = paths(&[
            "/s/poster.png",
            "/s/logo-v2.png",
            "/s/vectorcraft/v2/mark.png",
            "/s/logo-v10.png",
            "/s/logo.png",
            "/s/vectorcraft/v1/mark.png",
            "/s/photocraft/v1/mark.png",
            "/s/logo-v2.png",
        ]);
        let groups = group_versions(&all);
        let shape: Vec<(&str, Vec<u32>)> = groups.iter().map(|g| (g.name.as_str(), g.versions.iter().map(|(n, _)| *n).collect())).collect();
        // In the order each group first came; another app's folder is another picture; the same
        // path twice is once; the picture without a number is the original.
        assert_eq!(shape, [("poster.png", vec![0]), ("logo.png", vec![0, 2, 10]), ("mark.png", vec![1, 2]), ("mark.png", vec![1])]);
        let logo = &groups[1];
        assert_eq!((logo.len(), logo.count_text().as_str()), (3, "3 versions"));
        assert_eq!(logo.latest(), Some("/s/logo-v10.png"));
        assert_eq!(logo.last_two(), Some(("/s/logo-v2.png", "/s/logo-v10.png")));
        assert_eq!(logo.before("/s/logo-v2.png"), Some("/s/logo.png"));
        assert_eq!(logo.before("/s/logo.png"), None);
        assert_eq!(logo.after("/s/logo-v2.png"), Some("/s/logo-v10.png"));
        assert_eq!(groups[0].last_two(), None);
        assert_eq!((version_label(0), version_label(3)), ("original".to_owned(), "v3".to_owned()));
        // Two pictures of one name are told apart by their folder.
        assert_eq!(label("/s/vectorcraft/v1/mark.png", &all), "v1/mark.png");
        assert_eq!(label("/s/poster.png", &all), "poster.png");
    }

    #[test]
    fn opening_keeps_the_pictures_and_the_one_asked_for() {
        let mut state = UiState::default();
        open(&mut state, &["/s/notes.md", "/s/a.png", "/s/clip.mp4", "/s/b.JPG", "/s/a.png"], 3);
        let v = state.viewer.clone().unwrap();
        assert_eq!((v.paths.clone(), v.index, v.fresh), (paths(&["/s/a.png", "/s/b.JPG"]), 1, true));
        // What is asked for is shown even when it is no picture the window can draw.
        open(&mut state, &["/s/a.png", "/s/drawing.svg"], 1);
        assert_eq!(state.viewer.as_ref().unwrap().current(), Some("/s/drawing.svg"));
        // Nothing to open: the viewer that was open stays.
        open(&mut state, &["/s/a.png"], 4);
        open::<&str>(&mut state, &[], 0);
        assert_eq!(state.viewer.as_ref().unwrap().current(), Some("/s/drawing.svg"));
    }

    #[test]
    fn stepping_goes_around_and_a_comparison_follows_the_versions() {
        let mut v = ViewerState { paths: paths(&["/s/a-v1.png", "/s/a-v2.png", "/s/b.png", "/s/c.png"]), ..ViewerState::default() };
        v.step(-1);
        assert_eq!(v.current(), Some("/s/c.png"));
        v.step(1);
        assert_eq!(v.current(), Some("/s/a-v1.png"));
        // The first version is compared with the next one, laid out oldest first.
        assert_eq!(v.partner().as_deref(), Some("/s/a-v2.png"));
        v.toggle_compare();
        assert_eq!(v.sides(), Some(("/s/a-v1.png".to_owned(), "/s/a-v2.png".to_owned())));
        v.zoom = Zoom::Scale(2.0);
        v.step(1);
        assert_eq!((v.current(), v.zoom), (Some("/s/a-v2.png"), Zoom::Fit));
        assert_eq!(v.sides(), Some(("/s/a-v1.png".to_owned(), "/s/a-v2.png".to_owned())));
        // A picture without versions ends the comparison; "Compare" takes the one before it.
        v.step(1);
        assert_eq!((v.current(), v.compare.clone()), (Some("/s/b.png"), None));
        assert_eq!(v.partner().as_deref(), Some("/s/a-v2.png"));
        v.toggle_compare();
        assert_eq!(v.sides(), Some(("/s/a-v2.png".to_owned(), "/s/b.png".to_owned())));
        // A chosen one keeps the layout; itself is no partner.
        if let Some(c) = &mut v.compare {
            (c.mode, c.split) = (CompareMode::Slider, 0.25);
        }
        v.compare_with("/s/c.png");
        v.compare_with("/s/b.png");
        assert_eq!(v.compare, Some(Compare { with: "/s/c.png".to_owned(), mode: CompareMode::Slider, split: 0.25 }));
        assert_eq!(v.sides(), Some(("/s/b.png".to_owned(), "/s/c.png".to_owned())));
        v.toggle_compare();
        assert_eq!(v.compare, None);
        // One picture: nothing to step to or compare with.
        let mut one = ViewerState { paths: paths(&["/s/a.png"]), ..ViewerState::default() };
        one.step(1);
        one.toggle_compare();
        assert_eq!((one.index, one.partner(), one.compare.clone()), (0, None, None));
    }

    #[test]
    fn a_picture_fits_its_room_and_zooms_under_the_pointer() {
        let pane = Rect::from_min_size(pos2(100.0, 50.0), vec2(832.0, 632.0));
        // 1600 × 1200 in 800 × 600 of room: half size; a small picture is not enlarged.
        let (rect, zoom) = place(pane, vec2(1600.0, 1200.0), Zoom::Fit, vec2(30.0, 30.0), 1.0);
        assert_eq!((rect, zoom), (Rect::from_center_size(pane.center(), vec2(800.0, 600.0)), 0.5));
        assert_eq!(place(pane, vec2(200.0, 100.0), Zoom::Fit, Vec2::ZERO, 1.0).1, 1.0);
        // On a screen of two pixels a point, 100% is half as many points.
        let (rect, _) = place(pane, vec2(400.0, 200.0), Zoom::Scale(1.0), vec2(10.0, 0.0), 2.0);
        assert_eq!(rect, Rect::from_center_size(pane.center() + vec2(10.0, 0.0), vec2(200.0, 100.0)));
        // Zooming in twice at a point 100 right of the middle keeps that point of the picture there.
        let mut v = ViewerState::default();
        zoom_about(&mut v, 2.0, vec2(100.0, 0.0), 0.5);
        assert_eq!((v.zoom, v.pan), (Zoom::Scale(1.0), vec2(-100.0, 0.0)));
        zoom_about(&mut v, 100.0, Vec2::ZERO, 0.5);
        assert_eq!(v.zoom, Zoom::Scale(MAX_ZOOM));
        zoom_about(&mut v, 0.000_01, Vec2::ZERO, 0.5);
        assert_eq!(v.zoom, Zoom::Scale(MIN_ZOOM));
    }

    #[test]
    fn the_file_s_pixels_and_size_are_read() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("wide.png");
        image::RgbaImage::from_pixel(64, 24, image::Rgba([10, 20, 30, 255])).save(&path).unwrap();
        let facts = read_facts(&path);
        assert_eq!(facts.size, Some([64, 24]));
        assert_eq!(facts.bytes, Some(std::fs::metadata(&path).unwrap().len()));
        assert_eq!(read_facts(&dir.path().join("none.png")), Facts::default());
        assert_eq!(facts_text(Some(vec2(1600.0, 1200.0)), Some(2_400_000)), "1600 × 1200 · 2.4 MB");
        assert_eq!(facts_text(None, None), "");
    }

    #[test]
    fn material_and_change_this_fill_the_prompt() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("poster.png");
        std::fs::write(&file, b"x").unwrap();
        let path = file.display().to_string();
        let mut state = UiState::default();
        use_as_material(&mut state, &path);
        use_as_material(&mut state, &path);
        assert_eq!(state.prompt.folders, std::slice::from_ref(&path));
        // A file that is gone is refused with a word, as a dropped one is.
        use_as_material(&mut state, "/nowhere/gone.png");
        assert_eq!(state.prompt.folders.len(), 1);
        assert!(state.prompt.error.as_deref().is_some_and(|e| e.contains("gone.png")));
        // "Change this…": the request starts under what was already written.
        state.screen = Screen::Tasks;
        state.prompt.text = "Keep the colors.".into();
        change_this(&mut state, &path);
        assert_eq!(state.prompt.text, "Keep the colors.\nChange poster.png: ");
        assert_eq!((state.screen, state.focus_composer, state.prompt.folders.len()), (Screen::Sessions, true, 1));
        state.prompt.text = "  ".into();
        change_this(&mut state, &path);
        assert_eq!(state.prompt.text, "Change poster.png: ");
    }
}

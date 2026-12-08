//! Videos and sounds a session made, as more than a tile with an extension: a video is a card
//! with its poster, its length and a play mark (a click plays it in the system's player), a sound
//! is a row with play, stop and its length. What a file holds comes from the daemon
//! (`media.info`, `media.poster`: FFmpeg's `ffprobe` and `ffmpeg`), asked for when the file is
//! first drawn and kept by path and size, so a file that was made again is asked about again.
//! Sounds play through the daemon too (`media.play`, as a voice preview does), one at a time.
//!
//! Without FFmpeg the daemon answers an error: the card stays a plain tile that still plays, and
//! says "Install media tools", which leads to the Settings.

use std::collections::{HashMap, VecDeque};
use std::time::{Duration, Instant};

use craftcrew_proto::media::MediaInfo;
use egui::{Align, Color32, CornerRadius, Layout, Rect, Sense, Stroke, Vec2};

use crate::files::FileEntry;
use crate::icons::{self, Icon};
use crate::kit::{self, Button, IconButton};
use crate::shell::Action;
use crate::state::{Screen, UiState};
use crate::theme::{RADIUS, TOKENS, font};
use crate::thumbs::Thumbnails;

/// How many `media.info` / `media.poster` calls are on their way at once: each runs a program.
pub const AT_ONCE: usize = 4;
/// After the daemon said FFmpeg is missing, nothing is asked for this long (then once more: it
/// may have been installed meanwhile).
const NO_TOOLS_FOR: Duration = Duration::from_secs(20);
/// A video's card in an answer: its picture's size (as a picture a message made).
pub const CARD: Vec2 = Vec2::new(168.0, 112.0);
/// The width a poster is decoded at.
pub const POSTER_PIXELS: usize = 336;
/// The longer side the daemon makes a poster with.
const POSTER_MAX_PX: u32 = 640;
/// A sound's row in an answer.
const SOUND: Vec2 = Vec2::new(280.0, 36.0);

/// What was asked of the daemon about a file.
#[derive(Clone, Debug, PartialEq)]
enum Load<T> {
    /// Waiting to be sent, or for the answer.
    Asked,
    Ready(T),
    /// Why not; not asked again while the file is as it was.
    Failed(String),
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Entry {
    info: Option<Load<MediaInfo>>,
    /// The poster's PNG, as the daemon keeps it.
    poster: Option<Load<String>>,
}

/// A call the window owes the daemon.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Want {
    /// `media.info {path}` for the file of this size.
    Info(String, u64),
    /// `media.poster {path, max_px}`.
    Poster(String, u64),
    /// `media.play {path}`.
    Play(String),
    /// `media.stop`.
    Stop,
}

impl Want {
    /// The method and its params.
    pub fn request(&self) -> (&'static str, serde_json::Value) {
        match self {
            Want::Info(path, _) => ("media.info", serde_json::json!({"path": path})),
            Want::Poster(path, _) => ("media.poster", serde_json::json!({"path": path, "max_px": POSTER_MAX_PX})),
            Want::Play(path) => ("media.play", serde_json::json!({"path": path})),
            Want::Stop => ("media.stop", serde_json::Value::Null),
        }
    }
}

/// What the daemon answered.
#[derive(Clone, Debug, PartialEq)]
pub enum MediaEvent {
    Info {
        path: String,
        size: u64,
        result: Result<MediaInfo, String>,
    },
    /// The poster's PNG file.
    Poster {
        path: String,
        size: u64,
        result: Result<String, String>,
    },
    /// `media.play` failed: nothing is heard.
    PlayFailed {
        path: String,
        error: String,
    },
    /// `media.playing`, asked while a sound plays.
    Playing(bool),
}

/// The sound heard now.
#[derive(Clone, Debug, PartialEq)]
pub struct Playing {
    pub path: String,
    pub since: Instant,
    /// Its length, when the daemon said it: the row turns back to "play" by itself after it.
    pub duration: Option<Duration>,
}

/// What a poster is, for drawing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Poster<'a> {
    /// The PNG to draw.
    Ready(&'a str),
    Loading,
    /// No picture can be made of it (a sound, a broken file, FFmpeg missing).
    None,
}

/// The videos and sounds the window knows about, and the one playing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Media {
    entries: HashMap<(String, u64), Entry>,
    /// Asked for by what was drawn, not sent yet.
    queue: VecDeque<Want>,
    /// `media.info` / `media.poster` calls without an answer yet.
    in_flight: usize,
    pub playing: Option<Playing>,
    /// The daemon said FFmpeg is not installed: what it said, and when.
    no_tools: Option<(String, Instant)>,
}

/// Whether an error of `media.info` / `media.poster` says that FFmpeg's programs are missing.
fn says_no_tools(error: &str) -> bool {
    let e = error.to_ascii_lowercase();
    (e.contains("ffmpeg") || e.contains("ffprobe")) && (e.contains("not found") || e.contains("not installed") || e.contains("install"))
}

impl Media {
    fn entry(&mut self, path: &str, size: u64) -> &mut Entry {
        self.entries.entry((path.to_owned(), size)).or_default()
    }

    /// A call failed: remembered when it was for want of FFmpeg.
    fn failed(&mut self, error: &str) {
        if says_no_tools(error) {
            self.no_tools = Some((error.to_owned(), Instant::now()));
        }
    }

    /// Whether the daemon said (lately) that FFmpeg is missing.
    pub fn no_tools(&self) -> bool {
        self.no_tools.as_ref().is_some_and(|(_, at)| at.elapsed() < NO_TOOLS_FOR)
    }

    /// What the daemon said about the missing tools.
    pub fn no_tools_text(&self) -> Option<&str> {
        self.no_tools.as_ref().map(|(text, _)| text.as_str())
    }

    /// What the file holds, once the daemon said; the first ask sends for it.
    pub fn info(&mut self, path: &str, size: u64) -> Option<&MediaInfo> {
        let blocked = self.no_tools();
        let known = self.entries.get(&(path.to_owned(), size)).is_some_and(|e| e.info.is_some());
        if !known && !blocked {
            self.entry(path, size).info = Some(Load::Asked);
            self.queue.push_back(Want::Info(path.to_owned(), size));
        }
        match self.entries.get(&(path.to_owned(), size)).and_then(|e| e.info.as_ref()) {
            Some(Load::Ready(info)) => Some(info),
            _ => None,
        }
    }

    /// The file's length in seconds, once known.
    pub fn duration(&mut self, path: &str, size: u64) -> Option<f64> {
        self.info(path, size).and_then(|i| i.duration_s)
    }

    /// The poster of the video at `path`; the first ask sends for it.
    pub fn poster(&mut self, path: &str, size: u64) -> Poster<'_> {
        let blocked = self.no_tools();
        let known = self.entries.get(&(path.to_owned(), size)).is_some_and(|e| e.poster.is_some());
        if !known {
            if blocked {
                return Poster::None;
            }
            self.entry(path, size).poster = Some(Load::Asked);
            self.queue.push_back(Want::Poster(path.to_owned(), size));
        }
        match self.entries.get(&(path.to_owned(), size)).and_then(|e| e.poster.as_ref()) {
            Some(Load::Ready(png)) => Poster::Ready(png),
            Some(Load::Asked) => Poster::Loading,
            Some(Load::Failed(_)) | None => Poster::None,
        }
    }

    /// Why the last call about the file failed, when it did.
    pub fn error(&self, path: &str, size: u64) -> Option<&str> {
        let e = self.entries.get(&(path.to_owned(), size))?;
        match (&e.poster, &e.info) {
            (Some(Load::Failed(error)), _) | (_, Some(Load::Failed(error))) => Some(error),
            _ => None,
        }
    }

    /// The calls to send now: playing and stopping at once, questions about files [`AT_ONCE`] at
    /// a time. Nothing while `connected` is false: they wait for the daemon.
    pub fn take(&mut self, connected: bool) -> Vec<Want> {
        if !connected {
            return Vec::new();
        }
        let mut out = Vec::new();
        let mut later = VecDeque::new();
        while let Some(want) = self.queue.pop_front() {
            match want {
                Want::Play(_) | Want::Stop => out.push(want),
                _ if self.in_flight < AT_ONCE => {
                    self.in_flight += 1;
                    out.push(want);
                }
                _ => later.push_back(want),
            }
        }
        self.queue = later;
        out
    }

    /// What the daemon answered. Returns an error to tell the user (a sound that did not play).
    pub fn apply(&mut self, event: MediaEvent) -> Option<(String, String)> {
        match event {
            MediaEvent::Info { path, size, result } => {
                self.in_flight = self.in_flight.saturating_sub(1);
                match &result {
                    Err(e) => self.failed(e),
                    Ok(_) => self.no_tools = None,
                }
                self.entry(&path, size).info = Some(match result {
                    Ok(info) => Load::Ready(info),
                    Err(e) => Load::Failed(e),
                });
            }
            MediaEvent::Poster { path, size, result } => {
                self.in_flight = self.in_flight.saturating_sub(1);
                match &result {
                    Err(e) => self.failed(e),
                    Ok(_) => self.no_tools = None,
                }
                self.entry(&path, size).poster = Some(match result {
                    Ok(png) => Load::Ready(png),
                    Err(e) => Load::Failed(e),
                });
            }
            MediaEvent::PlayFailed { path, error } => {
                if self.playing.as_ref().is_some_and(|p| p.path == path) {
                    self.playing = None;
                }
                let name = kit::short_name(&path).to_owned();
                return Some((format!("Could not play {name}."), error));
            }
            MediaEvent::Playing(heard) => {
                // A sound started a moment ago may not be heard yet.
                if !heard && self.playing.as_ref().is_some_and(|p| p.since.elapsed() > Duration::from_millis(1500)) {
                    self.playing = None;
                }
            }
        }
        // FFmpeg is missing: what waits to be asked would only fail the same way.
        if self.no_tools() {
            for want in std::mem::take(&mut self.queue) {
                match want {
                    Want::Info(path, size) => self.entry(&path, size).info = None,
                    Want::Poster(path, size) => self.entry(&path, size).poster = None,
                    other => self.queue.push_back(other),
                }
            }
        }
        None
    }

    /// The window lost the daemon: what was asked and not answered is asked again once it is back.
    pub fn disconnected(&mut self) {
        self.in_flight = 0;
        self.queue.clear();
        self.playing = None;
        for e in self.entries.values_mut() {
            if e.info == Some(Load::Asked) {
                e.info = None;
            }
            if e.poster == Some(Load::Asked) {
                e.poster = None;
            }
        }
    }

    pub fn is_playing(&self, path: &str) -> bool {
        self.playing.as_ref().is_some_and(|p| p.path == path)
    }

    /// Play the sound at `path` (whatever played stops), or stop it when it is the one playing.
    pub fn toggle(&mut self, path: &str, size: u64) {
        if self.is_playing(path) {
            self.stop();
            return;
        }
        let duration = self.duration(path, size).filter(|s| s.is_finite() && *s >= 0.0).map(Duration::from_secs_f64);
        self.queue.retain(|w| !matches!(w, Want::Play(_) | Want::Stop));
        self.queue.push_back(Want::Play(path.to_owned()));
        self.playing = Some(Playing { path: path.to_owned(), since: Instant::now(), duration });
    }

    pub fn stop(&mut self) {
        if self.playing.take().is_some() {
            self.queue.retain(|w| !matches!(w, Want::Play(_) | Want::Stop));
            self.queue.push_back(Want::Stop);
        }
    }

    /// A sound that has played to its end is no longer "playing". Returns how long until the
    /// next look is due, while one plays.
    pub fn tick(&mut self) -> Option<Duration> {
        let playing = self.playing.as_ref()?;
        if let Some(length) = playing.duration
            && playing.since.elapsed() > length + Duration::from_millis(400)
        {
            self.playing = None;
            return None;
        }
        Some(Duration::from_millis(250))
    }

    /// What a file holds, said by the sample state instead of a daemon.
    pub fn set_info(&mut self, path: &str, size: u64, info: MediaInfo) {
        self.entry(path, size).info = Some(Load::Ready(info));
    }

    /// A file's poster, said by the sample state: `png` names a picture the thumbnails have.
    pub fn set_poster(&mut self, path: &str, size: u64, png: &str) {
        self.entry(path, size).poster = Some(Load::Ready(png.to_owned()));
    }
}

/// A length as a player shows it: `0:07`, `1:05`, `1:02:03`.
pub fn length_text(seconds: f64) -> String {
    let s = if seconds.is_finite() && seconds > 0.0 { seconds.round() as u64 } else { 0 };
    match s / 3600 {
        0 => format!("{}:{:02}", s / 60, s % 60),
        h => format!("{h}:{:02}:{:02}", (s % 3600) / 60, s % 60),
    }
}

/// What a file holds in a few words, for a hover: "1920 × 1080 · 0:12 · h264".
pub fn facts(info: &MediaInfo) -> String {
    let mut parts = Vec::new();
    if let (Some(w), Some(h)) = (info.width, info.height) {
        parts.push(format!("{w} × {h}"));
    }
    if let Some(s) = info.duration_s {
        parts.push(length_text(s));
    }
    if let Some(codec) = info.video_codec.as_deref().or(info.audio_codec.as_deref()) {
        parts.push(codec.to_owned());
    }
    parts.join(" · ")
}

/// Whether sounds are played by the daemon here (`afplay`); elsewhere the system's player opens.
pub const PLAYS_HERE: bool = matches!(crate::platform::Os::CURRENT, crate::platform::Os::Mac);

/// "Install media tools": where to go when the daemon has no FFmpeg.
fn install_hint(ui: &mut egui::Ui, state: &mut UiState) {
    let why = state.media.no_tools_text().unwrap_or("FFmpeg was not found.").to_owned();
    let hint = ui
        .add(Button::ghost("Install media tools").small())
        .on_hover_text(format!("{why}\nWithout it a video has no picture and no length here; it still plays. Opens the Settings."));
    if hint.clicked() {
        state.screen = Screen::Settings;
    }
}

/// A video a message made: its poster with a play mark and its length, its name under it. A click
/// plays it in the system's player; the icon beside the name shows it in the file manager.
pub fn video_card(ui: &mut egui::Ui, state: &mut UiState, thumbs: &mut Thumbnails, f: &FileEntry, actions: &mut Vec<Action>) {
    let t = TOKENS;
    const CAPTION: f32 = 22.0;
    let (rect, response) = ui.allocate_exact_size(CARD + Vec2::new(0.0, CAPTION), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, format!("Play {}", f.name)));
    let picture = Rect::from_min_size(rect.min, CARD);
    let hovered = response.hovered();
    let info = state.media.info(&f.path, f.size).cloned();
    let poster = match state.media.poster(&f.path, f.size) {
        Poster::Ready(png) => Some(Some(png.to_owned())),
        Poster::Loading => Some(None),
        Poster::None => None,
    };
    let no_tools = state.media.no_tools();
    // Whether there is no picture to show: none can be made, or the one made cannot be read.
    let plain = match &poster {
        Some(Some(png)) => crate::sessions_screen::paint_preview(ui, thumbs, png, POSTER_PIXELS, picture, hovered, false),
        Some(None) => {
            let stroke = Stroke::new(1.0, if hovered { t.accent } else { t.line });
            ui.painter().rect(picture, CornerRadius::same(RADIUS), t.bg, stroke, egui::StrokeKind::Inside);
            false
        }
        None => true,
    };
    let painter = ui.painter().clone();
    if plain {
        // A plain tile by type; it plays all the same.
        painter.rect(picture, CornerRadius::same(RADIUS), t.bg, Stroke::new(1.0, if hovered { t.accent } else { t.line }), egui::StrokeKind::Inside);
        let tile = Rect::from_center_size(picture.center() - Vec2::new(0.0, if no_tools { 16.0 } else { 0.0 }), Vec2::splat(44.0));
        kit::paint_file_tile(&painter, tile, &f.name, false);
    } else {
        // The play mark over the picture.
        let mark = Rect::from_center_size(picture.center(), Vec2::splat(if hovered { 40.0 } else { 36.0 }));
        painter.circle_filled(mark.center(), mark.width() / 2.0, Color32::from_black_alpha(150));
        painter.circle_stroke(mark.center(), mark.width() / 2.0, Stroke::new(1.0, Color32::from_white_alpha(70)));
        icons::paint(&painter, Rect::from_center_size(mark.center() + Vec2::new(1.0, 0.0), Vec2::splat(16.0)), Icon::Play, Color32::WHITE, 1.8);
    }
    // The length, bottom right, as a label of its own.
    if let Some(seconds) = info.as_ref().and_then(|i| i.duration_s) {
        let text = length_text(seconds);
        let galley = painter.layout_no_wrap(text.clone(), font::caption(), Color32::WHITE);
        let badge = Rect::from_min_size(picture.right_bottom() - galley.size() - Vec2::new(14.0, 10.0), galley.size() + Vec2::new(8.0, 4.0));
        painter.rect_filled(badge, CornerRadius::same(4), Color32::from_black_alpha(170));
        let mut child =
            ui.new_child(egui::UiBuilder::new().max_rect(badge.shrink2(Vec2::new(4.0, 2.0))).layout(Layout::left_to_right(Align::Center)));
        child.add(egui::Label::new(kit::text(text, font::caption(), Color32::WHITE)).selectable(false));
    }
    // The name, and "show in the file manager" at its right.
    let reveal = Rect::from_min_size(egui::pos2(rect.right() - 20.0, picture.bottom() + 1.0), Vec2::splat(20.0));
    let name = crate::sessions_screen::one_line(ui, &f.name, font::small(), rect.width() - 28.0);
    painter.galley(egui::pos2(rect.left() + 2.0, picture.bottom() + (CAPTION - name.size().y) / 2.0), name, if hovered { t.text } else { t.muted });
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(reveal).layout(Layout::left_to_right(Align::Center)));
    if child.add(IconButton::new(Icon::Reveal, crate::platform::in_file_manager(&format!("Show {}", f.name))).size(20.0)).clicked() {
        actions.push(Action::Reveal(f.path.clone()));
    }
    // FFmpeg is missing: the way to get it, in the tile.
    if plain && no_tools {
        let at = Rect::from_center_size(picture.center() + Vec2::new(0.0, 30.0), Vec2::new(CARD.x - 12.0, 26.0));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(at).layout(Layout::centered_and_justified(egui::Direction::LeftToRight)));
        install_hint(&mut child, state);
    }
    let about = info.as_ref().map(facts).filter(|a| !a.is_empty());
    let hint = match (about, state.media.error(&f.path, f.size)) {
        (Some(about), _) => format!("{} · {about} — click to play it in the system's player", f.rel()),
        (None, Some(error)) if !no_tools => format!("{} — click to play it in the system's player\n{error}", f.rel()),
        _ => format!("{} — click to play it in the system's player", f.rel()),
    };
    let response = response.on_hover_text(hint).on_hover_cursor(egui::CursorIcon::PointingHand);
    crate::sessions_screen::file_menu(&response, state, f, actions);
    if response.clicked() {
        actions.push(Action::Open(f.path.clone()));
    }
}

/// A video as a small square in a list of files: its poster (or a tile by type) with a play
/// mark. A click plays it in the system's player.
pub fn video_tile(ui: &mut egui::Ui, state: &mut UiState, thumbs: &mut Thumbnails, f: &FileEntry, size: f32, actions: &mut Vec<Action>) {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, format!("Play {}", f.name)));
    let poster = match state.media.poster(&f.path, f.size) {
        Poster::Ready(png) => Some(png.to_owned()),
        Poster::Loading | Poster::None => None,
    };
    let plain = match &poster {
        Some(png) => crate::sessions_screen::paint_preview(ui, thumbs, png, 96, rect, response.hovered(), true),
        None => true,
    };
    if plain {
        kit::paint_file_tile(ui.painter(), rect.shrink(2.0), &f.name, false);
    } else {
        ui.painter().circle_filled(rect.center(), size * 0.28, Color32::from_black_alpha(150));
        icons::paint(
            ui.painter(),
            Rect::from_center_size(rect.center() + Vec2::new(0.5, 0.0), Vec2::splat(size * 0.3)),
            Icon::Play,
            Color32::WHITE,
            1.6,
        );
    }
    if response.on_hover_text("Click to play it in the system's player").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
        actions.push(Action::Open(f.path.clone()));
    }
}

/// The length of a video or a sound for a line of a file list ("0:15"; a sound that plays:
/// "0:03 / 0:15"); `None` for any other file, and until the daemon said.
pub fn length_of(state: &mut UiState, f: &FileEntry) -> Option<String> {
    match f.kind {
        crate::files::FileKind::Audio => sound_length(state, f),
        crate::files::FileKind::Video => state.media.duration(&f.path, f.size).map(length_text),
        _ => None,
    }
}

/// The square play / stop button of a sound: plays it through the daemon (or, where the daemon
/// cannot, opens the system's player) and stops it while it is heard.
pub fn sound_button(ui: &mut egui::Ui, state: &mut UiState, f: &FileEntry, size: f32, actions: &mut Vec<Action>) -> egui::Response {
    let playing = state.media.is_playing(&f.path);
    let (icon, hint) = if playing { (Icon::Stop, format!("Stop {}", f.name)) } else { (Icon::Play, format!("Play {}", f.name)) };
    let button = ui.add(IconButton::new(icon, hint).secondary().size(size).selected(playing));
    if button.clicked() {
        if PLAYS_HERE {
            state.media.toggle(&f.path, f.size);
        } else {
            actions.push(Action::Open(f.path.clone()));
        }
    }
    button
}

/// A sound's length for its row: "0:15", and "0:03 / 0:15" while it plays.
pub fn sound_length(state: &mut UiState, f: &FileEntry) -> Option<String> {
    let length = state.media.duration(&f.path, f.size);
    let heard = state.media.playing.as_ref().filter(|p| p.path == f.path).map(|p| p.since.elapsed().as_secs_f64());
    match (heard, length) {
        (Some(heard), Some(length)) => Some(format!("{} / {}", length_text(heard.min(length)), length_text(length))),
        (Some(heard), None) => Some(length_text(heard)),
        (None, Some(length)) => Some(length_text(length)),
        (None, None) => None,
    }
}

/// A sound a message made: play / stop, its name, its length; a secondary click offers the file
/// manager and Transfer.
pub fn sound_row(ui: &mut egui::Ui, state: &mut UiState, f: &FileEntry, actions: &mut Vec<Action>) {
    let t = TOKENS;
    let width = SOUND.x.min(ui.available_width().max(160.0));
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, SOUND.y), Sense::click());
    let playing = state.media.is_playing(&f.path);
    let stroke = Stroke::new(
        1.0,
        if playing {
            t.accent
        } else if response.hovered() {
            t.line_strong
        } else {
            t.line
        },
    );
    ui.painter().rect(rect, CornerRadius::same(RADIUS), t.raised, stroke, egui::StrokeKind::Inside);
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink2(Vec2::new(5.0, 0.0))).layout(Layout::left_to_right(Align::Center)));
    child.spacing_mut().item_spacing.x = 8.0;
    sound_button(&mut child, state, f, 26.0, actions);
    let length = sound_length(state, f);
    let length_width = length.as_ref().map_or(0.0, |l| child.painter().layout_no_wrap(l.clone(), font::small(), t.muted).size().x + 8.0);
    let room = (child.available_width() - length_width - 30.0).max(40.0);
    let name = crate::sessions_screen::one_line(&child, &f.name, font::mono(), room);
    let (at, named) = child.allocate_exact_size(name.size(), Sense::hover());
    named.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, &f.name));
    child.painter().galley(at.min, name, t.text);
    child.with_layout(Layout::right_to_left(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        if ui.add(IconButton::new(Icon::Reveal, crate::platform::in_file_manager(&format!("Show {}", f.name))).size(24.0)).clicked() {
            actions.push(Action::Reveal(f.path.clone()));
        }
        if let Some(length) = length {
            ui.add(egui::Label::new(kit::text(length, font::small(), if playing { t.accent_text } else { t.muted })).selectable(false));
        }
    });
    if playing {
        // The row counts the seconds while it is heard.
        ui.ctx().request_repaint_after(Duration::from_millis(250));
    }
    let hint = match state.media.info(&f.path, f.size).map(facts).filter(|a| !a.is_empty()) {
        Some(about) => format!("{} · {about}", f.rel()),
        None => f.rel(),
    };
    let response = response.on_hover_text(hint);
    crate::sessions_screen::file_menu(&response, state, f, actions);
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use craftcrew_proto::media::MediaKind;

    use super::*;

    fn video(seconds: f64) -> MediaInfo {
        MediaInfo {
            kind: MediaKind::Video,
            width: Some(1920),
            height: Some(1080),
            duration_s: Some(seconds),
            fps: Some(30.0),
            video_codec: Some("h264".into()),
            audio_codec: Some("aac".into()),
            channels: Some(2),
            bytes: 10,
        }
    }

    #[test]
    fn lengths_and_facts_in_words() {
        assert_eq!(
            [0.0, 7.4, 65.0, 3_723.0, f64::NAN, -3.0].map(length_text),
            ["0:00".to_owned(), "0:07".into(), "1:05".into(), "1:02:03".into(), "0:00".into(), "0:00".into()]
        );
        assert_eq!(facts(&video(12.5)), "1920 × 1080 · 0:13 · h264");
        let sound = MediaInfo { kind: MediaKind::Audio, width: None, height: None, video_codec: None, fps: None, ..video(3.0) };
        assert_eq!(facts(&sound), "0:03 · aac");
    }

    #[test]
    fn a_file_is_asked_about_once_and_again_when_it_changed() {
        let mut m = Media::default();
        assert!(m.info("/s/a.mp4", 10).is_none());
        assert_eq!(m.poster("/s/a.mp4", 10), Poster::Loading);
        assert!(m.info("/s/a.mp4", 10).is_none());
        // Nothing is sent while the daemon is away.
        assert!(m.take(false).is_empty());
        assert_eq!(m.take(true), [Want::Info("/s/a.mp4".into(), 10), Want::Poster("/s/a.mp4".into(), 10)]);
        assert!(m.take(true).is_empty(), "asked once");
        assert_eq!(m.apply(MediaEvent::Info { path: "/s/a.mp4".into(), size: 10, result: Ok(video(12.0)) }), None);
        m.apply(MediaEvent::Poster { path: "/s/a.mp4".into(), size: 10, result: Ok("/c/posters/1.png".into()) });
        assert_eq!(m.duration("/s/a.mp4", 10), Some(12.0));
        assert_eq!(m.poster("/s/a.mp4", 10), Poster::Ready("/c/posters/1.png"));
        // Made again (another size): asked again.
        assert!(m.info("/s/a.mp4", 11).is_none());
        assert_eq!(m.take(true), [Want::Info("/s/a.mp4".into(), 11)]);
        assert_eq!(Want::Poster("/s/a.mp4".into(), 1).request(), ("media.poster", serde_json::json!({"path": "/s/a.mp4", "max_px": 640})));
    }

    #[test]
    fn only_a_few_questions_are_on_their_way_at_once() {
        let mut m = Media::default();
        for n in 0..10 {
            m.info(&format!("/s/{n}.mp4"), 1);
        }
        assert_eq!(m.take(true).len(), AT_ONCE);
        assert!(m.take(true).is_empty());
        m.apply(MediaEvent::Info { path: "/s/0.mp4".into(), size: 1, result: Ok(video(1.0)) });
        assert_eq!(m.take(true), [Want::Info("/s/4.mp4".into(), 1)]);
        // Playing never waits behind them.
        m.toggle("/s/voice.wav", 3);
        assert_eq!(m.take(true), [Want::Play("/s/voice.wav".into())]);
    }

    #[test]
    fn without_ffmpeg_nothing_more_is_asked_for_a_while() {
        let mut m = Media::default();
        for n in 0..6 {
            m.poster(&format!("/s/{n}.mp4"), 1);
        }
        assert_eq!(m.take(true).len(), AT_ONCE);
        let missing = "ffmpeg was not found: install FFmpeg (macOS: `brew install ffmpeg`) so CraftCrew can read videos and sound";
        m.apply(MediaEvent::Poster { path: "/s/0.mp4".into(), size: 1, result: Err(missing.into()) });
        assert!(m.no_tools() && m.no_tools_text() == Some(missing));
        assert_eq!(m.poster("/s/0.mp4", 1), Poster::None);
        assert_eq!(m.error("/s/0.mp4", 1), Some(missing));
        // The two that waited are not sent, and a new file is not asked about.
        assert!(m.take(true).is_empty());
        assert_eq!(m.poster("/s/9.mp4", 1), Poster::None);
        assert!(m.take(true).is_empty());
        // Another error is the file's own, not the tools'.
        let mut other = Media::default();
        other.poster("/s/a.wav", 1);
        other.take(true);
        other.apply(MediaEvent::Poster { path: "/s/a.wav".into(), size: 1, result: Err("no picture: a.wav is a sound file".into()) });
        assert!(!other.no_tools());
    }

    #[test]
    fn one_sound_plays_and_it_stops() {
        let mut m = Media::default();
        m.set_info("/s/voice.wav", 3, MediaInfo { duration_s: Some(0.0), ..video(0.0) });
        m.toggle("/s/voice.wav", 3);
        assert!(m.is_playing("/s/voice.wav"));
        assert_eq!(m.take(true), [Want::Play("/s/voice.wav".into())]);
        // Another one: the first is no longer the one playing (the daemon stops it itself).
        m.toggle("/s/music.mp3", 5);
        assert!(m.is_playing("/s/music.mp3") && !m.is_playing("/s/voice.wav"));
        // (Its length is asked for with it: the row counts up to it.)
        assert_eq!(m.take(true), [Want::Info("/s/music.mp3".into(), 5), Want::Play("/s/music.mp3".into())]);
        // The same one again: stop.
        m.toggle("/s/music.mp3", 5);
        assert!(m.playing.is_none());
        assert_eq!(m.take(true), [Want::Stop]);
        m.stop();
        assert!(m.take(true).is_empty(), "nothing to stop");
        // It did not play: said, and nothing is "playing".
        m.toggle("/s/music.mp3", 5);
        let told = m.apply(MediaEvent::PlayFailed { path: "/s/music.mp3".into(), error: "cannot run afplay".into() });
        assert_eq!(told, Some(("Could not play music.mp3.".to_owned(), "cannot run afplay".to_owned())));
        assert!(m.playing.is_none());
        // A sound of a known length ends by itself.
        m.toggle("/s/voice.wav", 3);
        m.playing.as_mut().unwrap().since = Instant::now() - Duration::from_secs(2);
        assert_eq!(m.tick(), None);
        assert!(m.playing.is_none());
        // One of an unknown length ends when the daemon says nothing is heard.
        m.toggle("/s/music.mp3", 5);
        assert!(m.tick().is_some());
        m.apply(MediaEvent::Playing(false));
        assert!(m.playing.is_some(), "it only just started");
        m.playing.as_mut().unwrap().since = Instant::now() - Duration::from_secs(3);
        m.apply(MediaEvent::Playing(true));
        assert!(m.playing.is_some());
        m.apply(MediaEvent::Playing(false));
        assert!(m.playing.is_none());
    }
}

//! Thumbnails of pictures in task and session folders (screenshots and what the agents made):
//! PNG, JPEG, WebP, GIF (its first frame), TIFF and BMP, decoded and made smaller by a few
//! worker threads, then kept as textures by path and width. A file is looked at again while it
//! is shown, so a picture an agent rewrote is the one on screen, and a file that could not be
//! read (it was still being written) is read again once it changed. The textures the window
//! has not shown for the longest go first when they pass [`MAX_BYTES`].

use std::collections::HashMap;
use std::path::Path;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime};

use egui::{Align2, Color32, ColorImage, Rect, TextureHandle, TextureOptions, Vec2};

use crate::icons::{self, Icon};
use crate::theme::{TOKENS, font};

/// The widest a thumbnail is kept (pixels); a card shows it smaller still.
pub const MAX_WIDTH: usize = 640;
/// The file name extensions (lower case) of the pictures a thumbnail can be made of.
pub const IMAGE_EXTENSIONS: [&str; 8] = ["png", "jpg", "jpeg", "webp", "gif", "tif", "tiff", "bmp"];
/// What the kept textures may take together (4 bytes a pixel).
pub const MAX_BYTES: usize = 256 * 1024 * 1024;
/// How often a shown file is looked at again (its time of change and size).
pub const RECHECK: Duration = Duration::from_secs(1);
/// The threads that read and decode.
const WORKERS: usize = 3;

/// Whether `ext` (without the dot, any case) is one of [`IMAGE_EXTENSIONS`].
pub fn is_image_extension(ext: &str) -> bool {
    IMAGE_EXTENSIONS.iter().any(|known| ext.eq_ignore_ascii_case(known))
}

/// Whether the name of `path` says it is a picture a thumbnail can be made of.
pub fn is_image(path: &str) -> bool {
    Path::new(path).extension().and_then(|e| e.to_str()).is_some_and(is_image_extension)
}

/// A file's time of change and size: what tells that it was rewritten.
type Stamp = (SystemTime, u64);
type Key = (String, usize);

enum State {
    Loading,
    Ready(TextureHandle),
    Failed,
}

struct Entry {
    state: State,
    /// The file the state was made from; `None` when there was no file.
    stamp: Option<Stamp>,
    /// Whether a worker has answered for this entry at least once.
    known: bool,
    /// The texture's size in memory.
    bytes: usize,
    /// The clock's value at the last ask: the smallest goes first.
    used: u64,
    checked: Instant,
    /// A worker is looking at the file.
    pending: bool,
    /// Made in memory (the demo's screenshots): never read from a file, never dropped.
    memory: bool,
}

struct Job {
    key: Key,
    /// What the entry was made from, when a worker answered for it before.
    known: Option<Option<Stamp>>,
    ctx: egui::Context,
}

enum Answer {
    /// The file is as it was.
    Unchanged,
    Changed {
        stamp: Option<Stamp>,
        image: Result<ColorImage, String>,
    },
}

/// What there is to draw for a path.
pub enum Preview<'a> {
    Ready(&'a TextureHandle),
    Loading,
    /// No such file, or not a picture that can be decoded.
    Failed,
}

pub struct Thumbnails {
    entries: HashMap<Key, Entry>,
    /// The sum of the kept textures' sizes (without the ones made in memory).
    bytes: usize,
    limit: usize,
    recheck: Duration,
    clock: u64,
    /// The workers' queue, once the first file was asked for.
    jobs: Option<Sender<Job>>,
    tx: Sender<(Key, Answer)>,
    rx: Receiver<(Key, Answer)>,
}

impl Default for Thumbnails {
    fn default() -> Self {
        Self::with_limits(MAX_BYTES, RECHECK)
    }
}

impl Thumbnails {
    /// Thumbnails that keep at most `limit` bytes of textures and look at a shown file again
    /// every `recheck`.
    pub fn with_limits(limit: usize, recheck: Duration) -> Self {
        let (tx, rx) = channel();
        Self { entries: HashMap::new(), bytes: 0, limit, recheck, clock: 0, jobs: None, tx, rx }
    }

    /// The thumbnail of `path`, once loaded; the first ask starts loading it.
    pub fn get(&mut self, ctx: &egui::Context, path: &str) -> Option<&TextureHandle> {
        self.get_sized(ctx, path, MAX_WIDTH)
    }

    /// `path` at most `max_width` wide (a picture shown large), loaded as [`Self::get`] does.
    pub fn get_sized(&mut self, ctx: &egui::Context, path: &str, max_width: usize) -> Option<&TextureHandle> {
        match self.preview(ctx, path, max_width) {
            Preview::Ready(texture) => Some(texture),
            Preview::Loading | Preview::Failed => None,
        }
    }

    /// What there is to draw for `path` at most `max_width` wide. The first ask starts loading
    /// it; later asks look at the file again (at most every [`RECHECK`], on a worker).
    pub fn preview(&mut self, ctx: &egui::Context, path: &str, max_width: usize) -> Preview<'_> {
        self.take_answers(ctx);
        self.clock += 1;
        // An image made in memory (no file) has only its one size.
        let memory = (path.to_owned(), MAX_WIDTH);
        let key = if self.entries.get(&memory).is_some_and(|e| e.memory) { memory } else { (path.to_owned(), max_width) };
        let (clock, recheck) = (self.clock, self.recheck);
        let mut ask = None;
        match self.entries.get_mut(&key) {
            Some(entry) => {
                entry.used = clock;
                if !entry.memory && !entry.pending {
                    let since = entry.checked.elapsed();
                    if since >= recheck {
                        (entry.pending, entry.checked) = (true, Instant::now());
                        ask = Some(entry.known.then_some(entry.stamp));
                    } else {
                        // Nothing else may wake the window before the file is due again.
                        ctx.request_repaint_after(recheck - since);
                    }
                }
            }
            None => {
                let entry = Entry {
                    state: State::Loading,
                    stamp: None,
                    known: false,
                    bytes: 0,
                    used: clock,
                    checked: Instant::now(),
                    pending: true,
                    memory: false,
                };
                self.entries.insert(key.clone(), entry);
                ask = Some(None);
            }
        }
        if let Some(known) = ask {
            self.send(Job { key: key.clone(), known, ctx: ctx.clone() });
        }
        match self.entries.get(&key).map(|e| &e.state) {
            Some(State::Ready(texture)) => Preview::Ready(texture),
            Some(State::Failed) => Preview::Failed,
            Some(State::Loading) | None => Preview::Loading,
        }
    }

    /// Whether the thumbnail of `path` is ready.
    pub fn loaded(&self, path: &str) -> bool {
        self.loaded_sized(path, MAX_WIDTH)
    }

    /// Whether `path` at most `max_width` wide is ready.
    pub fn loaded_sized(&self, path: &str, max_width: usize) -> bool {
        matches!(self.entries.get(&(path.to_owned(), max_width)).map(|e| &e.state), Some(State::Ready(_)))
    }

    /// Whether `path` could not be read.
    pub fn failed(&self, path: &str) -> bool {
        self.failed_sized(path, MAX_WIDTH)
    }

    /// Whether `path` could not be read at `max_width`.
    pub fn failed_sized(&self, path: &str, max_width: usize) -> bool {
        matches!(self.entries.get(&(path.to_owned(), max_width)).map(|e| &e.state), Some(State::Failed))
    }

    /// An image made in memory, under `key` (the demo's screenshots).
    pub fn insert(&mut self, ctx: &egui::Context, key: &str, image: ColorImage) {
        let texture = ctx.load_texture(format!("thumb:{key}"), image, TextureOptions::LINEAR);
        let entry = Entry {
            state: State::Ready(texture),
            stamp: None,
            known: true,
            bytes: 0,
            used: self.clock,
            checked: Instant::now(),
            pending: false,
            memory: true,
        };
        if let Some(old) = self.entries.insert((key.to_owned(), MAX_WIDTH), entry) {
            self.bytes = self.bytes.saturating_sub(old.bytes);
        }
    }

    /// The bytes of the kept textures that were read from files.
    pub fn bytes(&self) -> usize {
        self.bytes
    }

    /// What the workers answered since the last ask.
    fn take_answers(&mut self, ctx: &egui::Context) {
        while let Ok((key, answer)) = self.rx.try_recv() {
            let Some(entry) = self.entries.get_mut(&key) else { continue };
            (entry.pending, entry.known) = (false, true);
            let Answer::Changed { stamp, image } = answer else { continue };
            self.bytes = self.bytes.saturating_sub(entry.bytes);
            entry.stamp = stamp;
            match image {
                Ok(image) => {
                    entry.bytes = image.width() * image.height() * 4;
                    entry.state = State::Ready(ctx.load_texture(format!("thumb:{}", key.0), image, TextureOptions::LINEAR));
                }
                Err(e) => {
                    log::debug!("no preview of {}: {e}", key.0);
                    (entry.bytes, entry.state) = (0, State::Failed);
                }
            }
            self.bytes += entry.bytes;
            self.drop_oldest(&key);
        }
    }

    /// Drops the textures asked for the longest ago until the rest fits the limit; `keep` (the
    /// one just loaded) stays.
    fn drop_oldest(&mut self, keep: &Key) {
        while self.bytes > self.limit {
            let oldest =
                self.entries.iter().filter(|(k, e)| !e.memory && e.bytes > 0 && *k != keep).min_by_key(|(_, e)| e.used).map(|(k, _)| k.clone());
            let Some(entry) = oldest.and_then(|k| self.entries.remove(&k)) else { return };
            self.bytes = self.bytes.saturating_sub(entry.bytes);
        }
    }

    fn send(&mut self, job: Job) {
        let jobs = self.jobs.get_or_insert_with(|| workers(&self.tx));
        if let Err(e) = jobs.send(job) {
            // No worker runs (none could be started): the file is read here.
            let job = e.0;
            let answer = look(&job);
            let _ = self.tx.send((job.key, answer));
        }
    }
}

/// Starts the workers; they stop once the queue's sender (the [`Thumbnails`]) is gone.
fn workers(answers: &Sender<(Key, Answer)>) -> Sender<Job> {
    let (tx, rx) = channel::<Job>();
    let rx = Arc::new(Mutex::new(rx));
    for n in 0..WORKERS {
        let (rx, answers) = (Arc::clone(&rx), answers.clone());
        let started = std::thread::Builder::new().name(format!("thumbnails-{n}")).spawn(move || {
            loop {
                let job = rx.lock().unwrap_or_else(PoisonError::into_inner).recv();
                let Ok(job) = job else { return };
                let answer = look(&job);
                let changed = matches!(answer, Answer::Changed { .. });
                if answers.send((job.key, answer)).is_err() {
                    return;
                }
                if changed {
                    job.ctx.request_repaint();
                }
            }
        });
        if let Err(e) = started {
            log::warn!("thumbnails: no worker thread: {e}");
        }
    }
    tx
}

/// Looks at the job's file and reads it when it is not the one the entry was made from.
fn look(job: &Job) -> Answer {
    let (path, max_width) = (Path::new(&job.key.0), job.key.1);
    let stamp = stamp(path);
    if job.known == Some(stamp) {
        return Answer::Unchanged;
    }
    let image = if stamp.is_some() { load(path, max_width) } else { Err("no such file".to_owned()) };
    Answer::Changed { stamp, image }
}

fn stamp(path: &Path) -> Option<Stamp> {
    let meta = std::fs::metadata(path).ok().filter(std::fs::Metadata::is_file)?;
    Some((meta.modified().unwrap_or(SystemTime::UNIX_EPOCH), meta.len()))
}

/// A picture file (the format is read from its first bytes, not its name) at most `max_width`
/// wide, turned as its EXIF orientation says.
pub fn load(path: &Path, max_width: usize) -> Result<ColorImage, String> {
    let reader = image::ImageReader::open(path).map_err(|e| e.to_string())?.with_guessed_format().map_err(|e| e.to_string())?;
    decode(reader, max_width)
}

/// A picture held in memory, as [`load`].
pub fn load_bytes(bytes: &[u8], max_width: usize) -> Result<ColorImage, String> {
    let reader = image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format().map_err(|e| e.to_string())?;
    decode(reader, max_width)
}

fn decode<R: std::io::BufRead + std::io::Seek>(reader: image::ImageReader<R>, max_width: usize) -> Result<ColorImage, String> {
    use image::ImageDecoder as _;
    let mut decoder = reader.into_decoder().map_err(|e| e.to_string())?;
    let orientation = decoder.orientation().unwrap_or(image::metadata::Orientation::NoTransforms);
    let mut picture = image::DynamicImage::from_decoder(decoder).map_err(|e| e.to_string())?;
    picture.apply_orientation(orientation);
    let rgba = picture.into_rgba8();
    let (w, h) = (rgba.width() as usize, rgba.height() as usize);
    if w == 0 || h == 0 {
        return Err("the picture is empty".to_owned());
    }
    Ok(shrink(rgba.as_raw(), [w, h], max_width))
}

/// RGBA bytes (not premultiplied) of a `size` picture made at most `max_width` wide, each new
/// pixel the average of the ones it covers.
pub fn shrink(rgba: &[u8], size: [usize; 2], max_width: usize) -> ColorImage {
    let [w, h] = size;
    let step = w.div_ceil(max_width.max(1)).max(1);
    if step == 1 {
        return ColorImage::from_rgba_unmultiplied(size, rgba.get(..w * h * 4).unwrap_or(rgba));
    }
    let (nw, nh) = (w.div_ceil(step), h.div_ceil(step));
    let mut out = Vec::with_capacity(nw * nh);
    for y in 0..nh {
        for x in 0..nw {
            let (mut sum, mut n) = ([0u32; 4], 0u32);
            for yy in y * step..((y + 1) * step).min(h) {
                let row = yy * w;
                for xx in x * step..((x + 1) * step).min(w) {
                    if let Some(&[r, g, b, a]) = rgba.get((row + xx) * 4..).and_then(|p| p.first_chunk::<4>()) {
                        for (s, c) in sum.iter_mut().zip(Color32::from_rgba_unmultiplied(r, g, b, a).to_array()) {
                            *s += u32::from(c);
                        }
                        n += 1;
                    }
                }
            }
            let [r, g, b, a] = sum.map(|s| u8::try_from(s / n.max(1)).unwrap_or(u8::MAX));
            out.push(Color32::from_rgba_premultiplied(r, g, b, a));
        }
    }
    ColorImage::new([nw, nh], out)
}

/// What a picture's tile shows while there is no thumbnail: a faint picture icon while it
/// loads, a crossed circle (and "No preview" where it fits) when the file cannot be shown.
pub fn paint_placeholder(painter: &egui::Painter, rect: Rect, failed: bool) {
    let t = TOKENS;
    if !failed {
        icons::paint(painter, Rect::from_center_size(rect.center(), Vec2::splat(18.0)), Icon::Image, t.faint, 1.6);
        return;
    }
    let labeled = rect.height() >= 64.0 && rect.width() >= 84.0;
    let center = if labeled { rect.center() - Vec2::new(0.0, 9.0) } else { rect.center() };
    icons::paint(painter, Rect::from_center_size(center, Vec2::splat(18.0)), Icon::SlashCircle, t.muted, 1.6);
    if labeled {
        painter.text(center + Vec2::new(0.0, 14.0), Align2::CENTER_TOP, "No preview", font::caption_regular(), t.muted);
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    const RED: [u8; 4] = [200, 10, 10, 255];
    const BLUE: [u8; 4] = [10, 10, 200, 255];

    fn picture(w: u32, h: u32, color: [u8; 4]) -> image::DynamicImage {
        image::DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(w, h, image::Rgba(color)))
    }

    fn encoded(picture: &image::DynamicImage, format: image::ImageFormat) -> Vec<u8> {
        let mut bytes = std::io::Cursor::new(Vec::new());
        // JPEG has no alpha.
        let picture = if format == image::ImageFormat::Jpeg { image::DynamicImage::ImageRgb8(picture.to_rgb8()) } else { picture.clone() };
        picture.write_to(&mut bytes, format).unwrap();
        bytes.into_inner()
    }

    /// Asks until `done` says so (the workers answer on their own threads).
    fn wait(thumbs: &mut Thumbnails, ctx: &egui::Context, path: &str, what: &str, done: impl Fn(&Preview<'_>) -> bool) {
        let started = Instant::now();
        while !done(&thumbs.preview(ctx, path, MAX_WIDTH)) {
            assert!(started.elapsed() < Duration::from_secs(10), "waiting for {what}");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    fn color(thumbs: &mut Thumbnails, ctx: &egui::Context, path: &str) -> Option<[usize; 2]> {
        match thumbs.preview(ctx, path, MAX_WIDTH) {
            Preview::Ready(texture) => Some(texture.size()),
            _ => None,
        }
    }

    #[test]
    fn every_still_format_is_decoded() {
        use image::ImageFormat::{Bmp, Gif, Jpeg, Png, Tiff, WebP};
        let source = picture(40, 20, RED);
        for format in [Png, Jpeg, WebP, Gif, Tiff, Bmp] {
            let bytes = encoded(&source, format);
            let image = load_bytes(&bytes, MAX_WIDTH).unwrap_or_else(|e| panic!("{format:?}: {e}"));
            assert_eq!(image.size, [40, 20], "{format:?}");
            let [r, g, b, a] = image.pixels[0].to_array();
            // JPEG is lossy and GIF has a palette: close is enough.
            assert!(r.abs_diff(200) < 12 && g.abs_diff(10) < 12 && b.abs_diff(10) < 12 && a == 255, "{format:?}: {r} {g} {b} {a}");
        }
        assert!(load_bytes(b"not a picture", MAX_WIDTH).is_err());
    }

    #[test]
    fn the_format_is_read_from_the_file_not_its_name() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("photo.png");
        std::fs::write(&path, encoded(&picture(8, 8, BLUE), image::ImageFormat::Jpeg)).unwrap();
        assert_eq!(load(&path, MAX_WIDTH).unwrap().size, [8, 8]);
        assert!(is_image("/a/b/Photo.JPG") && is_image("x.webp") && is_image("x.tiff") && !is_image("clip.mp4") && !is_image("png"));
    }

    #[test]
    fn a_wide_picture_comes_back_smaller() {
        let bytes = encoded(&picture(1300, 10, RED), image::ImageFormat::Png);
        let small = load_bytes(&bytes, MAX_WIDTH).unwrap();
        assert_eq!(small.size, [434, 4]);
        assert_eq!(small.pixels[0], Color32::from_rgb(200, 10, 10));
        // Half-transparent pixels are premultiplied once, not twice.
        let half = shrink(&[255, 255, 255, 128].repeat(4), [4, 1], 2);
        assert_eq!(half.size, [2, 1]);
        assert_eq!(half.pixels[0], Color32::from_rgba_unmultiplied(255, 255, 255, 128));
    }

    #[test]
    fn a_photo_is_turned_as_its_exif_says() {
        use image::ImageEncoder as _;
        // A 4 × 2 JPEG whose EXIF Orientation (tag 0x0112) is 6: "turn 90° clockwise to show".
        let exif = [b"II*\0".as_slice(), &[8, 0, 0, 0, 1, 0, 0x12, 0x01, 3, 0, 1, 0, 0, 0, 6, 0, 0, 0, 0, 0, 0, 0]].concat();
        let mut bytes = Vec::new();
        let mut encoder = image::codecs::jpeg::JpegEncoder::new(&mut bytes);
        encoder.set_exif_metadata(exif).unwrap();
        encoder.write_image(&[9u8; 4 * 2 * 3], 4, 2, image::ExtendedColorType::Rgb8).unwrap();
        assert_eq!(load_bytes(&bytes, MAX_WIDTH).unwrap().size, [2, 4]);
    }

    #[test]
    fn a_missing_file_fails_and_recovers_once_it_is_there() {
        let ctx = egui::Context::default();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("late.webp").display().to_string();
        let mut thumbs = Thumbnails::with_limits(MAX_BYTES, Duration::ZERO);
        assert!(thumbs.get(&ctx, &path).is_none() && !thumbs.failed(&path), "loading at first");
        wait(&mut thumbs, &ctx, &path, "the failure", |p| matches!(p, Preview::Failed));
        assert!(thumbs.failed(&path) && !thumbs.loaded(&path));
        // Half a file (it is still being written) fails too, and is read again when it changed.
        let whole = encoded(&picture(30, 30, RED), image::ImageFormat::WebP);
        std::fs::write(&path, &whole[..whole.len() / 2]).unwrap();
        for _ in 0..20 {
            assert!(thumbs.get(&ctx, &path).is_none());
            std::thread::sleep(Duration::from_millis(5));
        }
        std::fs::write(&path, &whole).unwrap();
        wait(&mut thumbs, &ctx, &path, "the picture", |p| matches!(p, Preview::Ready(_)));
        assert!(thumbs.loaded(&path) && !thumbs.failed(&path));
    }

    #[test]
    fn a_rewritten_file_gets_its_new_picture() {
        let ctx = egui::Context::default();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("poster.jpg").display().to_string();
        std::fs::write(&path, encoded(&picture(64, 32, RED), image::ImageFormat::Jpeg)).unwrap();
        let mut thumbs = Thumbnails::with_limits(MAX_BYTES, Duration::ZERO);
        wait(&mut thumbs, &ctx, &path, "the first picture", |p| matches!(p, Preview::Ready(_)));
        assert_eq!(color(&mut thumbs, &ctx, &path), Some([64, 32]));
        assert_eq!(thumbs.bytes(), 64 * 32 * 4);
        // An Improve run writes the same name again.
        std::fs::write(&path, encoded(&picture(48, 48, BLUE), image::ImageFormat::Jpeg)).unwrap();
        wait(&mut thumbs, &ctx, &path, "the new picture", |p| matches!(p, Preview::Ready(t) if t.size() == [48, 48]));
        assert_eq!(thumbs.bytes(), 48 * 48 * 4, "the old texture is not counted any more");
        // Gone: no stale picture stays.
        std::fs::remove_file(&path).unwrap();
        wait(&mut thumbs, &ctx, &path, "the failure", |p| matches!(p, Preview::Failed));
        assert_eq!(thumbs.bytes(), 0);
    }

    #[test]
    fn a_file_is_not_looked_at_more_often_than_asked() {
        let ctx = egui::Context::default();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.png").display().to_string();
        std::fs::write(&path, encoded(&picture(8, 8, RED), image::ImageFormat::Png)).unwrap();
        let mut thumbs = Thumbnails::with_limits(MAX_BYTES, Duration::from_secs(3600));
        wait(&mut thumbs, &ctx, &path, "the picture", |p| matches!(p, Preview::Ready(_)));
        std::fs::write(&path, encoded(&picture(16, 16, BLUE), image::ImageFormat::Png)).unwrap();
        for _ in 0..20 {
            std::thread::sleep(Duration::from_millis(5));
            assert_eq!(color(&mut thumbs, &ctx, &path), Some([8, 8]), "not due yet");
        }
    }

    #[test]
    fn the_cache_stays_under_its_limit() {
        let ctx = egui::Context::default();
        let dir = tempfile::tempdir().unwrap();
        // Each texture is 100 × 100 × 4 = 40 000 bytes; the limit holds two.
        let limit = 100_000;
        let mut thumbs = Thumbnails::with_limits(limit, Duration::from_secs(3600));
        let paths: Vec<String> = (0..6)
            .map(|n| {
                let path = dir.path().join(format!("{n}.png"));
                std::fs::write(&path, encoded(&picture(100, 100, RED), image::ImageFormat::Png)).unwrap();
                path.display().to_string()
            })
            .collect();
        for path in &paths {
            wait(&mut thumbs, &ctx, path, "a picture", |p| matches!(p, Preview::Ready(_)));
            assert!(thumbs.bytes() <= limit, "{} bytes kept", thumbs.bytes());
        }
        assert_eq!(thumbs.bytes(), 80_000);
        // The two asked for last stay; the first went and loads again when asked.
        assert!(thumbs.loaded(&paths[5]) && thumbs.loaded(&paths[4]) && !thumbs.loaded(&paths[0]));
        wait(&mut thumbs, &ctx, &paths[0], "the first again", |p| matches!(p, Preview::Ready(_)));
        assert!(thumbs.bytes() <= limit && !thumbs.loaded(&paths[4]));
        // A picture made in memory is not counted and never dropped.
        thumbs.insert(&ctx, "demo:shot", ColorImage::new([400, 400], vec![Color32::WHITE; 160_000]));
        assert!(thumbs.bytes() <= limit && thumbs.loaded("demo:shot"));
        assert!(thumbs.get_sized(&ctx, "demo:shot", 1800).is_some(), "its one size serves every width");
    }
}

//! Thumbnails of screenshots (PNG files in task folders): decoded and made smaller on a thread
//! of their own, then kept as textures by path.

use std::collections::HashMap;
use std::path::Path;
use std::sync::mpsc::{Receiver, Sender, channel};

use egui::{Color32, ColorImage, TextureHandle, TextureOptions};

/// The widest a thumbnail is kept (pixels); a card shows it smaller still.
pub const MAX_WIDTH: usize = 640;

enum Entry {
    Loading,
    Ready(TextureHandle),
    Failed,
}

pub struct Thumbnails {
    entries: HashMap<String, Entry>,
    tx: Sender<(String, Result<ColorImage, String>)>,
    rx: Receiver<(String, Result<ColorImage, String>)>,
}

impl Default for Thumbnails {
    fn default() -> Self {
        let (tx, rx) = channel();
        Self { entries: HashMap::new(), tx, rx }
    }
}

impl Thumbnails {
    /// The thumbnail of `path`, once loaded; the first ask starts loading it.
    pub fn get(&mut self, ctx: &egui::Context, path: &str) -> Option<&TextureHandle> {
        self.get_sized(ctx, path, MAX_WIDTH)
    }

    /// `path` at most `max_width` wide (a screenshot shown large), loaded as [`Self::get`] does.
    pub fn get_sized(&mut self, ctx: &egui::Context, path: &str, max_width: usize) -> Option<&TextureHandle> {
        let key = if max_width == MAX_WIDTH { path.to_owned() } else { format!("{max_width}|{path}") };
        // An image made in memory (no file) has only its one size.
        if key != path && matches!(self.entries.get(path), Some(Entry::Ready(_))) && !Path::new(path).is_file() {
            return match self.entries.get(path) {
                Some(Entry::Ready(texture)) => Some(texture),
                _ => None,
            };
        }
        while let Ok((key, image)) = self.rx.try_recv() {
            let entry = match image {
                Ok(image) => Entry::Ready(ctx.load_texture(format!("thumb:{key}"), image, TextureOptions::LINEAR)),
                Err(e) => {
                    log::warn!("screenshot {key}: {e}");
                    Entry::Failed
                }
            };
            self.entries.insert(key, entry);
        }
        if !self.entries.contains_key(&key) {
            self.entries.insert(key.clone(), Entry::Loading);
            let (tx, ctx, key, file) = (self.tx.clone(), ctx.clone(), key.clone(), path.to_owned());
            std::thread::spawn(move || {
                let image = load(Path::new(&file), max_width);
                let _ = tx.send((key, image));
                ctx.request_repaint();
            });
        }
        match self.entries.get(&key) {
            Some(Entry::Ready(texture)) => Some(texture),
            _ => None,
        }
    }

    /// Whether the thumbnail of `path` is ready.
    pub fn loaded(&self, path: &str) -> bool {
        matches!(self.entries.get(path), Some(Entry::Ready(_)))
    }

    /// Whether `path` could not be read.
    pub fn failed(&self, path: &str) -> bool {
        matches!(self.entries.get(path), Some(Entry::Failed))
    }

    /// Whether `path` could not be read at `max_width`.
    pub fn failed_sized(&self, path: &str, max_width: usize) -> bool {
        if max_width == MAX_WIDTH { self.failed(path) } else { matches!(self.entries.get(&format!("{max_width}|{path}")), Some(Entry::Failed)) }
    }

    /// An image made in memory, under `key` (the demo's screenshots).
    pub fn insert(&mut self, ctx: &egui::Context, key: &str, image: ColorImage) {
        let texture = ctx.load_texture(format!("thumb:{key}"), image, TextureOptions::LINEAR);
        self.entries.insert(key.to_owned(), Entry::Ready(texture));
    }
}

/// A PNG file at most `max_width` wide.
pub fn load(path: &Path, max_width: usize) -> Result<ColorImage, String> {
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let image = decode_png(std::io::BufReader::new(file))?;
    Ok(shrink(&image, max_width))
}

/// Any 8- or 16-bit PNG (gray, gray + alpha, RGB, RGBA, palette) as RGBA.
pub fn decode_png(read: impl std::io::BufRead + std::io::Seek) -> Result<ColorImage, String> {
    let mut decoder = png::Decoder::new(read);
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
    let size = reader.output_buffer_size().ok_or("the PNG is too large")?;
    let mut buf = vec![0; size];
    let info = reader.next_frame(&mut buf).map_err(|e| e.to_string())?;
    let bytes = buf.get(..info.buffer_size()).ok_or("the PNG is shorter than it says")?;
    let (w, h) = (info.width as usize, info.height as usize);
    let pixels: Vec<Color32> = match info.color_type {
        png::ColorType::Rgba => bytes.as_chunks::<4>().0.iter().map(|&[r, g, b, a]| Color32::from_rgba_unmultiplied(r, g, b, a)).collect(),
        png::ColorType::Rgb => bytes.as_chunks::<3>().0.iter().map(|&[r, g, b]| Color32::from_rgb(r, g, b)).collect(),
        png::ColorType::GrayscaleAlpha => bytes.as_chunks::<2>().0.iter().map(|&[v, a]| Color32::from_rgba_unmultiplied(v, v, v, a)).collect(),
        png::ColorType::Grayscale => bytes.iter().map(|&g| Color32::from_gray(g)).collect(),
        png::ColorType::Indexed => return Err("a palette PNG was not converted to colors".into()),
    };
    if pixels.len() != w * h {
        return Err(format!("PNG {w}×{h} has {} pixels", pixels.len()));
    }
    Ok(ColorImage::new([w, h], pixels))
}

/// `image` made at most `max_width` wide, each new pixel the average of the ones it covers.
pub fn shrink(image: &ColorImage, max_width: usize) -> ColorImage {
    let [w, h] = image.size;
    let step = w.div_ceil(max_width.max(1)).max(1);
    if step == 1 {
        return image.clone();
    }
    let (nw, nh) = (w.div_ceil(step), h.div_ceil(step));
    let mut out = Vec::with_capacity(nw * nh);
    for y in 0..nh {
        for x in 0..nw {
            let (mut sum, mut n) = ([0u32; 4], 0u32);
            for yy in y * step..((y + 1) * step).min(h) {
                for xx in x * step..((x + 1) * step).min(w) {
                    if let Some(p) = image.pixels.get(yy * w + xx) {
                        for (s, c) in sum.iter_mut().zip(p.to_array()) {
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

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use crate::control::encode_png;

    #[test]
    fn a_png_comes_back_smaller() {
        let image = ColorImage::new([1300, 10], vec![Color32::from_rgb(200, 10, 10); 13_000]);
        let png = encode_png(&image).unwrap();
        let back = decode_png(std::io::Cursor::new(&png)).unwrap();
        assert_eq!(back.size, [1300, 10]);
        assert_eq!(back.pixels[0], Color32::from_rgb(200, 10, 10));
        let small = shrink(&back, MAX_WIDTH);
        assert_eq!(small.size, [434, 4]);
        assert_eq!(small.pixels[0], Color32::from_rgb(200, 10, 10));
        assert!(decode_png(std::io::Cursor::new(b"not a png".to_vec())).is_err());
    }

    #[test]
    fn a_missing_file_fails_once() {
        let ctx = egui::Context::default();
        let mut thumbs = Thumbnails::default();
        assert!(thumbs.get(&ctx, "/no/screenshot.png").is_none());
        let started = std::time::Instant::now();
        while !thumbs.failed("/no/screenshot.png") {
            assert!(started.elapsed() < std::time::Duration::from_secs(5));
            std::thread::sleep(std::time::Duration::from_millis(10));
            let _ = thumbs.get(&ctx, "/no/screenshot.png");
        }
    }
}

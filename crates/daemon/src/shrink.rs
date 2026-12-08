//! A picture small enough to give back to a model: a part of a PNG, scaled down until its long
//! edge and its size fit the hub's limits ([`craftcrew_core::hub::HubLimits`]). The file on disk
//! stays whole; this is only the copy an answer carries.
//!
//! A window screenshot is 3024 × 1694 on a Retina display, and a model downsamples what is larger
//! than about 1568 px anyway, so the full picture costs megabytes in the answer for nothing.

use craftcrew_core::hub::{HubLimits, Reduced, ShotView};
use craftcrew_craft::control::png_size;

/// More pixels than this are not decoded (four bytes each in memory).
const MAX_PIXELS: u64 = 120_000_000;
/// The smallest scale tried before giving up.
const MIN_SIDE: u32 = 48;

/// Eight-bit RGBA pixels, row by row.
struct Rgba {
    width: u32,
    height: u32,
    data: Vec<u8>,
}

/// `png` as `view` asks for it, within `limits`. A picture that already fits and is wanted whole
/// comes back as it is, byte for byte.
pub fn reduce(png: &[u8], view: &ShotView, limits: &HubLimits) -> Result<Reduced, String> {
    let (full_width, full_height) = png_size(png).ok_or("the picture is not a PNG")?;
    let whole = view.region.is_none() && view.scale.is_none();
    if whole && full_width.max(full_height) <= limits.shot_side && png.len() <= limits.shot_bytes {
        return Ok(Reduced { png: png.to_vec(), width: full_width, height: full_height, full_width, full_height, x: 0, y: 0, scale: 1.0 });
    }
    if u64::from(full_width) * u64::from(full_height) > MAX_PIXELS {
        return Err(format!("the picture is {full_width} × {full_height} px, too large to scale down here"));
    }
    let image = decode(png)?;
    let (x, y, width, height) = match view.region {
        None => (0, 0, image.width, image.height),
        Some([x, y, w, h]) => {
            if x >= image.width || y >= image.height || w == 0 || h == 0 {
                return Err(format!("`region` [{x}, {y}, {w}, {h}] is outside the picture ({} × {} px)", image.width, image.height));
            }
            (x, y, w.min(image.width - x), h.min(image.height - y))
        }
    };
    let part = if (x, y, width, height) == (0, 0, image.width, image.height) { image } else { crop(&image, x, y, width, height) };

    // What was asked for, never enlarged, then what the limits allow.
    let mut scale = view.scale.unwrap_or(1.0).clamp(0.01, 1.0).min(f64::from(limits.shot_side) / f64::from(width.max(height)));
    let mut smallest: Option<Reduced> = None;
    for _ in 0..8 {
        let w = scaled(width, scale);
        let h = scaled(height, scale);
        let png = if (w, h) == (width, height) { encode(&part)? } else { encode(&resample(&part, w, h))? };
        let size = png.len();
        let reduced = Reduced { png, width: w, height: h, full_width, full_height, x, y, scale: f64::from(w) / f64::from(width) };
        if size <= limits.shot_bytes {
            return Ok(reduced);
        }
        smallest = Some(reduced);
        if w.max(h) <= MIN_SIDE {
            break;
        }
        // PNG size goes roughly with the pixel count; aim a little under the limit.
        scale *= (limits.shot_bytes as f64 / size as f64).sqrt() * 0.9;
    }
    // Noise at the smallest size is still over the limit: the smallest copy made is the answer.
    smallest.ok_or_else(|| "the picture could not be scaled down".to_owned())
}

fn scaled(side: u32, scale: f64) -> u32 {
    ((f64::from(side) * scale).round() as u32).clamp(1, side)
}

fn decode(bytes: &[u8]) -> Result<Rgba, String> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().map_err(|e| format!("the picture cannot be read: {e}"))?;
    let size = reader.output_buffer_size().ok_or("the picture is too large to read")?;
    let mut buf = vec![0u8; size];
    let info = reader.next_frame(&mut buf).map_err(|e| format!("the picture cannot be read: {e}"))?;
    buf.truncate(info.buffer_size());
    let pixels = info.width as usize * info.height as usize;
    let mut data = Vec::with_capacity(pixels * 4);
    match info.color_type {
        png::ColorType::Rgba => data = buf,
        png::ColorType::Rgb => buf.as_chunks::<3>().0.iter().for_each(|[r, g, b]| data.extend_from_slice(&[*r, *g, *b, 255])),
        png::ColorType::Grayscale => buf.iter().for_each(|g| data.extend_from_slice(&[*g, *g, *g, 255])),
        png::ColorType::GrayscaleAlpha => buf.as_chunks::<2>().0.iter().for_each(|[g, a]| data.extend_from_slice(&[*g, *g, *g, *a])),
        png::ColorType::Indexed => return Err("the picture's palette could not be read".into()),
    }
    if data.len() != pixels * 4 {
        return Err("the picture is damaged".into());
    }
    Ok(Rgba { width: info.width, height: info.height, data })
}

fn crop(image: &Rgba, x: u32, y: u32, width: u32, height: u32) -> Rgba {
    let stride = image.width as usize * 4;
    let mut data = Vec::with_capacity(width as usize * height as usize * 4);
    for row in image.data.chunks_exact(stride).skip(y as usize).take(height as usize) {
        let from = x as usize * 4;
        data.extend_from_slice(row.get(from..from + width as usize * 4).unwrap_or_default());
    }
    Rgba { width, height, data }
}

/// `image` at `width` × `height` (both at most its own): every pixel is the average of the block
/// of pixels it covers, colours weighted by their opacity.
fn resample(image: &Rgba, width: u32, height: u32) -> Rgba {
    let (sw, sh) = (image.width as usize, image.height as usize);
    let (dw, dh) = (width as usize, height as usize);
    // The source columns (and rows) each destination one covers: at least one.
    let spans = |src: usize, dst: usize| -> Vec<(usize, usize)> {
        (0..dst)
            .map(|i| {
                let from = i * src / dst;
                let to = ((i + 1) * src).div_ceil(dst).clamp(from + 1, src.max(from + 1));
                (from, to)
            })
            .collect()
    };
    let (columns, rows) = (spans(sw, dw), spans(sh, dh));
    let mut data = Vec::with_capacity(dw * dh * 4);
    // Per destination column: red, green, blue (each times alpha), alpha, and the count.
    let mut sums = vec![[0u64; 5]; dw];
    for (top, bottom) in rows {
        sums.iter_mut().for_each(|s| *s = [0; 5]);
        for row in image.data.chunks_exact(sw * 4).skip(top).take(bottom - top) {
            for (sum, (from, to)) in sums.iter_mut().zip(&columns) {
                for [r, g, b, a] in row.get(from * 4..to * 4).unwrap_or_default().as_chunks::<4>().0 {
                    let a = u64::from(*a);
                    sum[0] += u64::from(*r) * a;
                    sum[1] += u64::from(*g) * a;
                    sum[2] += u64::from(*b) * a;
                    sum[3] += a;
                    sum[4] += 1;
                }
            }
        }
        for [r, g, b, a, n] in &sums {
            if *a == 0 || *n == 0 {
                data.extend_from_slice(&[0, 0, 0, 0]);
            } else {
                let channel = |sum: u64| ((sum + a / 2) / a).min(255) as u8;
                data.extend_from_slice(&[channel(*r), channel(*g), channel(*b), ((a + n / 2) / n).min(255) as u8]);
            }
        }
    }
    Rgba { width, height, data }
}

/// `image` as a PNG: RGB when nothing in it is transparent (a screenshot never is).
fn encode(image: &Rgba) -> Result<Vec<u8>, String> {
    let opaque = image.data.as_chunks::<4>().0.iter().all(|[_, _, _, a]| *a == 255);
    let rgb: Vec<u8>;
    let (color, pixels) = if opaque {
        rgb = image.data.as_chunks::<4>().0.iter().flat_map(|[r, g, b, _]| [*r, *g, *b]).collect();
        (png::ColorType::Rgb, rgb.as_slice())
    } else {
        (png::ColorType::Rgba, image.data.as_slice())
    };
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, image.width, image.height);
    encoder.set_color(color);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Balanced);
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    writer.write_image_data(pixels).map_err(|e| e.to_string())?;
    writer.finish().map_err(|e| e.to_string())?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use craftcrew_testkit::png::tiny_png;

    const LIMITS: HubLimits = HubLimits { reply_chars: 30_000, shot_side: 1568, shot_bytes: 400_000, official_tools: 12, official_bytes: 16_000 };

    fn whole() -> ShotView {
        ShotView::default()
    }

    /// A picture nothing compresses: every pixel differs from its neighbours.
    fn noise(width: u32, height: u32) -> Vec<u8> {
        let mut state = 0x2545_f491_4f6c_dd1du64;
        let data: Vec<u8> = (0..width as usize * height as usize * 4)
            .map(|i| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                if i % 4 == 3 { 255 } else { (state >> 24) as u8 }
            })
            .collect();
        encode(&Rgba { width, height, data }).unwrap()
    }

    #[test]
    fn a_retina_screenshot_comes_back_small() {
        // The fake app's screenshot: 3024 × 1694, stored without compression (20 MB).
        let full = tiny_png(3024, 1694, [40, 40, 40, 255]);
        assert!(full.len() > 20_000_000);
        let r = reduce(&full, &whole(), &LIMITS).unwrap();
        assert_eq!((r.width, r.height), (1568, 878));
        assert_eq!((r.full_width, r.full_height, r.x, r.y), (3024, 1694, 0, 0));
        assert!((r.scale - 1568.0 / 3024.0).abs() < 1e-9);
        assert!(r.png.len() < 400_000, "{}", r.png.len());
        assert_eq!(png_size(&r.png), Some((1568, 878)));
        let back = decode(&r.png).unwrap();
        assert_eq!(back.data.get(..4), Some(&[40, 40, 40, 255][..]), "the colour is kept");
    }

    #[test]
    fn a_picture_that_does_not_compress_still_fits() {
        let full = noise(2000, 1200);
        assert!(full.len() > 4_000_000, "{}", full.len());
        let r = reduce(&full, &whole(), &LIMITS).unwrap();
        assert!(r.png.len() <= 400_000, "{}", r.png.len());
        assert!(r.width < 1568 && r.width >= 200, "{} × {}", r.width, r.height);
        assert_eq!(png_size(&r.png), Some((r.width, r.height)));
        // The same proportions.
        assert!((f64::from(r.width) / f64::from(r.height) - 2000.0 / 1200.0).abs() < 0.02);
    }

    #[test]
    fn a_small_picture_is_not_touched() {
        let full = tiny_png(8, 6, [1, 2, 3, 255]);
        let r = reduce(&full, &whole(), &LIMITS).unwrap();
        assert_eq!(r.png, full);
        assert_eq!((r.width, r.height, r.scale), (8, 6, 1.0));
    }

    #[test]
    fn a_region_and_a_scale() {
        // Left half red, right half blue, 400 × 100.
        let data: Vec<u8> = (0..100).flat_map(|_| (0..400).flat_map(|x| if x < 200 { [255, 0, 0, 255] } else { [0, 0, 255, 255] })).collect();
        let full = encode(&Rgba { width: 400, height: 100, data }).unwrap();
        // The right half at its own size.
        let r = reduce(&full, &ShotView { scale: None, region: Some([200, 0, 200, 100]) }, &LIMITS).unwrap();
        assert_eq!((r.width, r.height, r.x, r.y, r.scale), (200, 100, 200, 0, 1.0));
        assert!(decode(&r.png).unwrap().data.as_chunks::<4>().0.iter().all(|p| *p == [0, 0, 255, 255]));
        // A region reaching past the edge is cut at the edge; half the size.
        let r = reduce(&full, &ShotView { scale: Some(0.5), region: Some([100, 50, 1000, 1000]) }, &LIMITS).unwrap();
        assert_eq!((r.width, r.height, r.x, r.y), (150, 25, 100, 50));
        let pixels = decode(&r.png).unwrap();
        assert_eq!(pixels.data.get(..4), Some(&[255, 0, 0, 255][..]));
        assert_eq!(pixels.data.get(149 * 4..150 * 4), Some(&[0, 0, 255, 255][..]));
        // Outside the picture.
        let e = reduce(&full, &ShotView { scale: None, region: Some([400, 0, 10, 10]) }, &LIMITS).unwrap_err();
        assert!(e.contains("outside the picture (400 × 100 px)"), "{e}");
        // A scale never enlarges.
        let r = reduce(&full, &ShotView { scale: Some(3.0), region: None }, &LIMITS).unwrap();
        assert_eq!((r.width, r.height), (400, 100));
        assert!(reduce(b"not a png", &whole(), &LIMITS).is_err());
    }

    #[test]
    fn transparency_is_kept_and_does_not_darken_edges() {
        // One opaque white pixel beside a transparent black one: their average stays white.
        let full = encode(&Rgba { width: 2, height: 1, data: vec![255, 255, 255, 255, 0, 0, 0, 0] }).unwrap();
        let r = reduce(&full, &ShotView { scale: Some(0.5), region: None }, &LIMITS).unwrap();
        assert_eq!(decode(&r.png).unwrap().data, [255, 255, 255, 128]);
    }
}

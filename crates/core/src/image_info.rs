//! The hub's `image_info`: what an image file is, read from its header without opening an app
//! and without another program. An agent checks its exports with it ("exact pixel size, sRGB,
//! 300 ppi") in every permission mode.
//!
//! - Formats: PNG, JPEG, WebP, TIFF, GIF, PSD/PSB, AVIF and HEIC. A camera RAW file is refused
//!   by its extension: its header holds a preview's size, not the photo's.
//! - Per file: `width` and `height` in pixels as stored (`orientation`, when the file has one
//!   other than 1, says how a viewer turns it), `format`, `mode` (`rgb`, `gray`, `indexed`,
//!   `cmyk`, `lab`, `bitmap`, `duotone`, `multichannel`), `bits` per channel, `ppi`, `icc` (the
//!   embedded profile's description; `null`: none), `alpha` and `bytes`; a JPEG also its chroma
//!   `subsampling`.
//! - Only the header is read: a few small reads however large the file is. Nothing is decoded,
//!   so a file whose pixels are damaged still answers.
//! - Paths: files or folders (a folder gives its images, subfolders included, in name order;
//!   links are not followed), inside the roots the hub gives (the workspace and the task's
//!   material folders), at most [`MAX_FILES`] in one answer.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

/// Most files in one answer.
pub const MAX_FILES: usize = 500;
/// How deep a folder is searched.
const MAX_DEPTH: usize = 8;
/// The largest block read at once (a segment, a box); more means a broken size field.
const MAX_BLOCK: usize = 16 * 1024 * 1024;
/// The largest embedded profile looked into.
const MAX_PROFILE: usize = 4 * 1024 * 1024;

/// What a folder is searched for.
pub const EXTENSIONS: &[&str] = &["png", "jpg", "jpeg", "jpe", "jfif", "webp", "tif", "tiff", "gif", "psd", "psb", "avif", "heic", "heif"];
/// Camera RAW files: most are TIFF inside, with a preview first.
const RAW: &[&str] = &[
    "dng", "arw", "srf", "sr2", "nef", "nrw", "cr2", "cr3", "crw", "raf", "orf", "rw2", "pef", "srw", "3fr", "iiq", "erf", "kdc", "dcr", "mrw", "x3f",
];

const UNKNOWN: &str = "not an image this tool reads (PNG, JPEG, WebP, TIFF, GIF, PSD, AVIF, HEIC)";

/// One image, from its header.
#[derive(Debug, Clone, PartialEq)]
pub struct ImageInfo {
    pub width: u32,
    pub height: u32,
    /// `png`, `jpeg`, `webp`, `tiff`, `gif`, `psd`, `psb`, `avif` or `heic`.
    pub format: &'static str,
    pub mode: Option<&'static str>,
    /// Bits per channel.
    pub bits: Option<u16>,
    pub ppi: Option<f64>,
    /// The embedded ICC profile's description (or what the file says of its color space
    /// without a profile, marked as such); `None`: nothing.
    pub icc: Option<String>,
    pub alpha: bool,
    pub bytes: u64,
    /// JPEG: `4:4:4`, `4:2:2`, `4:2:0`, …
    pub subsampling: Option<&'static str>,
    /// EXIF orientation, 1 to 8, when the file has one.
    pub orientation: Option<u16>,
}

impl ImageInfo {
    fn new(format: &'static str, width: u32, height: u32) -> Self {
        Self { width, height, format, mode: None, bits: None, ppi: None, icc: None, alpha: false, bytes: 0, subsampling: None, orientation: None }
    }

    /// As the tool answers it.
    pub fn to_json(&self, path: &Path) -> Value {
        let mut v = json!({
            "path": path, "width": self.width, "height": self.height, "format": self.format, "mode": self.mode, "bits": self.bits,
            "ppi": self.ppi.map(|p| (p * 100.0).round() / 100.0), "icc": self.icc, "alpha": self.alpha, "bytes": self.bytes,
        });
        if let Some(s) = self.subsampling {
            v["subsampling"] = json!(s);
        }
        if let Some(o) = self.orientation.filter(|o| *o != 1) {
            v["orientation"] = json!(o);
        }
        v
    }
}

/// The answer of `image_info` for `paths` (files or folders; a relative one is taken from
/// `base`), each inside one of `roots`. An error when one is missing or outside: nothing is read
/// then. A file that is not an image is an entry with `error`.
pub fn answer(paths: &[String], base: &Path, roots: &[PathBuf]) -> Result<Value, String> {
    let roots: Vec<PathBuf> = roots.iter().filter_map(|r| r.canonicalize().ok()).collect();
    let mut files = Vec::new();
    let mut more = false;
    for given in paths {
        let path = Path::new(given.trim());
        let path = if path.is_absolute() { path.to_owned() } else { base.join(path) };
        let real = path.canonicalize().map_err(|e| format!("{}: {e}", path.display()))?;
        if !roots.iter().any(|r| real.starts_with(r)) {
            return Err(format!(
                "{} is outside this task's folders: image_info reads only in the CraftCrew workspace and the task's material folders.",
                path.display()
            ));
        }
        if real.is_dir() {
            walk(&path, 0, &mut files, &mut more);
        } else if files.len() < MAX_FILES {
            files.push(path);
        } else {
            more = true;
        }
    }
    let list: Vec<Value> = files
        .iter()
        .map(|p| match read(p) {
            Ok(info) => info.to_json(p),
            Err(e) => json!({"path": p, "error": e}),
        })
        .collect();
    let mut answer = json!({"count": list.len(), "files": list});
    if more {
        answer["note"] = json!(format!("The first {MAX_FILES} files; give a subfolder for the rest."));
    } else if files.is_empty() {
        answer["note"] = json!("No image files there (PNG, JPEG, WebP, TIFF, GIF, PSD, AVIF, HEIC).");
    }
    Ok(answer)
}

/// The image files of `dir` and its folders, in name order; hidden names and links are left out.
fn walk(dir: &Path, depth: usize, files: &mut Vec<PathBuf>, more: &mut bool) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let mut entries: Vec<_> = entries.filter_map(Result::ok).collect();
    entries.sort_by_key(std::fs::DirEntry::file_name);
    for entry in entries {
        if entry.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        let Ok(kind) = entry.file_type() else { continue };
        let path = entry.path();
        if kind.is_dir() {
            if depth < MAX_DEPTH {
                walk(&path, depth + 1, files, more);
            }
        } else if kind.is_file() && EXTENSIONS.contains(&extension(&path).as_str()) {
            if files.len() >= MAX_FILES {
                *more = true;
                return;
            }
            files.push(path);
        }
    }
}

fn extension(path: &Path) -> String {
    path.extension().and_then(|e| e.to_str()).unwrap_or_default().to_ascii_lowercase()
}

/// `path`'s header.
pub fn read(path: &Path) -> Result<ImageInfo, String> {
    if RAW.contains(&extension(path).as_str()) {
        return Err("a camera RAW file: its header holds a preview's size, not the photo's; LightCraft reads it".into());
    }
    let file = File::open(path).map_err(|e| e.to_string())?;
    let len = file.metadata().map_err(|e| e.to_string())?.len();
    let mut src = FileBytes { file, len };
    let head = src.get(0, usize::try_from(len.min(16)).unwrap_or(16)).unwrap_or_default();
    let parsed = if head.starts_with(b"\x89PNG\r\n\x1a\n") {
        png(&mut src)
    } else if head.starts_with(&[0xFF, 0xD8, 0xFF]) {
        jpeg(&mut src)
    } else if head.starts_with(b"GIF87a") || head.starts_with(b"GIF89a") {
        gif(&mut src)
    } else if head.starts_with(b"RIFF") && head.get(8..12) == Some(b"WEBP") {
        webp(&mut src)
    } else if head.starts_with(b"II*\0") || head.starts_with(b"MM\0*") {
        tiff_file(&mut src)
    } else if head.starts_with(b"II+\0") || head.starts_with(b"MM\0+") {
        return Err("a BigTIFF file, which this tool does not read".into());
    } else if head.starts_with(b"8BPS") {
        psd(&mut src)
    } else if head.get(4..8) == Some(b"ftyp") {
        let Some(format) = heif_format(&mut src) else { return Err(UNKNOWN.into()) };
        heif(&mut src, format)
    } else {
        return Err(UNKNOWN.into());
    };
    let mut info = parsed.ok_or("its header could not be read: the file is cut short or damaged")?;
    info.bytes = len;
    Ok(info)
}

// ---- bytes -------------------------------------------------------------------------------------

/// Where a header is read from: a file, or a block already in memory (EXIF inside a JPEG).
trait Bytes {
    /// Exactly `n` bytes at `at`; `None` past the end or over [`MAX_BLOCK`].
    fn get(&mut self, at: u64, n: usize) -> Option<Vec<u8>>;
    fn len(&self) -> u64;
}

struct FileBytes {
    file: File,
    len: u64,
}

impl Bytes for FileBytes {
    fn get(&mut self, at: u64, n: usize) -> Option<Vec<u8>> {
        if n > MAX_BLOCK || at.checked_add(u64::try_from(n).ok()?)? > self.len {
            return None;
        }
        self.file.seek(SeekFrom::Start(at)).ok()?;
        let mut buf = vec![0; n];
        self.file.read_exact(&mut buf).ok()?;
        Some(buf)
    }
    fn len(&self) -> u64 {
        self.len
    }
}

struct Mem<'a>(&'a [u8]);

impl Bytes for Mem<'_> {
    fn get(&mut self, at: u64, n: usize) -> Option<Vec<u8>> {
        let at = usize::try_from(at).ok()?;
        self.0.get(at..at.checked_add(n)?).map(<[u8]>::to_vec)
    }
    fn len(&self) -> u64 {
        u64::try_from(self.0.len()).unwrap_or(u64::MAX)
    }
}

fn array<const N: usize>(b: &[u8], at: usize) -> Option<[u8; N]> {
    b.get(at..at.checked_add(N)?)?.try_into().ok()
}
fn be16(b: &[u8], at: usize) -> Option<u16> {
    array(b, at).map(u16::from_be_bytes)
}
fn be32(b: &[u8], at: usize) -> Option<u32> {
    array(b, at).map(u32::from_be_bytes)
}
fn be64(b: &[u8], at: usize) -> Option<u64> {
    array(b, at).map(u64::from_be_bytes)
}
fn le16(b: &[u8], at: usize) -> Option<u16> {
    array(b, at).map(u16::from_le_bytes)
}
fn le32(b: &[u8], at: usize) -> Option<u32> {
    array(b, at).map(u32::from_le_bytes)
}

// ---- PNG ---------------------------------------------------------------------------------------

fn png(src: &mut dyn Bytes) -> Option<ImageInfo> {
    // The signature, then IHDR: length, name, 13 bytes, CRC.
    let head = src.get(0, 33)?;
    if head.get(12..16)? != b"IHDR" {
        return None;
    }
    let mut info = ImageInfo::new("png", be32(&head, 16)?, be32(&head, 20)?);
    info.bits = Some(u16::from(*head.get(24)?));
    let (mode, alpha) = match head.get(25)? {
        0 => ("gray", false),
        2 => ("rgb", false),
        3 => ("indexed", false),
        4 => ("gray", true),
        6 => ("rgb", true),
        _ => return None,
    };
    (info.mode, info.alpha) = (Some(mode), alpha);
    // The chunks before the pixels.
    let mut at = 33u64;
    for _ in 0..4096 {
        let Some(h) = src.get(at, 8) else { break };
        let len = u64::from(be32(&h, 0)?);
        match h.get(4..8)? {
            b"IDAT" | b"IEND" => break,
            // Pixels per unit; unit 1 is the metre.
            b"pHYs" => {
                if let Some(d) = src.get(at + 8, 9)
                    && d.get(8) == Some(&1)
                {
                    // Whole pixels per metre: 300 ppi is stored as 11811, which is 299.9994.
                    info.ppi = be32(&d, 0).map(|x| f64::from(x) * 0.0254).map(|p| if (p - p.round()).abs() < 0.013 { p.round() } else { p });
                }
            }
            b"sRGB" => info.icc = info.icc.or_else(|| Some("sRGB (tagged, no profile)".to_owned())),
            b"iCCP" => {
                if let Some(d) = usize::try_from(len).ok().filter(|n| *n <= MAX_PROFILE).and_then(|n| src.get(at + 8, n)) {
                    info.icc = Some(png_profile(&d));
                }
            }
            b"tRNS" => info.alpha = true,
            _ => {}
        }
        at = at.checked_add(12 + len)?;
    }
    Some(info)
}

/// iCCP: a name, a zero, the method (0), then the profile deflated. The profile's own
/// description says more than the name, which is often just "ICC Profile".
fn png_profile(d: &[u8]) -> String {
    let end = d.iter().position(|b| *b == 0).unwrap_or(d.len());
    let name: String = d.get(..end).unwrap_or_default().iter().map(|b| char::from(*b)).collect();
    let described = d.get(end + 2..).and_then(|z| inflate(z, MAX_PROFILE)).and_then(|p| icc_description(&p));
    described.unwrap_or(if name.trim().is_empty() { "a profile without a name".to_owned() } else { name })
}

// ---- JPEG --------------------------------------------------------------------------------------

fn jpeg(src: &mut dyn Bytes) -> Option<ImageInfo> {
    let mut at = 2u64;
    let (mut jfif, mut exif) = (None, None);
    let mut profile: Vec<(u8, Vec<u8>)> = Vec::new();
    let mut found = None;
    for _ in 0..8192 {
        let h = src.get(at, 2)?;
        if h.first() != Some(&0xFF) {
            return None;
        }
        let marker = *h.get(1)?;
        match marker {
            // A fill byte.
            0xFF => {
                at += 1;
                continue;
            }
            // Markers without a length.
            0x01 | 0xD0..=0xD8 => {
                at += 2;
                continue;
            }
            // The end, or the pixels: no frame header came.
            0xD9 | 0xDA => break,
            _ => {}
        }
        let len = u64::from(be16(&src.get(at + 2, 2)?, 0)?);
        let body = at + 4;
        let n = usize::try_from(len.checked_sub(2)?).ok()?;
        match marker {
            // JFIF: version, units (1 per inch, 2 per cm), x density.
            0xE0 => {
                if let Some(d) = src.get(body, n.min(12))
                    && d.starts_with(b"JFIF\0")
                    && let Some(x) = be16(&d, 8).map(f64::from).filter(|x| *x > 0.0)
                {
                    jfif = match d.get(7) {
                        Some(1) => Some(x),
                        Some(2) => Some(x * 2.54),
                        _ => None,
                    };
                }
            }
            0xE1 => {
                if let Some(d) = src.get(body, n)
                    && d.starts_with(b"Exif\0\0")
                    && exif.is_none()
                {
                    exif = d.get(6..).and_then(|t| tiff(&mut Mem(t)));
                }
            }
            // A profile comes in numbered pieces.
            0xE2 => {
                if let Some(d) = src.get(body, n)
                    && d.starts_with(b"ICC_PROFILE\0")
                    && let (Some(seq), Some(data)) = (d.get(12), d.get(14..))
                    && profile.iter().map(|(_, p)| p.len()).sum::<usize>() + data.len() <= MAX_PROFILE
                {
                    profile.push((*seq, data.to_vec()));
                }
            }
            // A frame header (not the tables DHT, JPG and DAC, which share its range).
            0xC0..=0xCF if !matches!(marker, 0xC4 | 0xC8 | 0xCC) => {
                let d = src.get(body, n)?;
                let components = usize::from(*d.get(5)?);
                let sampling: Vec<(u8, u8)> = (0..components).filter_map(|i| d.get(7 + 3 * i)).map(|s| (s >> 4, s & 15)).collect();
                found = Some((u16::from(*d.first()?), be16(&d, 1)?, be16(&d, 3)?, components, sampling));
                break;
            }
            _ => {}
        }
        at = body.checked_add(len - 2)?;
    }
    let (bits, height, width, components, sampling) = found?;
    let mut info = ImageInfo::new("jpeg", u32::from(width), u32::from(height));
    info.bits = Some(bits);
    info.mode = match components {
        1 => Some("gray"),
        3 => Some("rgb"),
        4 => Some("cmyk"),
        _ => None,
    };
    info.subsampling = subsampling(&sampling);
    info.ppi = jfif.or_else(|| exif.as_ref().and_then(Tiff::ppi));
    info.orientation = exif.as_ref().and_then(|t| t.orientation);
    profile.sort_by_key(|(seq, _)| *seq);
    let profile: Vec<u8> = profile.into_iter().flat_map(|(_, data)| data).collect();
    info.icc = icc_description(&profile);
    Some(info)
}

/// The name of a three-component JPEG's sampling: luma's factors when both chroma have 1×1.
fn subsampling(sampling: &[(u8, u8)]) -> Option<&'static str> {
    let [(h, v), (1, 1), (1, 1)] = sampling else { return None };
    match (h, v) {
        (1, 1) => Some("4:4:4"),
        (2, 1) => Some("4:2:2"),
        (2, 2) => Some("4:2:0"),
        (1, 2) => Some("4:4:0"),
        (4, 1) => Some("4:1:1"),
        _ => None,
    }
}

// ---- TIFF (and EXIF, which is one) -------------------------------------------------------------

#[derive(Debug, Default)]
struct Tiff {
    width: u32,
    height: u32,
    bits: Option<u16>,
    photometric: Option<u32>,
    alpha: bool,
    x_resolution: Option<f64>,
    unit: Option<u32>,
    orientation: Option<u16>,
    /// Where the ICC profile is, and its length.
    profile: Option<(u64, usize)>,
}

impl Tiff {
    /// Resolution unit 2 is the inch (also when none is given), 3 the centimetre.
    fn ppi(&self) -> Option<f64> {
        let x = self.x_resolution.filter(|x| *x > 0.0)?;
        match self.unit.unwrap_or(2) {
            2 => Some(x),
            3 => Some(x * 2.54),
            _ => None,
        }
    }
}

#[derive(Clone, Copy)]
struct Endian {
    little: bool,
}

impl Endian {
    fn u16(self, b: &[u8], at: usize) -> Option<u16> {
        if self.little { le16(b, at) } else { be16(b, at) }
    }
    fn u32(self, b: &[u8], at: usize) -> Option<u32> {
        if self.little { le32(b, at) } else { be32(b, at) }
    }
}

/// The values of one directory entry (12 bytes: tag, type, count, value or offset): in the entry
/// when they fit in four bytes, else where it points. `None` for a type that is not whole numbers.
fn entry_values(src: &mut dyn Bytes, en: Endian, entry: &[u8], most: usize) -> Option<Vec<u32>> {
    let size: usize = match en.u16(entry, 2)? {
        1 | 6 | 7 => 1,
        3 | 8 => 2,
        4 | 9 | 13 => 4,
        _ => return None,
    };
    let all = usize::try_from(en.u32(entry, 4)?).ok()?;
    let count = all.min(most);
    let bytes = if size.checked_mul(all)? <= 4 { entry.get(8..12)?.to_vec() } else { src.get(u64::from(en.u32(entry, 8)?), size * count)? };
    Some(
        (0..count)
            .filter_map(|i| match size {
                1 => bytes.get(i).map(|b| u32::from(*b)),
                2 => en.u16(&bytes, i * 2).map(u32::from),
                _ => en.u32(&bytes, i * 4),
            })
            .collect(),
    )
}

/// The first directory of a TIFF.
fn tiff(src: &mut dyn Bytes) -> Option<Tiff> {
    let h = src.get(0, 8)?;
    let en = match h.get(..2)? {
        b"II" => Endian { little: true },
        b"MM" => Endian { little: false },
        _ => return None,
    };
    if en.u16(&h, 2)? != 42 {
        return None;
    }
    let dir = u64::from(en.u32(&h, 4)?);
    let count = usize::from(en.u16(&src.get(dir, 2)?, 0)?);
    let entries = src.get(dir + 2, count * 12)?;
    let mut t = Tiff::default();
    for entry in entries.as_chunks::<12>().0 {
        let entry = entry.as_slice();
        let tag = en.u16(entry, 0)?;
        let first = |src: &mut dyn Bytes| entry_values(src, en, entry, 1).and_then(|v| v.first().copied());
        match tag {
            256 => t.width = first(src).unwrap_or(0),
            257 => t.height = first(src).unwrap_or(0),
            258 => t.bits = first(src).and_then(|b| u16::try_from(b).ok()),
            262 => t.photometric = first(src),
            274 => t.orientation = first(src).and_then(|o| u16::try_from(o).ok()).filter(|o| (1..=8).contains(o)),
            // A rational: two 32-bit numbers where the entry points.
            282 => {
                if en.u16(entry, 2) == Some(5)
                    && let Some(r) = src.get(u64::from(en.u32(entry, 8)?), 8)
                    && let (Some(n), Some(d)) = (en.u32(&r, 0), en.u32(&r, 4))
                    && d != 0
                {
                    t.x_resolution = Some(f64::from(n) / f64::from(d));
                }
            }
            296 => t.unit = first(src),
            // Extra samples: 1 and 2 are alpha.
            338 => t.alpha = entry_values(src, en, entry, 16).is_some_and(|v| v.iter().any(|s| matches!(s, 1 | 2))),
            34675 => t.profile = Some((u64::from(en.u32(entry, 8)?), usize::try_from(en.u32(entry, 4)?).ok()?)),
            _ => {}
        }
    }
    Some(t)
}

fn tiff_file(src: &mut dyn Bytes) -> Option<ImageInfo> {
    let t = tiff(src)?;
    if t.width == 0 || t.height == 0 {
        return None;
    }
    let mut info = ImageInfo::new("tiff", t.width, t.height);
    info.bits = t.bits.or(Some(1));
    info.mode = match t.photometric {
        Some(0 | 1) if info.bits == Some(1) => Some("bitmap"),
        Some(0 | 1) => Some("gray"),
        // 6 is YCbCr: RGB once decoded.
        Some(2 | 6) => Some("rgb"),
        Some(3) => Some("indexed"),
        Some(5) => Some("cmyk"),
        Some(8 | 9) => Some("lab"),
        _ => None,
    };
    info.alpha = t.alpha;
    info.ppi = t.ppi();
    info.orientation = t.orientation;
    info.icc = t.profile.filter(|(_, n)| *n <= MAX_PROFILE).and_then(|(at, n)| src.get(at, n)).and_then(|p| icc_description(&p));
    Some(info)
}

// ---- GIF ---------------------------------------------------------------------------------------

fn gif(src: &mut dyn Bytes) -> Option<ImageInfo> {
    let h = src.get(0, 13)?;
    let mut info = ImageInfo::new("gif", u32::from(le16(&h, 6)?), u32::from(le16(&h, 8)?));
    (info.mode, info.bits) = (Some("indexed"), Some(8));
    let packed = *h.get(10)?;
    let table = if packed & 0x80 != 0 { 3u64 << ((packed & 7) + 1) } else { 0 };
    // The blocks before the first picture: its graphic control extension says whether one
    // color is transparent.
    let mut at = 13 + table;
    for _ in 0..1024 {
        let Some(block) = src.get(at, 2) else { break };
        if block.first() != Some(&0x21) {
            break;
        }
        if block.get(1) == Some(&0xF9) {
            info.alpha = src.get(at + 3, 1).is_some_and(|p| p.first().is_some_and(|p| p & 1 != 0));
            break;
        }
        // Another extension: its sub-blocks, to the empty one.
        at += 2;
        loop {
            let Some(size) = src.get(at, 1).and_then(|s| s.first().copied()) else { return Some(info) };
            at += 1 + u64::from(size);
            if size == 0 {
                break;
            }
        }
    }
    Some(info)
}

// ---- WebP --------------------------------------------------------------------------------------

fn webp(src: &mut dyn Bytes) -> Option<ImageInfo> {
    let mut info = ImageInfo::new("webp", 0, 0);
    (info.mode, info.bits) = (Some("rgb"), Some(8));
    let mut at = 12u64;
    let mut profile_follows = false;
    for _ in 0..256 {
        let Some(h) = src.get(at, 8) else { break };
        let size = u64::from(le32(&h, 4)?);
        let body = at + 8;
        match h.get(..4)? {
            // The extended header: flags, then the canvas, each side minus one in 24 bits.
            b"VP8X" => {
                let d = src.get(body, 10)?;
                let flags = *d.first()?;
                let side = |at: usize| Some(1 + u32::from(le16(&d, at)?) + (u32::from(*d.get(at + 2)?) << 16));
                (info.width, info.height) = (side(4)?, side(7)?);
                info.alpha = flags & 0x10 != 0;
                profile_follows = flags & 0x20 != 0;
                if !profile_follows {
                    break;
                }
            }
            b"ICCP" => {
                info.icc = usize::try_from(size).ok().filter(|n| *n <= MAX_PROFILE).and_then(|n| src.get(body, n)).and_then(|p| icc_description(&p));
                break;
            }
            // Lossy: the frame tag, the start code, then 14 bits a side.
            b"VP8 " => {
                let d = src.get(body, 10)?;
                if info.width == 0 && d.get(3..6)? == [0x9D, 0x01, 0x2A] {
                    (info.width, info.height) = (u32::from(le16(&d, 6)? & 0x3FFF), u32::from(le16(&d, 8)? & 0x3FFF));
                }
                break;
            }
            // Lossless: the signature, 14 bits a side minus one, the alpha bit.
            b"VP8L" => {
                let d = src.get(body, 5)?;
                if info.width == 0 && d.first() == Some(&0x2F) {
                    let bits = le32(&d, 1)?;
                    (info.width, info.height) = ((bits & 0x3FFF) + 1, ((bits >> 14) & 0x3FFF) + 1);
                    info.alpha = (bits >> 28) & 1 != 0;
                }
                break;
            }
            _ if !profile_follows && info.width != 0 => break,
            _ => {}
        }
        // Chunks are padded to an even length.
        at = body.checked_add(size + (size & 1))?;
    }
    (info.width != 0 && info.height != 0).then_some(info)
}

// ---- PSD / PSB ---------------------------------------------------------------------------------

fn psd(src: &mut dyn Bytes) -> Option<ImageInfo> {
    let h = src.get(0, 26)?;
    let format = match be16(&h, 4)? {
        1 => "psd",
        2 => "psb",
        _ => return None,
    };
    let channels = be16(&h, 12)?;
    let mut info = ImageInfo::new(format, be32(&h, 18)?, be32(&h, 14)?);
    info.bits = Some(be16(&h, 22)?);
    // The mode, and how many channels it needs by itself: one more is alpha.
    let (mode, own) = match be16(&h, 24)? {
        0 => ("bitmap", 1),
        1 => ("gray", 1),
        2 => ("indexed", 1),
        3 => ("rgb", 3),
        4 => ("cmyk", 4),
        7 => ("multichannel", channels),
        8 => ("duotone", 1),
        9 => ("lab", 3),
        _ => return None,
    };
    info.mode = Some(mode);
    info.alpha = channels > own;
    // The color mode data, then the image resources: `8BIM`, an id, a padded name, a padded block.
    let color_data = u64::from(be32(&src.get(26, 4)?, 0)?);
    let mut at = 30u64.checked_add(color_data)?;
    let Some(end) = src.get(at, 4).and_then(|l| be32(&l, 0)).map(|l| at + 4 + u64::from(l)) else { return Some(info) };
    at += 4;
    for _ in 0..8192 {
        if at + 12 > end {
            break;
        }
        let Some(r) = src.get(at, 7) else { break };
        if r.get(..4) != Some(b"8BIM") {
            break;
        }
        let (Some(id), Some(name)) = (be16(&r, 4), r.get(6).map(|n| u64::from(*n))) else { break };
        // The name with its length byte, padded to an even length.
        let size_at = at + 6 + ((name + 2) & !1);
        let Some(size) = src.get(size_at, 4).and_then(|s| be32(&s, 0)).map(u64::from) else { break };
        let data = size_at + 4;
        match id {
            // The resolution as 16.16 fixed point; unit 1 per inch, 2 per cm.
            1005 => {
                if let Some(d) = src.get(data, 6)
                    && let Some(x) = be32(&d, 0).map(|x| f64::from(x) / 65536.0).filter(|x| *x > 0.0)
                {
                    info.ppi = Some(if be16(&d, 4) == Some(2) { x * 2.54 } else { x });
                }
            }
            1039 => {
                info.icc = usize::try_from(size).ok().filter(|n| *n <= MAX_PROFILE).and_then(|n| src.get(data, n)).and_then(|p| icc_description(&p));
            }
            _ => {}
        }
        let Some(next) = data.checked_add((size + 1) & !1) else { break };
        at = next;
    }
    Some(info)
}

// ---- AVIF / HEIC (ISO base media boxes) --------------------------------------------------------

/// `avif` or `heic` by the brands of the `ftyp` box; `None` for another kind of file (a video).
fn heif_format(src: &mut dyn Bytes) -> Option<&'static str> {
    let size = u64::from(be32(&src.get(0, 4)?, 0)?);
    if !(16..=4096).contains(&size) {
        return None;
    }
    // The major brand, a version, then the compatible brands.
    let ftyp = src.get(8, usize::try_from(size - 8).ok()?)?;
    let brands: Vec<&[u8]> =
        ftyp.get(..4).into_iter().chain(ftyp.get(8..).unwrap_or_default().as_chunks::<4>().0.iter().map(<[u8; 4]>::as_slice)).collect();
    if brands.iter().any(|b| matches!(*b, b"avif" | b"avis")) {
        Some("avif")
    } else if brands.iter().any(|b| matches!(*b, b"heic" | b"heix" | b"hevc" | b"hevx" | b"heim" | b"heis" | b"hevm" | b"hevs" | b"mif1" | b"msf1")) {
        Some("heic")
    } else {
        None
    }
}

/// The boxes in `b`: each one's type and what it holds.
fn boxes(b: &[u8]) -> Vec<(&[u8], &[u8])> {
    let mut out = Vec::new();
    let mut at = 0usize;
    while let (Some(size), Some(kind)) = (be32(b, at), b.get(at + 4..at + 8)) {
        // 1: the real size follows as 64 bits; 0: to the end.
        let (header, size) = match size {
            1 => match be64(b, at + 8).and_then(|s| usize::try_from(s).ok()) {
                Some(size) => (16, size),
                None => break,
            },
            0 => (8, b.len() - at),
            n => (8, usize::try_from(n).unwrap_or(usize::MAX)),
        };
        let Some(end) = at.checked_add(size) else { break };
        let Some(payload) = b.get(at + header..end) else { break };
        out.push((kind, payload));
        at = end;
    }
    out
}

/// The properties of the primary item, in the file's order: `pitm` names the item, `ipma` lists
/// which of `ipco`'s boxes (counted from 1) each item has. `None` when the file does not say.
fn primary_properties<'a>(meta: &[u8], properties: &[(&'a [u8], &'a [u8])]) -> Option<Vec<(&'a [u8], &'a [u8])>> {
    let top = boxes(meta);
    let find = |kind: &[u8]| top.iter().find(|(k, _)| *k == kind).map(|(_, p)| *p);
    // A version, flags, then the id in 16 or 32 bits.
    let pitm = find(b"pitm")?;
    let primary = if *pitm.first()? == 0 { u32::from(be16(pitm, 4)?) } else { be32(pitm, 4)? };
    let iprp = find(b"iprp")?;
    let ipma = boxes(iprp).into_iter().find(|(k, _)| *k == b"ipma").map(|(_, p)| p)?;
    let (version, wide) = (*ipma.first()?, ipma.get(3)? & 1 != 0);
    let mut at = 8usize;
    for _ in 0..be32(ipma, 4)? {
        let item = if version == 0 {
            at += 2;
            u32::from(be16(ipma, at - 2)?)
        } else {
            at += 4;
            be32(ipma, at - 4)?
        };
        let count = usize::from(*ipma.get(at)?);
        at += 1;
        let mut own = Vec::new();
        for _ in 0..count {
            // The top bit says the property is essential.
            let index = if wide {
                at += 2;
                usize::from(be16(ipma, at - 2)? & 0x7FFF)
            } else {
                at += 1;
                usize::from(ipma.get(at - 1)? & 0x7F)
            };
            if let Some(property) = index.checked_sub(1).and_then(|i| properties.get(i)) {
                own.push(*property);
            }
        }
        if item == primary {
            return Some(own);
        }
    }
    None
}

fn heif(src: &mut dyn Bytes, format: &'static str) -> Option<ImageInfo> {
    // The `meta` box, at the top level: read whole, it is small (the pixels are in `mdat`).
    let mut at = 0u64;
    let mut meta = None;
    for _ in 0..64 {
        let Some(h) = src.get(at, 8) else { break };
        let (mut header, mut size) = (8u64, u64::from(be32(&h, 0)?));
        if size == 1 {
            (header, size) = (16, be64(&src.get(at + 8, 8)?, 0)?);
        } else if size == 0 {
            size = src.len().checked_sub(at)?;
        }
        if h.get(4..8)? == b"meta" {
            // A version and flags come first.
            meta = src.get(at + header + 4, usize::try_from(size.checked_sub(header + 4)?).ok()?);
            break;
        }
        if size < header {
            return None;
        }
        at = at.checked_add(size)?;
    }
    let meta = meta?;
    let find = |b: &[u8], kind: &[u8]| boxes(b).into_iter().find(|(k, _)| *k == kind).map(|(_, p)| p.to_vec());
    let ipco = find(&find(&meta, b"iprp")?, b"ipco")?;
    let all = boxes(&ipco);
    let mut info = ImageInfo::new(format, 0, 0);
    // The picture is the primary item: a file holds others too (tiles, a thumbnail, the alpha
    // plane). Its properties apply in order: the coded size, a crop, a turn.
    let own = primary_properties(&meta, &all);
    let (mut channels, mut coded) = (None, None);
    for (kind, p) in own.as_deref().unwrap_or(&all) {
        match *kind {
            // Without the primary item's own list: the largest size there is.
            b"ispe" => {
                if let (Some(w), Some(h)) = (be32(p, 4), be32(p, 8))
                    && (own.is_some() || u64::from(w) * u64::from(h) > u64::from(info.width) * u64::from(info.height))
                {
                    (info.width, info.height) = (w, h);
                }
            }
            // The clean aperture: the picture is this part of the coded one (width and height
            // as fractions).
            b"clap" if own.is_some() => {
                let side = |at: usize| be32(p, at).zip(be32(p, at + 4)).filter(|(_, d)| *d != 0).map(|(n, d)| n / d).filter(|s| *s != 0);
                if let (Some(w), Some(h)) = (side(0), side(8)) {
                    (info.width, info.height) = (w.min(info.width), h.min(info.height));
                }
            }
            // Quarter turns anticlockwise, said as the EXIF orientation that shows the same.
            b"irot" if own.is_some() => {
                info.orientation = match p.first().map(|a| a & 3) {
                    Some(1) => Some(8),
                    Some(2) => Some(3),
                    Some(3) => Some(6),
                    _ => info.orientation,
                };
            }
            b"pixi" if info.bits.is_none() => {
                channels = p.get(4).copied();
                info.bits = p.get(5).map(|b| u16::from(*b));
            }
            b"colr" => match p.get(..4) {
                Some(b"prof" | b"rICC") if info.icc.is_none() => info.icc = p.get(4..).and_then(icc_description),
                Some(b"nclx") if coded.is_none() => coded = coded_color(be16(p, 4), be16(p, 6)),
                _ => {}
            },
            _ => {}
        }
    }
    // An auxiliary picture of any item: alpha by its name (HEVC's `auxid:1` is alpha too).
    info.alpha = all.iter().filter(|(kind, _)| *kind == b"auxC").any(|(_, p)| {
        let urn = p.get(4..).unwrap_or_default();
        urn.windows(5).any(|w| w == b"alpha") || urn.windows(7).any(|w| w == b"auxid:1")
    });
    info.mode = Some(if channels == Some(1) { "gray" } else { "rgb" });
    info.icc = info.icc.or(coded);
    (info.width != 0 && info.height != 0).then_some(info)
}

/// The color space a file names by code points (primaries, transfer) instead of a profile;
/// `None` when it leaves the primaries unspecified (2).
fn coded_color(primaries: Option<u16>, transfer: Option<u16>) -> Option<String> {
    let name = match (primaries?, transfer) {
        (2, _) => return None,
        (1, Some(13)) => "sRGB".to_owned(),
        (1, _) => "Rec. 709".to_owned(),
        (12, Some(16)) => "Display P3 PQ".to_owned(),
        (12, _) => "Display P3".to_owned(),
        (9, Some(16)) => "Rec. 2100 PQ".to_owned(),
        (9, Some(18)) => "Rec. 2100 HLG".to_owned(),
        (9, _) => "Rec. 2020".to_owned(),
        (p, t) => format!("primaries {p}, transfer {}", t.unwrap_or(2)),
    };
    Some(format!("{name} (coded, no profile)"))
}

// ---- ICC profiles ------------------------------------------------------------------------------

/// What an ICC profile calls itself (its `desc` tag); without one, its color space.
fn icc_description(profile: &[u8]) -> Option<String> {
    if profile.len() < 132 || profile.get(36..40) != Some(b"acsp") {
        return None;
    }
    let count = usize::try_from(be32(profile, 128)?).ok()?.min(256);
    let described = (0..count).find_map(|i| {
        let entry = profile.get(132 + 12 * i..144 + 12 * i)?;
        if entry.get(..4)? != b"desc" {
            return None;
        }
        let (at, size) = (usize::try_from(be32(entry, 4)?).ok()?, usize::try_from(be32(entry, 8)?).ok()?);
        // A profile cut short (a piece is missing) still gives what is there.
        let data = profile.get(at..at.checked_add(size)?.min(profile.len()))?;
        let text = match data.get(..4)? {
            // Version 2: a count, then ASCII with its zero.
            b"desc" => {
                let n = usize::try_from(be32(data, 8)?).ok()?;
                data.get(12..12usize.checked_add(n)?)?.iter().take_while(|b| **b != 0).map(|b| char::from(*b)).collect::<String>()
            }
            // Version 4: records of language, country, length and offset, the text in UTF-16.
            b"mluc" => {
                let (n, at) = (usize::try_from(be32(data, 20)?).ok()?, usize::try_from(be32(data, 24)?).ok()?);
                let units: Vec<u16> = data.get(at..at.checked_add(n)?)?.as_chunks::<2>().0.iter().map(|c| u16::from_be_bytes(*c)).collect();
                String::from_utf16_lossy(&units)
            }
            _ => return None,
        };
        let text = text.trim().to_owned();
        (!text.is_empty()).then_some(text)
    });
    described.or_else(|| {
        let space: String = profile.get(16..20)?.iter().map(|b| char::from(*b)).collect();
        Some(format!("a {} profile without a description", space.trim()))
    })
}

// ---- inflate (for a PNG's profile) -------------------------------------------------------------

/// The bytes of a zlib stream (RFC 1950, RFC 1951), at most `max` of them; `None` when it is
/// not one. Small and slow: it only ever unpacks a color profile.
fn inflate(data: &[u8], max: usize) -> Option<Vec<u8>> {
    // The header: deflate (8), no preset dictionary.
    if data.first()? & 0x0F != 8 || data.get(1)? & 0x20 != 0 {
        return None;
    }
    let mut s = Bits { data: data.get(2..)?, at: 0, hold: 0, held: 0 };
    let mut out = Vec::new();
    loop {
        let last = s.bits(1)? == 1;
        match s.bits(2)? {
            // Stored: to the next byte, a length, its complement, the bytes.
            0 => {
                (s.hold, s.held) = (0, 0);
                let len = usize::from(le16(s.data, s.at)?);
                if le16(s.data, s.at + 2)? != !le16(s.data, s.at)? {
                    return None;
                }
                out.extend_from_slice(s.data.get(s.at + 4..s.at + 4 + len)?);
                s.at += 4 + len;
            }
            1 => {
                let mut lengths = [8u8; 288];
                lengths.get_mut(144..256)?.fill(9);
                lengths.get_mut(256..280)?.fill(7);
                block(&mut s, &mut out, &Huffman::new(&lengths)?, &Huffman::new(&[5u8; 30])?, max)?;
            }
            2 => {
                let (literals, distances, codes) = (s.bits(5)? as usize + 257, s.bits(5)? as usize + 1, s.bits(4)? as usize + 4);
                if literals > 286 || distances > 30 {
                    return None;
                }
                // The lengths of the code that packs the lengths, in this fixed order.
                const ORDER: [usize; 19] = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];
                let mut code_lengths = [0u8; 19];
                for at in ORDER.iter().take(codes) {
                    *code_lengths.get_mut(*at)? = u8::try_from(s.bits(3)?).ok()?;
                }
                let code = Huffman::new(&code_lengths)?;
                let mut lengths = Vec::with_capacity(literals + distances);
                while lengths.len() < literals + distances {
                    let (value, times) = match code.decode(&mut s)? {
                        n @ 0..=15 => (u8::try_from(n).ok()?, 1),
                        16 => (*lengths.last()?, 3 + s.bits(2)? as usize),
                        17 => (0, 3 + s.bits(3)? as usize),
                        _ => (0, 11 + s.bits(7)? as usize),
                    };
                    lengths.extend(std::iter::repeat_n(value, times));
                }
                if lengths.len() != literals + distances {
                    return None;
                }
                let (lit, dist) = lengths.split_at(literals);
                block(&mut s, &mut out, &Huffman::new(lit)?, &Huffman::new(dist)?, max)?;
            }
            _ => return None,
        }
        if last || out.len() >= max {
            out.truncate(max);
            return Some(out);
        }
    }
}

struct Bits<'a> {
    data: &'a [u8],
    at: usize,
    hold: u32,
    held: u32,
}

impl Bits<'_> {
    /// The next `n` bits (at most 16), lowest first.
    fn bits(&mut self, n: u32) -> Option<u32> {
        while self.held < n {
            self.hold |= u32::from(*self.data.get(self.at)?) << self.held;
            self.at += 1;
            self.held += 8;
        }
        let value = self.hold & ((1 << n) - 1);
        self.hold >>= n;
        self.held -= n;
        Some(value)
    }
}

/// A canonical Huffman code: how many codes of each length, and the symbols in code order.
struct Huffman {
    count: [u16; 16],
    symbols: Vec<u16>,
}

impl Huffman {
    fn new(lengths: &[u8]) -> Option<Self> {
        let mut count = [0u16; 16];
        for len in lengths {
            *count.get_mut(usize::from(*len))? += 1;
        }
        // Where each length's symbols start: after those of every shorter length. Length 0 means
        // the symbol is not used.
        let mut next = [0u16; 16];
        for len in 2..16 {
            *next.get_mut(len)? = next.get(len - 1)? + count.get(len - 1)?;
        }
        let mut symbols = vec![0u16; lengths.len()];
        for (symbol, len) in lengths.iter().enumerate().filter(|(_, len)| **len != 0) {
            let slot = next.get_mut(usize::from(*len))?;
            *symbols.get_mut(usize::from(*slot))? = u16::try_from(symbol).ok()?;
            *slot += 1;
        }
        Some(Self { count, symbols })
    }

    fn decode(&self, s: &mut Bits) -> Option<u16> {
        let (mut code, mut first, mut index) = (0i32, 0i32, 0i32);
        for len in 1..16 {
            code |= i32::try_from(s.bits(1)?).ok()?;
            let count = i32::from(*self.count.get(len)?);
            if code - count < first {
                return self.symbols.get(usize::try_from(index + (code - first)).ok()?).copied();
            }
            index += count;
            first = (first + count) << 1;
            code <<= 1;
        }
        None
    }
}

/// One block of literals and (length, distance) copies, to its end code.
fn block(s: &mut Bits, out: &mut Vec<u8>, literals: &Huffman, distances: &Huffman, max: usize) -> Option<()> {
    const LENGTH: [(u16, u32); 29] = [
        (3, 0),
        (4, 0),
        (5, 0),
        (6, 0),
        (7, 0),
        (8, 0),
        (9, 0),
        (10, 0),
        (11, 1),
        (13, 1),
        (15, 1),
        (17, 1),
        (19, 2),
        (23, 2),
        (27, 2),
        (31, 2),
        (35, 3),
        (43, 3),
        (51, 3),
        (59, 3),
        (67, 4),
        (83, 4),
        (99, 4),
        (115, 4),
        (131, 5),
        (163, 5),
        (195, 5),
        (227, 5),
        (258, 0),
    ];
    const DISTANCE: [(u16, u32); 30] = [
        (1, 0),
        (2, 0),
        (3, 0),
        (4, 0),
        (5, 1),
        (7, 1),
        (9, 2),
        (13, 2),
        (17, 3),
        (25, 3),
        (33, 4),
        (49, 4),
        (65, 5),
        (97, 5),
        (129, 6),
        (193, 6),
        (257, 7),
        (385, 7),
        (513, 8),
        (769, 8),
        (1025, 9),
        (1537, 9),
        (2049, 10),
        (3073, 10),
        (4097, 11),
        (6145, 11),
        (8193, 12),
        (12289, 12),
        (16385, 13),
        (24577, 13),
    ];
    while out.len() < max {
        match literals.decode(s)? {
            byte @ 0..=255 => out.push(u8::try_from(byte).ok()?),
            256 => return Some(()),
            symbol => {
                let (base, extra) = *LENGTH.get(usize::from(symbol) - 257)?;
                let len = usize::from(base) + s.bits(extra)? as usize;
                let (base, extra) = *DISTANCE.get(usize::from(distances.decode(s)?))?;
                let distance = usize::from(base) + s.bits(extra)? as usize;
                let from = out.len().checked_sub(distance)?;
                for i in 0..len {
                    out.push(*out.get(from + i)?);
                }
            }
        }
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/image_info").join(name)
    }

    /// `(width, height, format, mode, bits, alpha)`.
    type Basics = (u32, u32, &'static str, Option<&'static str>, Option<u16>, bool);

    /// The basics and the rest of the fixture `name`.
    fn of(name: &str) -> (Basics, ImageInfo) {
        let info = read(&fixture(name)).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(info.bytes, std::fs::metadata(fixture(name)).unwrap().len(), "{name}");
        ((info.width, info.height, info.format, info.mode, info.bits, info.alpha), info)
    }

    fn ppi(info: &ImageInfo) -> Option<f64> {
        info.ppi.map(|p| (p * 100.0).round() / 100.0)
    }

    #[test]
    fn png() {
        let (basics, info) = of("rgba-p3-300.png");
        assert_eq!(basics, (40, 30, "png", Some("rgb"), Some(16), true));
        // Stored per metre: 11811 → 300 ppi.
        assert_eq!(ppi(&info), Some(300.0));
        // The profile is deflated in the file: its own description is read, not the chunk's name.
        assert_eq!(info.icc.as_deref(), Some("Display P3"));

        // A palette with a tRNS chunk has transparency; 2835 pixels per metre is 72 ppi; the sRGB
        // chunk names the color space without a profile.
        let (basics, info) = of("indexed-trns.png");
        assert_eq!(basics, (17, 9, "png", Some("indexed"), Some(2), true));
        assert_eq!((info.ppi, info.icc.as_deref()), (Some(72.0), Some("sRGB (tagged, no profile)")));

        assert_eq!(of("gray.png").0, (8, 8, "png", Some("gray"), Some(8), false));
    }

    #[test]
    fn jpeg() {
        let (basics, info) = of("rgb-420-p3-72.jpg");
        assert_eq!(basics, (48, 32, "jpeg", Some("rgb"), Some(8), false));
        assert_eq!((ppi(&info), info.icc.as_deref(), info.subsampling), (Some(72.0), Some("Display P3"), Some("4:2:0")));

        let (basics, info) = of("rgb-444.jpg");
        assert_eq!(basics, (16, 16, "jpeg", Some("rgb"), Some(8), false));
        assert_eq!((info.icc, info.subsampling, info.orientation), (None, Some("4:4:4"), None));

        let (basics, info) = of("cmyk.jpg");
        assert_eq!(basics, (16, 24, "jpeg", Some("cmyk"), Some(8), false));
        assert_eq!(info.subsampling, None);

        // A progressive one has another frame marker.
        assert_eq!(of("gray-progressive.jpg").0, (16, 24, "jpeg", Some("gray"), Some(8), false));
    }

    /// A little-endian TIFF directory with an orientation, 240 pixels per unit and the unit.
    fn exif(orientation: u16, unit: u16) -> Vec<u8> {
        let mut t = b"II*\0\x08\0\0\0\x03\0".to_vec();
        let short = |tag: u16, value: u16| [&tag.to_le_bytes()[..], &3u16.to_le_bytes(), &1u32.to_le_bytes(), &value.to_le_bytes(), &[0, 0]].concat();
        t.extend(short(274, orientation));
        // The rational is after the directory: 8 + 2 + 3 × 12 + 4.
        t.extend([&282u16.to_le_bytes()[..], &5u16.to_le_bytes(), &1u32.to_le_bytes(), &50u32.to_le_bytes()].concat());
        t.extend(short(296, unit));
        t.extend(0u32.to_le_bytes());
        t.extend([240u32.to_le_bytes(), 1u32.to_le_bytes()].concat());
        t
    }

    #[test]
    fn a_jpegs_exif_gives_the_orientation_and_the_ppi() {
        let dir = tempfile::tempdir().unwrap();
        let plain = std::fs::read(fixture("rgb-444.jpg")).unwrap();
        let write = |name: &str, orientation: u16, unit: u16| {
            let body = [&b"Exif\0\0"[..], &exif(orientation, unit)].concat();
            let segment = [&[0xFF, 0xE1][..], &u16::try_from(body.len() + 2).unwrap().to_be_bytes(), &body].concat();
            // Right after the start marker, as a camera writes it.
            let path = dir.path().join(name);
            std::fs::write(&path, [&plain[..2], &segment, &plain[2..]].concat()).unwrap();
            path
        };
        let info = read(&write("turned.jpg", 6, 2)).unwrap();
        assert_eq!((info.width, info.height, info.orientation, info.ppi), (16, 16, Some(6), Some(240.0)));
        assert_eq!(info.to_json(Path::new("turned.jpg"))["orientation"], 6);
        // Per centimetre; an upright picture does not mention its orientation.
        let info = read(&write("cm.jpg", 1, 3)).unwrap();
        assert_eq!((info.orientation, ppi(&info)), (Some(1), Some(609.6)));
        assert!(info.to_json(Path::new("cm.jpg")).get("orientation").is_none());
    }

    #[test]
    fn webp() {
        // Lossy, lossless and the extended form each keep the size elsewhere.
        assert_eq!(of("lossy.webp").0, (20, 10, "webp", Some("rgb"), Some(8), false));
        assert_eq!(of("lossless-alpha.webp").0, (20, 10, "webp", Some("rgb"), Some(8), true));
        let (basics, info) = of("extended-p3.webp");
        assert_eq!(basics, (20, 10, "webp", Some("rgb"), Some(8), false));
        assert_eq!(info.icc.as_deref(), Some("Display P3"));
    }

    #[test]
    fn tiff() {
        let (basics, info) = of("rgba16-p3-300-le.tif");
        assert_eq!(basics, (12, 7, "tiff", Some("rgb"), Some(16), true));
        assert_eq!((ppi(&info), info.icc.as_deref()), (Some(300.0), Some("Display P3")));
        // Big-endian, CMYK, the resolution per centimetre.
        let (basics, info) = of("cmyk-be-cm.tif");
        assert_eq!(basics, (12, 7, "tiff", Some("cmyk"), Some(16), false));
        assert_eq!((ppi(&info), info.icc), (Some(300.0), None));
    }

    #[test]
    fn gif() {
        assert_eq!(of("transparent.gif").0, (9, 5, "gif", Some("indexed"), Some(8), true));
        assert_eq!(of("opaque.gif").0, (9, 5, "gif", Some("indexed"), Some(8), false));
    }

    #[test]
    fn psd() {
        let (basics, info) = of("rgba-p3-300.psd");
        assert_eq!(basics, (14, 6, "psd", Some("rgb"), Some(16), true));
        assert_eq!((ppi(&info), info.icc.as_deref()), (Some(300.0), Some("Display P3")));
        let (basics, info) = of("cmyk-150.psd");
        assert_eq!(basics, (14, 6, "psd", Some("cmyk"), Some(16), false));
        assert_eq!((ppi(&info), info.icc), (Some(150.0), None));
    }

    #[test]
    fn heic_and_avif() {
        let (basics, info) = of("p3.heic");
        assert_eq!(basics, (48, 32, "heic", Some("rgb"), Some(8), false));
        assert_eq!(info.icc.as_deref(), Some("Display P3"));
        // Coded as 64 × 64 with a clean aperture of 40 × 30; the alpha plane is an item of its own.
        assert_eq!(of("alpha.heic").0, (40, 30, "heic", Some("rgb"), Some(10), true));

        let (basics, info) = of("p3.avif");
        assert_eq!(basics, (48, 32, "avif", Some("rgb"), Some(8), false));
        assert_eq!(info.icc.as_deref(), Some("Display P3"));
        assert_eq!(of("alpha.avif").0, (40, 30, "avif", Some("rgb"), Some(10), true));
        // Without a profile the file names its color space by code points.
        let (basics, info) = of("magick.avif");
        assert_eq!(basics, (24, 16, "avif", Some("rgb"), Some(12), false));
        assert_eq!(info.icc, None);
    }

    #[test]
    fn what_is_not_an_image_says_so() {
        let dir = tempfile::tempdir().unwrap();
        let file = |name: &str, bytes: &[u8]| {
            let path = dir.path().join(name);
            std::fs::write(&path, bytes).unwrap();
            path
        };
        assert!(read(&file("notes.png", b"just text")).unwrap_err().contains("not an image"));
        assert!(read(&file("empty.jpg", b"")).unwrap_err().contains("not an image"));
        // A video is boxes too, with other brands.
        assert!(read(&file("clip.mp4", b"\0\0\0\x18ftypisom\0\0\0\0isommp42")).unwrap_err().contains("not an image"));
        // Cut short: never a panic, never a guess.
        for name in
            ["rgba-p3-300.png", "rgb-420-p3-72.jpg", "lossy.webp", "rgba16-p3-300-le.tif", "opaque.gif", "rgba-p3-300.psd", "p3.heic", "p3.avif"]
        {
            let whole = std::fs::read(fixture(name)).unwrap();
            for cut in [3, 9, 14, 20, 27, 40, 100, whole.len() / 2, whole.len() - 1] {
                let _ = read(&file("cut.bin", &whole[..cut.min(whole.len())]));
            }
            assert!(read(&file("cut.bin", &whole[..12])).is_err(), "{name}");
        }
        // A RAW file's header is a preview's.
        let raw = file("IMG_0001.dng", &std::fs::read(fixture("rgba16-p3-300-le.tif")).unwrap());
        assert!(read(&raw).unwrap_err().contains("camera RAW"));
        assert!(read(&dir.path().join("missing.png")).is_err());
    }

    #[test]
    fn the_answer_lists_files_and_folders_inside_the_roots() {
        let dir = tempfile::tempdir().unwrap();
        let (workspace, material, elsewhere) = (dir.path().join("CraftCrew"), dir.path().join("Photos"), dir.path().join("Private"));
        let task = workspace.join("tasks/t1");
        for folder in [&task.join("out/web"), &material, &elsewhere] {
            std::fs::create_dir_all(folder).unwrap();
        }
        let put = |from: &str, to: &Path| {
            std::fs::copy(fixture(from), to).unwrap();
        };
        put("rgb-444.jpg", &task.join("out/b.jpg"));
        put("gray.png", &task.join("out/a.png"));
        put("lossy.webp", &task.join("out/web/c.webp"));
        std::fs::write(task.join("out/notes.txt"), "not listed").unwrap();
        std::fs::write(task.join("out/.hidden.png"), "not listed").unwrap();
        std::fs::write(task.join("out/broken.png"), "listed, with its error").unwrap();
        put("opaque.gif", &material.join("logo.gif"));
        put("opaque.gif", &elsewhere.join("secret.gif"));
        let roots = [workspace.clone(), material.clone()];
        let ask = |paths: &[&str]| answer(&paths.iter().map(|p| (*p).to_owned()).collect::<Vec<_>>(), &task, &roots);

        // A folder, relative to the task folder: its images in name order, subfolders too.
        let got = ask(&["out"]).unwrap();
        let names: Vec<String> =
            got["files"].as_array().unwrap().iter().map(|f| f["path"].as_str().unwrap().rsplit('/').next().unwrap().to_owned()).collect();
        assert_eq!(names, ["a.png", "b.jpg", "broken.png", "c.webp"]);
        assert_eq!(got["count"], 4);
        assert_eq!(
            got["files"][1],
            json!({"path": task.join("out/b.jpg"), "width": 16, "height": 16, "format": "jpeg", "mode": "rgb", "bits": 8, "ppi": null,
                   "icc": null, "alpha": false, "bytes": 309, "subsampling": "4:4:4"})
        );
        assert!(got["files"][2]["error"].as_str().unwrap().contains("not an image"), "{got}");
        assert!(got.get("note").is_none());

        // Files by name, also from the material; a file named so is read whatever its extension.
        let logo = material.join("logo.gif").display().to_string();
        let got = ask(&[&logo, "out/notes.txt"]).unwrap();
        assert_eq!((got["files"][0]["format"].as_str(), got["files"][0]["width"].as_u64()), (Some("gif"), Some(9)));
        assert!(got["files"][1]["error"].is_string());

        // Outside the roots, by name, by `..` or through a link: refused, nothing is read.
        let secret = elsewhere.join("secret.gif").display().to_string();
        for outside in [secret.as_str(), "../../../Private/secret.gif", "../../../Private"] {
            let e = ask(&["out/a.png", outside]).unwrap_err();
            assert!(e.contains("outside this task's folders"), "{e}");
        }
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(&elsewhere, task.join("out/link")).unwrap();
            assert!(ask(&["out/link/secret.gif"]).unwrap_err().contains("outside"));
            assert!(ask(&["out/link"]).unwrap_err().contains("outside"));
            // A folder's own links are not followed.
            assert_eq!(ask(&["out"]).unwrap()["count"], 4);
        }
        assert!(ask(&["out/missing.png"]).unwrap_err().contains("missing.png"));

        // An empty folder says so.
        std::fs::create_dir_all(task.join("empty")).unwrap();
        assert!(ask(&["empty"]).unwrap()["note"].as_str().unwrap().contains("No image files"));
    }

    #[test]
    fn at_most_500_files_in_one_answer() {
        let dir = tempfile::tempdir().unwrap();
        let gif = std::fs::read(fixture("opaque.gif")).unwrap();
        for i in 0..MAX_FILES + 3 {
            std::fs::write(dir.path().join(format!("{i:04}.gif")), &gif).unwrap();
        }
        let got = answer(&[dir.path().display().to_string()], dir.path(), &[dir.path().to_owned()]).unwrap();
        assert_eq!(got["count"], 500);
        assert_eq!(got["files"][499]["path"].as_str().map(|p| p.ends_with("0499.gif")), Some(true));
        assert!(got["note"].as_str().unwrap().contains("first 500"));
    }

    #[test]
    fn code_points_name_a_color_space_without_a_profile() {
        assert_eq!(coded_color(Some(1), Some(13)).as_deref(), Some("sRGB (coded, no profile)"));
        assert_eq!(coded_color(Some(12), Some(13)).as_deref(), Some("Display P3 (coded, no profile)"));
        assert_eq!(coded_color(Some(9), Some(16)).as_deref(), Some("Rec. 2100 PQ (coded, no profile)"));
        // Unspecified says nothing.
        assert_eq!(coded_color(Some(2), Some(2)), None);
        assert_eq!(coded_color(None, None), None);
    }

    #[test]
    fn inflate_reads_stored_and_fixed_blocks() {
        // As zlib writes them at levels 0 and 9. A dynamic block is the profile of the PNG fixture.
        let stored = [0x78, 0x01, 0x01, 0x05, 0x00, 0xFA, 0xFF, b'h', b'e', b'l', b'l', b'o', 0x06, 0x2C, 0x02, 0x15];
        assert_eq!(inflate(&stored, 100).as_deref(), Some(&b"hello"[..]));
        let fixed = [0x78, 0xDA, 0xCB, 0x48, 0xCD, 0xC9, 0xC9, 0x57, 0xC8, 0x40, 0x27, 0x01, 0x68, 0x03, 0x08, 0xB1];
        assert_eq!(inflate(&fixed, 100).as_deref(), Some(&b"hello hello hello hello"[..]));
        // At most `max` bytes, and nothing for what is not a zlib stream.
        assert_eq!(inflate(&fixed, 7).as_deref(), Some(&b"hello h"[..]));
        assert_eq!(inflate(b"plain text", 100), None);
        assert_eq!(inflate(&fixed[..6], 100), None);
    }
}

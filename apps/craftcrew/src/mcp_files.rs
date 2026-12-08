//! Files for the MCP client (`craftcrew mcp`): the files of a task folder, and a picture small
//! enough to hand over as an image block. The client's model has a limit on what one tool result
//! may hold, so a result is never sent as it is: it is made smaller first, by its longer side and
//! then, if it still is too heavy, further.

use std::io::Cursor;
use std::path::{Path, PathBuf};

use craftcrew_core::paths::Paths;

/// The longer side of a picture when the call does not say.
pub const DEFAULT_PX: u32 = 1024;
pub const MIN_PX: u32 = 64;
pub const MAX_PX: u32 = 2048;
/// The most bytes of one picture in a tool result, before base64 (about 800 KiB after it).
pub const PICTURE_BYTES: usize = 600 * 1024;
/// The most a decoded picture may take in memory: a result of 16 000 × 16 000 pixels still opens.
const DECODE_BYTES: u64 = 1 << 30;
/// Most files listed for one task.
pub const MAX_FILES: usize = 300;
/// How deep a task folder is listed.
const MAX_DEPTH: usize = 8;
/// The most text of a document returned with `get_file`.
pub const TEXT_BYTES: usize = 48 * 1024;

/// A picture ready for a tool result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    pub data: Vec<u8>,
    /// `image/jpeg`, or `image/png` when the picture has transparency.
    pub mime: &'static str,
    pub width: u32,
    pub height: u32,
    /// The file's own size in pixels.
    pub original: (u32, u32),
}

impl Picture {
    /// The MCP image block.
    pub fn block(&self) -> serde_json::Value {
        serde_json::json!({"type": "image", "data": craftcrew_core::hub::base64(&self.data), "mimeType": self.mime})
    }
}

/// `max_px` as asked, within what is allowed.
pub fn px(asked: Option<u64>) -> u32 {
    asked.map_or(DEFAULT_PX, |n| u32::try_from(n).unwrap_or(MAX_PX)).clamp(MIN_PX, MAX_PX)
}

/// The image file `path` with its longer side at most `max_px` and at most `limit` bytes: a JPEG,
/// or a PNG when it has transparency. A picture that is still too heavy is made smaller again
/// until it fits.
pub fn picture(path: &Path, max_px: u32, limit: usize) -> Result<Picture, String> {
    let name = path.file_name().map_or_else(|| path.display().to_string(), |n| n.to_string_lossy().into_owned());
    let mut reader = image::ImageReader::open(path).map_err(|e| format!("{name}: {e}"))?.with_guessed_format().map_err(|e| format!("{name}: {e}"))?;
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(DECODE_BYTES);
    reader.limits(limits);
    let full = reader.decode().map_err(|e| format!("{name} cannot be shown as a picture: {e}"))?;
    let original = (full.width(), full.height());
    let alpha = full.color().has_alpha();
    let mut side = max_px.clamp(MIN_PX, MAX_PX);
    loop {
        // Never larger than the file itself.
        let small = if original.0.max(original.1) > side { full.thumbnail(side, side) } else { full.clone() };
        let mut data = Vec::new();
        if alpha {
            small.write_to(&mut Cursor::new(&mut data), image::ImageFormat::Png).map_err(|e| format!("{name}: {e}"))?;
        } else {
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut data, 85).encode_image(&small.to_rgb8()).map_err(|e| format!("{name}: {e}"))?;
        }
        if data.len() <= limit || side <= MIN_PX {
            let mime = if alpha { "image/png" } else { "image/jpeg" };
            return Ok(Picture { data, mime, width: small.width(), height: small.height(), original });
        }
        side = (side.min(original.0.max(original.1)) * 3 / 4).max(MIN_PX);
    }
}

/// The real path of `path` when it is a file inside the workspace (`~/CraftCrew`): what the
/// tasks and sessions made is there. Links are followed first, so one that points out does not
/// count.
pub fn in_workspace(path: &Path) -> Result<PathBuf, String> {
    let paths = Paths::from_env().map_err(|e| e.to_string())?;
    inside(path, paths.workspace())
}

fn inside(path: &Path, root: &Path) -> Result<PathBuf, String> {
    if !path.is_absolute() {
        return Err(format!("{}: the path must be absolute", path.display()));
    }
    let real = path.canonicalize().map_err(|_| format!("no file \"{}\"", path.display()))?;
    let root = root.canonicalize().map_err(|e| format!("{}: {e}", root.display()))?;
    if !real.starts_with(&root) {
        return Err(format!("{} is outside the CraftCrew workspace ({}): only what tasks and sessions made is read", path.display(), root.display()));
    }
    if !real.is_file() {
        return Err(format!("{} is not a file", path.display()));
    }
    Ok(real)
}

/// The files of a task folder, subfolders included, by path; the folders in `skip` at the top
/// (`screenshots`), names that start with a dot and links are left out. At most [`MAX_FILES`]:
/// `true` when there are more.
pub fn files_under(dir: &Path, skip: &[&str]) -> (Vec<PathBuf>, bool) {
    let mut found = Vec::new();
    let mut more = false;
    walk(dir, skip, 0, &mut found, &mut more);
    (found, more)
}

fn walk(dir: &Path, skip: &[&str], depth: usize, found: &mut Vec<PathBuf>, more: &mut bool) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let mut entries: Vec<_> = entries.filter_map(Result::ok).collect();
    entries.sort_by_key(std::fs::DirEntry::file_name);
    for entry in entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        // `file_type` does not follow a link: a linked folder is not walked into.
        let Ok(kind) = entry.file_type() else { continue };
        if name.starts_with('.') || kind.is_symlink() {
            continue;
        }
        if kind.is_dir() {
            if (depth == 0 && skip.contains(&name.as_str())) || depth + 1 >= MAX_DEPTH {
                continue;
            }
            walk(&entry.path(), skip, depth + 1, found, more);
        } else if kind.is_file() {
            if found.len() >= MAX_FILES {
                *more = true;
                return;
            }
            found.push(entry.path());
        }
    }
}

/// The text of a small document, for `get_file`: `None` when it is not text or longer than
/// [`TEXT_BYTES`].
pub fn text_of(path: &Path, bytes: u64) -> Option<String> {
    const TEXT: &[&str] = &["md", "txt", "json", "csv", "tsv", "srt", "vtt", "ass", "html", "htm", "xml", "yaml", "yml", "toml", "svg"];
    let ext = path.extension()?.to_string_lossy().to_ascii_lowercase();
    if !TEXT.contains(&ext.as_str()) || bytes > TEXT_BYTES as u64 {
        return None;
    }
    std::fs::read_to_string(path).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_png(path: &Path, width: u32, height: u32, alpha: bool) {
        // Noise, so the file does not compress to nothing.
        let mut seed = 7_u32;
        let mut next = move || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 24) as u8
        };
        if alpha {
            let img = image::RgbaImage::from_fn(width, height, |_, _| image::Rgba([next(), next(), next(), 128]));
            img.save(path).unwrap();
        } else {
            let img = image::RgbImage::from_fn(width, height, |_, _| image::Rgb([next(), next(), next()]));
            img.save(path).unwrap();
        }
    }

    #[test]
    fn a_picture_is_made_small_enough_to_hand_over() {
        let tmp = tempfile::tempdir().unwrap();
        let big = tmp.path().join("poster.png");
        write_png(&big, 2400, 1600, false);
        assert!(std::fs::metadata(&big).unwrap().len() > 5_000_000, "the file itself is far over the limit");
        let p = picture(&big, 1024, PICTURE_BYTES).unwrap();
        assert_eq!((p.mime, p.original), ("image/jpeg", (2400, 1600)));
        assert!(p.width <= 1024 && p.height <= 1024 && p.data.len() <= PICTURE_BYTES, "{}x{} {}", p.width, p.height, p.data.len());
        // The proportions stay.
        assert!((f64::from(p.width) / f64::from(p.height) - 1.5).abs() < 0.02, "{}x{}", p.width, p.height);
        let back = image::load_from_memory(&p.data).unwrap();
        assert_eq!((back.width(), back.height()), (p.width, p.height));
        // Noise at 1024 px is over the limit as a JPEG: it was made smaller once more.
        assert!(p.width < 1024, "{}", p.width);

        // Transparency stays (a PNG), within the same limit.
        let logo = tmp.path().join("logo.png");
        write_png(&logo, 900, 900, true);
        let p = picture(&logo, 512, PICTURE_BYTES).unwrap();
        assert_eq!(p.mime, "image/png");
        assert!(p.width <= 512 && p.data.len() <= PICTURE_BYTES, "{} {}", p.width, p.data.len());
        assert!(image::load_from_memory(&p.data).unwrap().color().has_alpha());

        // A small picture is not made larger.
        let icon = tmp.path().join("icon.png");
        write_png(&icon, 40, 20, false);
        let p = picture(&icon, 1024, PICTURE_BYTES).unwrap();
        assert_eq!((p.width, p.height), (40, 20));

        // Not a picture: an error that names the file.
        let text = tmp.path().join("notes.png");
        std::fs::write(&text, "not a png").unwrap();
        assert!(picture(&text, 1024, PICTURE_BYTES).unwrap_err().starts_with("notes.png"));
        assert_eq!((px(None), px(Some(10)), px(Some(900)), px(Some(u64::MAX))), (1024, 64, 900, 2048));
    }

    #[test]
    fn a_task_folder_is_listed_with_its_subfolders() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        for file in [
            "b.txt",
            "vectorcraft/v1/logo.svg",
            "vectorcraft/v2/logo.svg",
            "assets/photo.jpg",
            "screenshots/01.png",
            ".craftcrew/state.json",
            "work/.hidden",
        ] {
            let path = dir.join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, "x").unwrap();
        }
        #[cfg(unix)]
        std::os::unix::fs::symlink(dir, dir.join("loop")).unwrap();
        let (files, more) = files_under(dir, &["screenshots"]);
        let names: Vec<String> = files.iter().map(|p| p.strip_prefix(dir).unwrap().to_string_lossy().replace('\\', "/")).collect();
        assert_eq!(names, ["assets/photo.jpg", "b.txt", "vectorcraft/v1/logo.svg", "vectorcraft/v2/logo.svg"]);
        assert!(!more);
        // A folder named `screenshots` deeper down is a folder like any other.
        std::fs::create_dir_all(dir.join("work/screenshots")).unwrap();
        std::fs::write(dir.join("work/screenshots/a.png"), "x").unwrap();
        assert!(files_under(dir, &["screenshots"]).0.iter().any(|p| p.ends_with("work/screenshots/a.png")));

        // Only the workspace is read.
        let inside_file = dir.join("b.txt");
        assert_eq!(inside(&inside_file, dir).unwrap(), inside_file.canonicalize().unwrap());
        let other = tempfile::tempdir().unwrap();
        std::fs::write(other.path().join("secret.txt"), "x").unwrap();
        assert!(inside(&other.path().join("secret.txt"), dir).unwrap_err().contains("outside the CraftCrew workspace"));
        assert!(inside(Path::new("b.txt"), dir).unwrap_err().contains("must be absolute"));
        assert!(inside(&dir.join("nope.txt"), dir).unwrap_err().starts_with("no file \""));
        assert!(inside(&dir.join("assets"), dir).unwrap_err().contains("is not a file"));
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(other.path().join("secret.txt"), dir.join("link.txt")).unwrap();
            assert!(inside(&dir.join("link.txt"), dir).unwrap_err().contains("outside the CraftCrew workspace"));
        }
        assert_eq!(text_of(&inside_file, 1).as_deref(), Some("x"));
        assert_eq!(text_of(&dir.join("assets/photo.jpg"), 1), None);
        assert_eq!(text_of(&inside_file, TEXT_BYTES as u64 + 1), None);
    }
}

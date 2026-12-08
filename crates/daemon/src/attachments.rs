//! Pictures sent with a prompt, so the agent sees what a message is about ("edit this photo")
//! instead of having to open the file with a tool first.
//!
//! - **Which:** the picture files of the message's material (`folders`: a file the user attached,
//!   not the contents of a folder), in the order they were attached: PNG, JPEG and WebP, the
//!   first [`IMAGES_MAX`]. `tasks.enqueue` and `sessions.send` take `images` too (`craftcrew run
//!   --image <FILE>`): files that must be pictures ([`into_material`] refuses the request
//!   otherwise) and then are material like any other attached file.
//! - **How large:** at most [`IMAGE_MAX_SIDE`] pixels on the longer side and
//!   [`IMAGE_MAX_BYTES`]; a larger one is sent as a smaller copy in
//!   `<working folder>/.craftcrew/attachments/` (turned as its EXIF orientation says; JPEG, or PNG
//!   when it has transparency). The user's file is never changed, and the agent is told its
//!   path, not the copy's.
//! - **What is not sent, and said:** a picture of another kind (TIFF, GIF, HEIC, …), a file that
//!   is not the picture its name says, one larger than [`SOURCE_MAX_BYTES`] or
//!   [`SOURCE_MAX_PIXELS`], one that cannot be read, and every picture after the fourth. The
//!   task's stream gets one line naming each with the reason; the file is still material the
//!   agent can open.
//! - **When:** with the message's own prompt. A task that goes on after a limit or a restart was
//!   already sent them, and so was the conversation a continuation (`craftcrew continue`) resumes
//!   with its parent's material.

use std::path::{Path, PathBuf};

use craftcrew_agents::adapter::{IMAGE_MAX_BYTES, IMAGE_MAX_SIDE, IMAGES_MAX, PromptImage, file_name, image_media_type};

/// The largest file looked at as a picture to send.
pub const SOURCE_MAX_BYTES: u64 = 40 * 1024 * 1024;
/// The most pixels of one (a 100-megapixel photo is 300 MB decoded).
pub const SOURCE_MAX_PIXELS: u64 = 100_000_000;
/// Where the smaller copies go, in the working folder's `.craftcrew/`.
pub const DIR: &str = "attachments";
/// What a file is called when it may be a picture: only these are looked at among the material.
const PICTURE_EXTENSIONS: &[&str] = &["png", "jpg", "jpeg", "jpe", "jfif", "webp", "gif", "tif", "tiff", "bmp", "heic", "heif", "avif"];
/// The kinds that are sent.
const SENT_KINDS: &str = "PNG, JPEG or WebP";

/// A picture that can be sent, as its header says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub bytes: u64,
    pub alpha: bool,
}

impl Picture {
    /// It can go as the file it is.
    fn fits(&self) -> bool {
        self.width.max(self.height) <= IMAGE_MAX_SIDE && self.bytes <= IMAGE_MAX_BYTES
    }
}

fn megabytes(bytes: u64) -> String {
    format!("{} MB", bytes.div_ceil(1024 * 1024))
}

/// Whether `path` is a picture that can be sent with a prompt; else why not, for the user
/// (without the file's name).
pub fn check(path: &Path) -> Result<Picture, String> {
    let meta = std::fs::metadata(path).map_err(|e| format!("cannot be read: {e}"))?;
    if !meta.is_file() {
        return Err("is not a file".into());
    }
    let mut start = [0u8; 16];
    let read = std::fs::File::open(path).and_then(|mut f| std::io::Read::read(&mut f, &mut start)).map_err(|e| format!("cannot be read: {e}"))?;
    if image_media_type(start.get(..read).unwrap_or_default()).is_none() {
        return Err(format!("is not a {SENT_KINDS} picture"));
    }
    if meta.len() > SOURCE_MAX_BYTES {
        return Err(format!("is {}; a picture sent with a message may be {} at most", megabytes(meta.len()), megabytes(SOURCE_MAX_BYTES)));
    }
    let info = craftcrew_core::image_info::read(path).map_err(|e| format!("cannot be read as a picture: {e}"))?;
    let pixels = u64::from(info.width) * u64::from(info.height);
    if pixels == 0 {
        return Err("has no pixels".into());
    }
    if pixels > SOURCE_MAX_PIXELS {
        return Err(format!(
            "is {} × {} px; a picture sent with a message may have {} megapixels at most",
            info.width,
            info.height,
            SOURCE_MAX_PIXELS / 1_000_000
        ));
    }
    Ok(Picture { width: info.width, height: info.height, bytes: meta.len(), alpha: info.alpha })
}

/// The files given as `images` with a request, checked and put first in its material (they are
/// the ones meant to be seen; only the first [`IMAGES_MAX`] pictures are): each must be a picture
/// that can be sent, or the request is refused with the reason.
pub fn into_material(images: &[PathBuf], folders: &mut Vec<PathBuf>) -> Result<(), String> {
    let mut first: Vec<PathBuf> = Vec::new();
    for image in images {
        let path = std::fs::canonicalize(image).map_err(|e| format!("{}: {e}", image.display()))?;
        check(&path).map_err(|why| format!("{} {why}, so it cannot be sent as a picture (attach it as material instead)", path.display()))?;
        if !first.contains(&path) {
            first.push(path);
        }
    }
    if first.is_empty() {
        return Ok(());
    }
    let rest: Vec<PathBuf> = folders.drain(..).filter(|f| !first.contains(&std::fs::canonicalize(f).unwrap_or_else(|_| f.clone()))).collect();
    folders.extend(first);
    folders.extend(rest);
    Ok(())
}

/// What a message's material gives to send.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Prepared {
    /// The pictures to send, in the order they were attached.
    pub images: Vec<PromptImage>,
    /// The picture files that are not sent, each as `name (why)`.
    pub skipped: Vec<String>,
}

impl Prepared {
    /// The line for the task's stream; `None` when every picture is sent.
    pub fn notice(&self) -> Option<String> {
        (!self.skipped.is_empty())
            .then(|| format!("Not shown to the agent with this message (it can still open the files): {}", self.skipped.join("; ")))
    }
}

/// The pictures of `material` (the files among it that are named like a picture) made ready to
/// send: as they are, or as smaller copies named `<prefix>-<n>` in `<folder>/.craftcrew/attachments/`.
pub fn prepare(material: &[PathBuf], folder: &Path, prefix: &str) -> Prepared {
    let mut out = Prepared::default();
    let named_like_a_picture =
        |p: &&PathBuf| p.extension().and_then(|e| e.to_str()).is_some_and(|e| PICTURE_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()));
    let mut over = Vec::new();
    for (n, path) in material.iter().filter(|p| p.is_file()).filter(named_like_a_picture).enumerate() {
        let name = file_name(path);
        let picture = match check(path) {
            Ok(picture) => picture,
            Err(why) => {
                out.skipped.push(format!("{name} ({why})"));
                continue;
            }
        };
        if out.images.len() >= IMAGES_MAX {
            over.push(name);
            continue;
        }
        if picture.fits() {
            out.images.push(PromptImage::of(path));
            continue;
        }
        let dir = craftcrew_core::layout::state_dir(folder).join(DIR);
        match smaller(path, &dir, &format!("{prefix}-{}", n + 1)) {
            Ok(file) => out.images.push(PromptImage { file, source: path.clone() }),
            Err(why) => out.skipped.push(format!("{name} (no smaller copy could be made: {why})")),
        }
    }
    if !over.is_empty() {
        out.skipped.push(format!("{} (only the first {IMAGES_MAX} pictures of a message are shown)", over.join(", ")));
    }
    out
}

/// A copy of the picture `path` that fits ([`IMAGE_MAX_SIDE`], [`IMAGE_MAX_BYTES`]), written as
/// `<dir>/<stem>.jpg` (or `.png` when it has transparency and stays small enough); its path.
fn smaller(path: &Path, dir: &Path, stem: &str) -> Result<PathBuf, String> {
    use image::ImageDecoder as _;
    let mut reader = image::ImageReader::open(path).map_err(|e| e.to_string())?.with_guessed_format().map_err(|e| e.to_string())?;
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(1024 * 1024 * 1024);
    reader.limits(limits);
    let mut decoder = reader.into_decoder().map_err(|e| e.to_string())?;
    // A photo held sideways is stored sideways, with a note of how to turn it.
    let orientation = decoder.orientation().unwrap_or(image::metadata::Orientation::NoTransforms);
    let mut picture = image::DynamicImage::from_decoder(decoder).map_err(|e| e.to_string())?;
    picture.apply_orientation(orientation);
    if picture.width().max(picture.height()) > IMAGE_MAX_SIDE {
        picture = picture.resize(IMAGE_MAX_SIDE, IMAGE_MAX_SIDE, image::imageops::FilterType::CatmullRom);
    }
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let write = |file: &Path, bytes: &[u8]| std::fs::write(file, bytes).map(|()| file.to_path_buf()).map_err(|e| format!("{}: {e}", file.display()));
    if picture.color().has_alpha() {
        let mut png = Vec::new();
        picture.write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).map_err(|e| e.to_string())?;
        if png.len() as u64 <= IMAGE_MAX_BYTES {
            return write(&dir.join(format!("{stem}.png")), &png);
        }
    }
    // JPEG has no transparency: what was see-through is white.
    let rgb = if picture.color().has_alpha() {
        let mut white = image::RgbaImage::from_pixel(picture.width(), picture.height(), image::Rgba([255, 255, 255, 255]));
        image::imageops::overlay(&mut white, &picture.to_rgba8(), 0, 0);
        image::DynamicImage::ImageRgba8(white).to_rgb8()
    } else {
        picture.to_rgb8()
    };
    for quality in [88, 75, 60] {
        let mut jpeg = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, quality).encode_image(&rgb).map_err(|e| e.to_string())?;
        if jpeg.len() as u64 <= IMAGE_MAX_BYTES {
            return write(&dir.join(format!("{stem}.jpg")), &jpeg);
        }
    }
    Err(format!("it stays over {} at {IMAGE_MAX_SIDE} px", megabytes(IMAGE_MAX_BYTES)))
}

#[cfg(test)]
mod tests {
    use craftcrew_testkit::media::media_fixture;

    use super::*;

    /// A picture `w` × `h` with a gradient (so it does not compress to nothing), saved as `name`.
    fn picture(dir: &Path, name: &str, w: u32, h: u32, alpha: bool) -> PathBuf {
        let file = dir.join(name);
        if alpha {
            let img = image::RgbaImage::from_fn(w, h, |x, y| {
                image::Rgba([(x % 256) as u8, (y % 256) as u8, ((x + y) % 256) as u8, if x < w / 2 { 0 } else { 255 }])
            });
            img.save(&file).unwrap();
        } else {
            let img = image::RgbImage::from_fn(w, h, |x, y| image::Rgb([(x % 256) as u8, (y % 256) as u8, ((x + y) % 256) as u8]));
            img.save(&file).unwrap();
        }
        file
    }

    #[test]
    fn a_small_picture_goes_as_it_is_and_a_large_one_as_a_smaller_copy() {
        let tmp = tempfile::tempdir().unwrap();
        let (material, folder) = (tmp.path().join("material"), tmp.path().join("work"));
        std::fs::create_dir_all(&material).unwrap();
        let small = material.join("small.png");
        std::fs::copy(media_fixture("image.png"), &small).unwrap();
        let wide = picture(&material, "wide.jpg", 3200, 1200, false);
        let tall = picture(&material, "tall-cutout.png", 900, 2400, true);
        let webp = material.join("logo.webp");
        std::fs::copy(media_fixture("image.webp"), &webp).unwrap();
        // A folder and a text file among the material are not pictures and are not looked at.
        let notes = material.join("notes.md");
        std::fs::write(&notes, "# Notes").unwrap();
        let before = std::fs::read(&wide).unwrap();

        let got = prepare(&[small.clone(), wide.clone(), material.clone(), notes, tall.clone(), webp.clone()], &folder, "t1");
        assert_eq!(got.skipped, Vec::<String>::new());
        assert_eq!(got.notice(), None);
        let copies = folder.join(".craftcrew/attachments");
        assert_eq!(
            got.images,
            [
                PromptImage::of(&small),
                PromptImage { file: copies.join("t1-2.jpg"), source: wide.clone() },
                PromptImage { file: copies.join("t1-3.png"), source: tall.clone() },
                PromptImage::of(&webp),
            ]
        );
        // The copies fit, keep their proportions, and the transparent one is still transparent.
        let wide_copy = check(&got.images[1].file).unwrap();
        assert_eq!((wide_copy.width, wide_copy.height, wide_copy.alpha), (1568, 588, false));
        let tall_copy = check(&got.images[2].file).unwrap();
        assert_eq!((tall_copy.width, tall_copy.height, tall_copy.alpha), (588, 1568, true));
        assert!(got.images.iter().all(|i| check(&i.file).unwrap().fits()));
        assert_eq!(std::fs::read(&wide).unwrap(), before, "the user's file is not changed");
    }

    #[test]
    fn what_is_not_a_picture_or_too_large_is_not_sent_and_said() {
        let tmp = tempfile::tempdir().unwrap();
        let m = tmp.path();
        let mut material = Vec::new();
        for n in 1..=5 {
            let file = m.join(format!("shot-{n}.png"));
            std::fs::copy(media_fixture("image.png"), &file).unwrap();
            material.push(file);
        }
        let fake = m.join("renamed.png");
        std::fs::write(&fake, "this is text").unwrap();
        let gif = m.join("anim.gif");
        std::fs::write(&gif, b"GIF89a\x01\0\x01\0\0\0\0;").unwrap();
        let tiff = m.join("scan.tiff");
        std::fs::write(&tiff, b"II*\0\x08\0\0\0").unwrap();
        // 12000 × 9000 px = 108 megapixels: only its header is read.
        let huge = m.join("huge.png");
        let mut header = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        header.extend(12000u32.to_be_bytes());
        header.extend(9000u32.to_be_bytes());
        header.extend([8, 2, 0, 0, 0, 0, 0, 0, 0]);
        std::fs::write(&huge, header).unwrap();
        material.splice(1..1, [fake, gif, tiff, huge, m.join("gone.jpg")]);

        let got = prepare(&material, &m.join("work"), "t");
        let sent: Vec<String> = got.images.iter().map(|i| file_name(&i.source)).collect();
        assert_eq!(sent, ["shot-1.png", "shot-2.png", "shot-3.png", "shot-4.png"]);
        assert_eq!(
            got.skipped,
            [
                "renamed.png (is not a PNG, JPEG or WebP picture)",
                "anim.gif (is not a PNG, JPEG or WebP picture)",
                "scan.tiff (is not a PNG, JPEG or WebP picture)",
                "huge.png (is 12000 × 9000 px; a picture sent with a message may have 100 megapixels at most)",
                "shot-5.png (only the first 4 pictures of a message are shown)",
            ]
        );
        let notice = got.notice().unwrap();
        assert!(notice.starts_with("Not shown to the agent with this message (it can still open the files): renamed.png (is not a PNG"), "{notice}");
        assert!(!m.join("work/.craftcrew").exists(), "no copy was needed");
    }

    #[test]
    fn a_file_given_as_a_picture_must_be_one() {
        let tmp = tempfile::tempdir().unwrap();
        let photo = tmp.path().join("photo.jpg");
        std::fs::copy(media_fixture("image.jpg"), &photo).unwrap();
        let text = tmp.path().join("brief.txt");
        std::fs::write(&text, "words").unwrap();
        let real = photo.canonicalize().unwrap();
        let notes = tmp.path().canonicalize().unwrap().join("notes");
        let mut folders = vec![notes.clone(), real.clone()];
        // Already material: not twice, and first.
        into_material(&[photo.clone(), photo.clone()], &mut folders).unwrap();
        assert_eq!(folders, [real.clone(), notes]);
        let mut folders = Vec::new();
        into_material(&[photo], &mut folders).unwrap();
        assert_eq!(folders, [real]);
        let refused = into_material(std::slice::from_ref(&text), &mut folders).unwrap_err();
        assert_eq!(
            refused,
            format!(
                "{} is not a PNG, JPEG or WebP picture, so it cannot be sent as a picture (attach it as material instead)",
                text.canonicalize().unwrap().display()
            )
        );
        assert!(into_material(&[tmp.path().join("nowhere.png")], &mut folders).unwrap_err().contains("nowhere.png"));
        assert_eq!(folders.len(), 1);
    }
}

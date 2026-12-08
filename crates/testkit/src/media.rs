//! Media for tests: small real files, and reading what the stand-in `ffmpeg` / `ffprobe` were
//! asked ([`crate::fake_ffmpeg`], [`crate::fake_ffprobe`]).
//!
//! `fixtures/media/` holds one picture in three formats, a tone and a clip of five frames, all
//! made once with ffmpeg (`fixtures/README.md` has the commands) and under 40 KB together:
//!
//! | file         | what it is                                                      |
//! |--------------|-----------------------------------------------------------------|
//! | `image.png`  | 96×64, the `testsrc2` pattern                                   |
//! | `image.jpg`  | the same picture as JPEG                                        |
//! | `image.webp` | the same picture as WebP                                        |
//! | `tone.wav`   | 0.5 s of 440 Hz, mono, 16 kHz, 16-bit PCM                       |
//! | `clip.mp4`   | 1 s: five 96×64 frames (H.264, 5 fps) with the tone (AAC, mono) |
//!
//! `fixtures/media/probe/<file>.json` is what the real `ffprobe -print_format json -show_format
//! -show_streams` says about each (trimmed), which the stand-in `ffprobe` answers with.
//!
//! A fake agent "generates" one of them into its task folder with `FAKE_WRITE_FILES`
//! (`crate::fake_agent_run`): `{"poster.png": "image.png"}`.

use std::path::{Path, PathBuf};

/// Every file in `fixtures/media/`.
pub const MEDIA_FIXTURES: &[&str] = &["image.png", "image.jpg", "image.webp", "tone.wav", "clip.mp4"];
/// Width and height of `image.*` and of the frames of `clip.mp4`.
pub const IMAGE_SIZE: (u32, u32) = (96, 64);
/// How long `clip.mp4` is.
pub const CLIP_SECONDS: f64 = 1.0;
/// The frames of `clip.mp4` (5 a second).
pub const CLIP_FRAMES: u32 = 5;
/// How long `tone.wav` is.
pub const TONE_SECONDS: f64 = 0.5;
/// The sample rate of `tone.wav` and of the sound in `clip.mp4`.
pub const TONE_SAMPLE_RATE: u32 = 16_000;

/// `fixtures/media/`.
pub fn media_fixtures_dir() -> PathBuf {
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/media"))
}

/// `fixtures/media/<name>` (one of [`MEDIA_FIXTURES`]).
pub fn media_fixture(name: &str) -> PathBuf {
    media_fixtures_dir().join(name)
}

/// What a media file is, by its first bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaKind {
    Png,
    Jpeg,
    Webp,
    Wav,
    Mp4,
}

impl MediaKind {
    /// By the first bytes of a file: a test checks that an output is a real file of its kind,
    /// not only that it exists.
    pub fn of_bytes(bytes: &[u8]) -> Option<Self> {
        let riff = |kind: &[u8]| bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(kind);
        if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
            Some(Self::Png)
        } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
            Some(Self::Jpeg)
        } else if riff(b"WEBP") {
            Some(Self::Webp)
        } else if riff(b"WAVE") {
            Some(Self::Wav)
        } else if bytes.get(4..8) == Some(b"ftyp") {
            Some(Self::Mp4)
        } else {
            None
        }
    }

    /// [`Self::of_bytes`] of the file at `path`; `None` also when it cannot be read.
    pub fn of_file(path: &Path) -> Option<Self> {
        std::fs::read(path).ok().and_then(|bytes| Self::of_bytes(&bytes))
    }
}

/// The stand-in `ffmpeg` in `dir` (`dir/ffmpeg`), so a test of media work needs no FFmpeg:
/// [`crate::fake_media::FakeFfmpeg`] as it is. Its output is a fixture of the kind the output's
/// name says, always the whole fixture.
pub fn fake_ffmpeg(dir: &Path) -> Result<PathBuf, crate::TestkitError> {
    crate::fake_media::FakeFfmpeg::default().ffmpeg(dir)
}

/// The stand-in `ffprobe` in `dir` (`dir/ffprobe`): [`crate::fake_media::FakeFfmpeg`] as it is.
/// It answers with the data of the fixture of the file's kind, or with what the test said about
/// the file ([`crate::set_fake_probe`]).
pub fn fake_ffprobe(dir: &Path) -> Result<PathBuf, crate::TestkitError> {
    crate::fake_media::FakeFfmpeg::default().ffprobe(dir)
}

/// The calls a stand-in recorded: one list of arguments for each run, in order; empty when it
/// never ran. `log` is the stand-in's `ffmpeg.calls` / `ffprobe.calls` (or `whisper.log`, which is
/// written the same way), or its `ffmpeg.log` / `ffprobe.log`, for which the `.calls` beside it is
/// read: that `.log` has spaces between the arguments, so a path with a space could not be told
/// from two. (An argument with a tab or a line break in it would still be read as two: the
/// record is one line for each run.)
pub fn media_calls(log: &Path) -> Vec<Vec<String>> {
    let beside = log.with_extension("calls");
    let calls = if log.extension().is_some_and(|e| e == "log") && beside.is_file() { beside } else { log.to_owned() };
    let text = std::fs::read_to_string(calls).unwrap_or_default();
    // A tab ends every argument, so an empty argument stays one and a run without any is empty.
    let arguments = |line: &str| -> Vec<String> { line.strip_suffix('\t').map(|l| l.split('\t').map(str::to_owned).collect()).unwrap_or_default() };
    text.lines().map(arguments).collect()
}

/// The next run of the stand-in in `dir` (`tool`: `ffmpeg` or `ffprobe`) fails: it prints
/// `stderr` and exits with 1. Only that one run; `-version` never fails.
pub fn fail_next(dir: &Path, tool: &str, stderr: &str) -> std::io::Result<()> {
    std::fs::write(dir.join(format!("{tool}.fail")), stderr)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_fixture_is_there_small_and_what_its_name_says() {
        let kinds = [MediaKind::Png, MediaKind::Jpeg, MediaKind::Webp, MediaKind::Wav, MediaKind::Mp4];
        let mut total = 0;
        for (name, kind) in MEDIA_FIXTURES.iter().zip(kinds) {
            let path = media_fixture(name);
            assert_eq!(MediaKind::of_file(&path), Some(kind), "{name}");
            total += std::fs::metadata(&path).unwrap().len();
            assert!(media_fixtures_dir().join("probe").join(format!("{name}.json")).is_file(), "what ffprobe says about {name}");
        }
        for probe in std::fs::read_dir(media_fixtures_dir().join("probe")).unwrap() {
            total += probe.unwrap().metadata().unwrap().len();
        }
        assert!(total < 300 * 1024, "the fixtures stay small: {total} bytes");
        assert_eq!(MediaKind::of_bytes(b"not media"), None);
        assert_eq!(MediaKind::of_file(Path::new("/nonexistent/x.png")), None);
    }

    /// The numbers the constants promise are the ones in the files (read from what the real
    /// `ffprobe` said about them).
    #[test]
    fn the_constants_match_the_files() {
        let probe = |name: &str| -> serde_json::Value {
            serde_json::from_str(&std::fs::read_to_string(media_fixtures_dir().join("probe").join(format!("{name}.json"))).unwrap()).unwrap()
        };
        for name in ["image.png", "image.jpg", "image.webp", "clip.mp4"] {
            let video = &probe(name)["streams"][0];
            assert_eq!((video["width"].as_u64(), video["height"].as_u64()), (Some(u64::from(IMAGE_SIZE.0)), Some(u64::from(IMAGE_SIZE.1))), "{name}");
        }
        let clip = probe("clip.mp4");
        assert_eq!(clip["streams"][0]["nb_frames"], CLIP_FRAMES.to_string());
        assert_eq!(clip["format"]["duration"].as_str().unwrap().parse::<f64>().unwrap(), CLIP_SECONDS);
        assert_eq!(clip["format"]["size"], std::fs::metadata(media_fixture("clip.mp4")).unwrap().len().to_string());
        let tone = probe("tone.wav");
        assert_eq!(tone["streams"][0]["sample_rate"], TONE_SAMPLE_RATE.to_string());
        assert_eq!(tone["format"]["duration"].as_str().unwrap().parse::<f64>().unwrap(), TONE_SECONDS);
    }
}

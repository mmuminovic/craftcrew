//! Stand-ins for FFmpeg's `ffprobe` and `ffmpeg` (shell scripts), as [`crate::fake_curl`] is for
//! `curl`: tests of `media.info` and `media.poster` never need FFmpeg installed and never decode
//! anything.

use std::path::{Path, PathBuf};

use crate::TestkitError;

/// An `ffprobe` in `dir` that appends its arguments to `dir/ffprobe.log` and prints
/// `<file>.probe.json`, where `<file>` is its last argument: what the test says the file holds.
/// Without that file it fails as the real one does on a file that is no media.
pub fn fake_ffprobe(dir: &Path) -> Result<PathBuf, TestkitError> {
    let log = sh_quote(&dir.join("ffprobe.log").to_string_lossy());
    let script = format!(
        "#!/bin/sh\necho \"$*\" >> {log}\nfor last; do :; done\n\
         if [ -f \"$last.probe.json\" ]; then cat \"$last.probe.json\"; \
         else echo \"$last: Invalid data found when processing input\" >&2; exit 1; fi\n"
    );
    write_script(&dir.join("fake-ffprobe"), &script)
}

/// An `ffmpeg` in `dir` that appends its arguments to `dir/ffmpeg.log` and writes
/// `PNG at <the -ss argument>` into its last argument (the output file): no real picture, tests
/// compare the text. While `dir/ffmpeg-fails` exists it fails with "Conversion failed!"; while
/// `dir/no-seek` exists it writes nothing unless `-ss` is `0.000` (a file that cannot be sought).
pub fn fake_ffmpeg(dir: &Path) -> Result<PathBuf, TestkitError> {
    let quoted = |name: &str| sh_quote(&dir.join(name).to_string_lossy());
    let (log, fails, no_seek) = (quoted("ffmpeg.log"), quoted("ffmpeg-fails"), quoted("no-seek"));
    let script = format!(
        "#!/bin/sh\necho \"$*\" >> {log}\nat=''\nprev=''\n\
         for arg; do if [ \"$prev\" = '-ss' ]; then at=\"$arg\"; fi; prev=\"$arg\"; last=\"$arg\"; done\n\
         if [ -f {fails} ]; then echo 'Conversion failed!' >&2; exit 1; fi\n\
         if [ -f {no_seek} ] && [ \"$at\" != '0.000' ]; then exit 0; fi\n\
         printf 'PNG at %s' \"$at\" > \"$last\"\n"
    );
    write_script(&dir.join("fake-ffmpeg"), &script)
}

/// What the stand-in `ffprobe` should say about `file`: written beside it as `<file>.probe.json`.
pub fn set_fake_probe(file: &Path, probe: &serde_json::Value) -> Result<(), TestkitError> {
    let mut name = file.as_os_str().to_owned();
    name.push(".probe.json");
    let path = PathBuf::from(name);
    std::fs::write(&path, probe.to_string()).map_err(|source| TestkitError::Io { path, source })
}

/// `ffprobe`'s answer for a 1920×1080 H.264 video of 12.5125 s at 29.97 fps with stereo AAC.
pub fn probe_video_with_sound() -> serde_json::Value {
    serde_json::json!({
        "streams": [
            {"index": 0, "codec_type": "video", "codec_name": "h264", "width": 1920, "height": 1080,
             "r_frame_rate": "30000/1001", "avg_frame_rate": "30000/1001", "duration": "12.512500",
             "disposition": {"default": 1, "attached_pic": 0}},
            {"index": 1, "codec_type": "audio", "codec_name": "aac", "channels": 2, "sample_rate": "48000",
             "r_frame_rate": "0/0", "avg_frame_rate": "0/0", "duration": "12.500000"}
        ],
        "format": {"format_name": "mov,mp4,m4a,3gp,3g2,mj2", "duration": "12.512500", "size": "999"}
    })
}

/// `ffprobe`'s answer for a mono WAV of 2 s.
pub fn probe_sound() -> serde_json::Value {
    serde_json::json!({
        "streams": [{"index": 0, "codec_type": "audio", "codec_name": "pcm_s16le", "channels": 1, "sample_rate": "44100",
                     "r_frame_rate": "0/0", "avg_frame_rate": "0/0", "duration": "2.000000"}],
        "format": {"format_name": "wav", "duration": "2.000000", "size": "176478"}
    })
}

fn write_script(path: &Path, text: &str) -> Result<PathBuf, TestkitError> {
    let io = |source| TestkitError::Io { path: path.to_owned(), source };
    std::fs::write(path, text).map_err(io)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).map_err(io)?;
    }
    Ok(path.to_owned())
}

/// `'…'` for /bin/sh.
fn sh_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', r"'\''"))
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn the_stand_ins_answer_as_the_tests_say() {
        let tmp = tempfile::tempdir().unwrap();
        let (ffprobe, ffmpeg) = (fake_ffprobe(tmp.path()).unwrap(), fake_ffmpeg(tmp.path()).unwrap());
        let video = tmp.path().join("a b.mp4");
        std::fs::write(&video, "x").unwrap();
        // Nothing said about the file yet: no media.
        let out = std::process::Command::new(&ffprobe).arg("-i").arg(&video).output().unwrap();
        assert!(!out.status.success() && String::from_utf8_lossy(&out.stderr).contains("Invalid data found"));
        set_fake_probe(&video, &probe_sound()).unwrap();
        let out = std::process::Command::new(&ffprobe).args(["-v", "error", "-i"]).arg(&video).output().unwrap();
        assert_eq!(serde_json::from_slice::<serde_json::Value>(&out.stdout).unwrap(), probe_sound());

        let png = tmp.path().join("out.png");
        let run = |at: &str| std::process::Command::new(&ffmpeg).args(["-ss", at, "-i"]).arg(&video).arg(&png).output().unwrap();
        assert!(run("1.500").status.success());
        assert_eq!(std::fs::read_to_string(&png).unwrap(), "PNG at 1.500");
        std::fs::remove_file(&png).unwrap();
        std::fs::write(tmp.path().join("no-seek"), "").unwrap();
        assert!(run("1.500").status.success() && !png.exists());
        assert!(run("0.000").status.success() && png.exists());
        std::fs::write(tmp.path().join("ffmpeg-fails"), "").unwrap();
        let out = run("0.000");
        assert!(!out.status.success() && String::from_utf8_lossy(&out.stderr).contains("Conversion failed!"));
        assert_eq!(std::fs::read_to_string(tmp.path().join("ffmpeg.log")).unwrap().lines().count(), 4);
    }
}

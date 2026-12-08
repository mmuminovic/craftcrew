//! Stand-ins for FFmpeg's `ffprobe` and `ffmpeg` and for whisper.cpp's `whisper-cli` (shell
//! scripts), as [`crate::fake_curl`] is for `curl`: tests of `media.info`, `media.poster` and
//! `transcribe` never need FFmpeg or a speech model installed and never decode anything.

use std::path::{Path, PathBuf};

use crate::TestkitError;

/// What the dependency registry asks an FFmpeg program before it uses it (`-version`, `-filters`,
/// `-encoders`), answered as a full build of FFmpeg 9.1 does and not written to the log.
fn registry_answers(program: &str) -> String {
    format!(
        "for a in \"$@\"; do\n  case \"$a\" in\n    -version) echo '{program} version 9.1-craftcrew-fake Copyright (c) the FFmpeg developers'; exit 0;;\n    \
         -filters) cat <<'LISTING'\n{}LISTING\n    exit 0;;\n    -encoders) cat <<'LISTING'\n{}LISTING\n    exit 0;;\n  esac\ndone\n",
        crate::fake_deps::filters_listing(crate::fake_deps::FfmpegBuild::Full),
        crate::fake_deps::ENCODERS_LISTING
    )
}

/// An `ffprobe` in `dir` that appends its arguments to `dir/ffprobe.log` and prints
/// `<file>.probe.json`, where `<file>` is its last argument: what the test says the file holds.
/// Without that file it fails as the real one does on a file that is no media. It answers the
/// dependency registry's questions as a full build does (not logged).
pub fn fake_ffprobe(dir: &Path) -> Result<PathBuf, TestkitError> {
    let log = sh_quote(&dir.join("ffprobe.log").to_string_lossy());
    let script = format!(
        "#!/bin/sh\n{}echo \"$*\" >> {log}\nfor last; do :; done\n\
         if [ -f \"$last.probe.json\" ]; then cat \"$last.probe.json\"; \
         else echo \"$last: Invalid data found when processing input\" >&2; exit 1; fi\n",
        registry_answers("ffprobe")
    );
    write_script(&dir.join("fake-ffprobe"), &script)
}

/// An `ffmpeg` in `dir` that appends its arguments to `dir/ffmpeg.log` and writes
/// `PNG at <the -ss argument>` into its last argument (the output file): no real picture, tests
/// compare the text. An output that ends in `.wav` gets the testkit's half second of 16 kHz mono
/// sound instead (`fixtures/media/tone.wav`). While `dir/ffmpeg-fails` exists it fails with
/// "Conversion failed!"; while `dir/no-seek` exists it writes nothing unless `-ss` is `0.000` (a
/// file that cannot be sought). It answers the dependency registry's questions as a full build
/// does (not logged).
pub fn fake_ffmpeg(dir: &Path) -> Result<PathBuf, TestkitError> {
    let quoted = |name: &str| sh_quote(&dir.join(name).to_string_lossy());
    let (log, fails, no_seek) = (quoted("ffmpeg.log"), quoted("ffmpeg-fails"), quoted("no-seek"));
    let tone = sh_quote(&crate::media::media_fixture("tone.wav").to_string_lossy());
    let script = format!(
        "#!/bin/sh\n{}echo \"$*\" >> {log}\nat=''\nprev=''\n\
         for arg; do if [ \"$prev\" = '-ss' ]; then at=\"$arg\"; fi; prev=\"$arg\"; last=\"$arg\"; done\n\
         if [ -f {fails} ]; then echo 'Conversion failed!' >&2; exit 1; fi\n\
         if [ -f {no_seek} ] && [ \"$at\" != '0.000' ]; then exit 0; fi\n\
         case \"$last\" in *.wav) /bin/cp -f {tone} \"$last\"; exit $? ;; esac\n\
         printf 'PNG at %s' \"$at\" > \"$last\"\n",
        registry_answers("ffmpeg")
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

/// A `whisper-cli` in `dir` (`dir/whisper-cli`), so a test of `transcribe` needs no speech model:
///
/// - every run appends its arguments to `dir/whisper.log`, one line for each run, a tab after
///   each argument ([`crate::media::media_calls`] reads it);
/// - `--help` answers as the real one starts its help;
/// - it prints progress lines on stderr as the real one does with `-pp`, and writes
///   `dir/whisper.json` ([`set_fake_transcript`]; without it: nothing was said) as
///   `<the -of argument>.json`;
/// - `dir/whisper.fail` makes every run fail with that text; `dir/whisper.sleep` holds how many
///   seconds a run takes before it writes.
pub fn fake_whisper(dir: &Path) -> Result<PathBuf, TestkitError> {
    let quoted = sh_quote(&dir.to_string_lossy());
    let script = format!(
        r#"#!/bin/sh
# Stand-in whisper-cli (craftcrew-testkit): records its arguments, writes the transcript the test set.
dir={quoted}
{{ for a in "$@"; do printf '%s\t' "$a"; done; printf '\n'; }} >> "$dir/whisper.log"
case "$1" in -h|--help) echo "usage: whisper-cli [options] file0 file1 ..."; exit 0 ;; esac
if [ -f "$dir/whisper.fail" ]; then cat "$dir/whisper.fail" >&2; echo >&2; exit 1; fi
out=''; prev=''
for a in "$@"; do if [ "$prev" = '-of' ]; then out="$a"; fi; prev="$a"; done
echo 'whisper_print_progress_callback: progress =  40%' >&2
if [ -f "$dir/whisper.sleep" ]; then sleep "$(cat "$dir/whisper.sleep")"; fi
echo 'whisper_print_progress_callback: progress = 100%' >&2
if [ -z "$out" ]; then echo 'error: no output file was named (-of)' >&2; exit 1; fi
if [ -f "$dir/whisper.json" ]; then cat "$dir/whisper.json" > "$out.json"
else printf '{{"result":{{"language":"en"}},"transcription":[]}}' > "$out.json"; fi
exit 0
"#
    );
    write_script(&dir.join("whisper-cli"), &script)
}

/// What the stand-in `whisper-cli` in `dir` hears from now on.
pub fn set_fake_transcript(dir: &Path, transcript: &serde_json::Value) -> Result<(), TestkitError> {
    let path = dir.join("whisper.json");
    std::fs::write(&path, transcript.to_string()).map_err(|source| TestkitError::Io { path, source })
}

/// What `whisper-cli -ml 1 -sow -oj` writes for speech in `language`: one entry for each of
/// `words` (`(text, from, to)` in milliseconds), the text with the space whisper.cpp puts before it.
pub fn whisper_transcript(language: &str, words: &[(&str, u64, u64)]) -> serde_json::Value {
    let stamp = |ms: u64| format!("{:02}:{:02}:{:02},{:03}", ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60, ms % 1000);
    let transcription: Vec<serde_json::Value> = words
        .iter()
        .map(|(text, from, to)| {
            serde_json::json!({"timestamps": {"from": stamp(*from), "to": stamp(*to)}, "offsets": {"from": from, "to": to}, "text": format!(" {text}")})
        })
        .collect();
    serde_json::json!({
        "systeminfo": "WHISPER : COREML = 0 | MTL : EMBED_LIBRARY = 1 | CPU : NEON = 1 |",
        "model": {"type": "base", "multilingual": true},
        "params": {"model": "ggml-base.bin", "language": language, "translate": false},
        "result": {"language": language},
        "transcription": transcription,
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
    fn the_stand_in_whisper_writes_what_the_test_set() {
        let tmp = tempfile::tempdir().unwrap();
        let whisper = fake_whisper(tmp.path()).unwrap();
        let out = tmp.path().join("out");
        let run = || std::process::Command::new(&whisper).args(["-m", "model.bin", "-f", "a b.wav", "-of"]).arg(&out).arg("-pp").output().unwrap();
        let ran = run();
        assert!(ran.status.success());
        assert!(String::from_utf8_lossy(&ran.stderr).contains("progress = 100%"));
        let nothing: serde_json::Value = serde_json::from_slice(&std::fs::read(tmp.path().join("out.json")).unwrap()).unwrap();
        assert_eq!(nothing["transcription"], serde_json::json!([]));

        let said = whisper_transcript("bs", &[("Dobar", 100, 400), ("dan.", 450, 800)]);
        set_fake_transcript(tmp.path(), &said).unwrap();
        assert!(run().status.success());
        let heard: serde_json::Value = serde_json::from_slice(&std::fs::read(tmp.path().join("out.json")).unwrap()).unwrap();
        assert_eq!(heard, said);
        assert_eq!(heard["transcription"][1]["text"], " dan.");
        assert_eq!(heard["transcription"][1]["timestamps"]["to"], "00:00:00,800");
        let calls = crate::media::media_calls(&tmp.path().join("whisper.log"));
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0][..4], ["-m", "model.bin", "-f", "a b.wav"]);

        std::fs::write(tmp.path().join("whisper.fail"), "whisper_init_from_file: failed to load model").unwrap();
        let failed = run();
        assert!(!failed.status.success() && String::from_utf8_lossy(&failed.stderr).contains("failed to load model"));
        let help = std::process::Command::new(&whisper).arg("--help").output().unwrap();
        assert!(String::from_utf8_lossy(&help.stdout).starts_with("usage: whisper-cli"));
    }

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
        std::fs::remove_file(tmp.path().join("ffmpeg-fails")).unwrap();
        std::fs::remove_file(tmp.path().join("no-seek")).unwrap();

        // Sound for a `.wav`, and the registry's questions answered without a line in the log.
        let wav = tmp.path().join("a b.wav");
        assert!(std::process::Command::new(&ffmpeg).args(["-y", "-i"]).arg(&video).arg(&wav).status().unwrap().success());
        assert_eq!(std::fs::read(&wav).unwrap(), std::fs::read(crate::media::media_fixture("tone.wav")).unwrap());
        let lines = std::fs::read_to_string(tmp.path().join("ffmpeg.log")).unwrap().lines().count();
        for (program, name) in [(&ffmpeg, "ffmpeg"), (&ffprobe, "ffprobe")] {
            let said =
                |flag: &str| String::from_utf8(std::process::Command::new(program).args(["-hide_banner", flag]).output().unwrap().stdout).unwrap();
            assert!(said("-version").starts_with(&format!("{name} version 9.1")), "{}", said("-version"));
            assert!(said("-filters").contains(" drawtext ") && said("-encoders").contains(" libx264 "));
        }
        assert_eq!(std::fs::read_to_string(tmp.path().join("ffmpeg.log")).unwrap().lines().count(), lines);
    }
}

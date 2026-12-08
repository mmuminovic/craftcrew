//! The stand-in for FFmpeg's `ffmpeg` and `ffprobe`, and the one for whisper.cpp's `whisper-cli`
//! ([`fake_whisper`]), as shell scripts, as [`crate::fake_curl`] is for `curl`: no test needs
//! FFmpeg or a speech model installed, and none decodes anything.
//!
//! There is one: [`FakeFfmpeg`]. What the tests of the different areas need from it are settings
//! of it, and the older entry points are that one with a setting each:
//!
//! - [`crate::fake_ffmpeg`] / [`crate::fake_ffprobe`]: as it is (its output is a fixture of the
//!   kind the output's name says, see [`crate::media`]);
//! - [`fake_ffmpeg`] / [`fake_ffprobe`] here, for `media.info` and `media.poster`: the output is
//!   the text `PNG at <the -ss argument>` ([`Output::SeekMarker`]), so a test sees which moment
//!   was asked for;
//! - [`crate::fake_deps::fake_ffmpeg`]: a version and a build of the test's own, for the checks
//!   of what is installed.
//!
//! What both programs do, in this order:
//!
//! 1. `-version`, `-filters` and `-encoders`, anywhere among the arguments, are answered as the
//!    build says ([`FakeFfmpeg::version`], [`FakeFfmpeg::build`]) and nothing else happens. These
//!    are the questions of the dependency registry before it uses a program; they are not
//!    recorded, so a test that counts runs counts only its own.
//! 2. Every other run is recorded beside the program: its arguments as one line in `ffmpeg.log` /
//!    `ffprobe.log` (with spaces between them, as every stand-in of the kit does), and again in
//!    `ffmpeg.calls` / `ffprobe.calls` with a tab after each argument, which
//!    [`crate::media::media_calls`] reads (a path with a space stays one argument).
//! 3. `ffmpeg.fail` / `ffprobe.fail` ([`crate::media::fail_next`]) makes this one run fail with
//!    that text; while `ffmpeg-fails` exists every run of `ffmpeg` fails with "Conversion failed!".
//!
//! Then `ffmpeg` takes its last argument as the output. As the real one, it fails (exit 1) when an
//! input after `-i` is not there, when the output's folder is not there, and when the output
//! exists and `-y` was not given; an output of `-` or an option writes nothing. While `no-seek`
//! exists it writes nothing unless `-ss` is `0.000` (a file that cannot be sought). Otherwise
//! the output is what [`Output`] says. It does not look at filters, codecs or times.
//!
//! And `ffprobe` takes its last argument as the file asked about, and answers with the first of:
//! `ffprobe.out` beside the program (an answer of the test's own, for any file; it stays);
//! `<file>.probe.json` ([`set_fake_probe`]: what the test says this file holds); for a file that
//! is there, what the real `ffprobe -print_format json -show_format -show_streams` says about
//! the fixture of the kind its name says (`fixtures/media/probe/`), with the file's own path as
//! `format.filename`. A file that is not there, or of no known kind, fails as with the real one.

use std::path::{Path, PathBuf};

use crate::TestkitError;
pub use crate::fake_deps::FfmpegBuild;

/// What the stand-in `ffmpeg` writes to its output.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Output {
    /// A fixture of the kind the output's name says (`.png`, `.jpg` / `.jpeg`, `.webp`: the
    /// picture; `.wav`: the tone; `.mp4` / `.mov` / `.m4v`: the clip, see [`crate::media`]); a
    /// name of another kind gets an empty file.
    #[default]
    Fixture,
    /// The text `PNG at <the -ss argument>`: no real picture, a test compares the text to see
    /// which moment was asked for. An output that ends in `.wav` gets the kit's tone
    /// (`fixtures/media/tone.wav`), as sound taken out of a video for `transcribe`.
    SeekMarker,
}

/// The stand-in for FFmpeg: see the module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FakeFfmpeg {
    /// What `-version` says (`ffmpeg version <this> Copyright …`).
    pub version: String,
    /// Which filters `-filters` lists.
    pub build: FfmpegBuild,
    /// What `ffmpeg` writes.
    pub output: Output,
}

impl Default for FakeFfmpeg {
    fn default() -> Self {
        Self { version: "9.1-craftcrew-fake".to_owned(), build: FfmpegBuild::Full, output: Output::Fixture }
    }
}

impl FakeFfmpeg {
    /// The lines both programs start with: the answers about the build itself, then the two
    /// records of the run.
    fn start(&self, program: &str) -> String {
        format!(
            r#"#!/bin/sh
# Stand-in {program} (craftcrew-testkit, fake_media::FakeFfmpeg): records its arguments; nothing is decoded.
dir=$(dirname "$0")
fixtures={fixtures}
for a in "$@"; do
  case "$a" in
    -version|--version) echo {version}; echo 'built with a shell script'; exit 0 ;;
    -filters) cat <<'LISTING'
{filters}LISTING
      exit 0 ;;
    -encoders) cat <<'LISTING'
{encoders}LISTING
      exit 0 ;;
  esac
done
echo "$*" >> "$dir/{program}.log"
{{ for a in "$@"; do printf '%s\t' "$a"; done; printf '\n'; }} >> "$dir/{program}.calls"
if [ -f "$dir/{program}.fail" ]; then cat "$dir/{program}.fail" >&2; echo >&2; rm -f "$dir/{program}.fail"; exit 1; fi
"#,
            fixtures = sh_quote(&crate::media::media_fixtures_dir().to_string_lossy()),
            version = sh_quote(&format!("{program} version {} Copyright (c) 2000-2026 the FFmpeg developers", self.version)),
            filters = crate::fake_deps::filters_listing(self.build),
            encoders = crate::fake_deps::ENCODERS_LISTING,
        )
    }

    /// `dir/ffmpeg` (the folder is made); its path.
    pub fn ffmpeg(&self, dir: &Path) -> Result<PathBuf, TestkitError> {
        self.ffmpeg_named(dir, "ffmpeg")
    }

    /// [`FakeFfmpeg::ffmpeg`] as `dir/name`; its records are still `ffmpeg.log` and `ffmpeg.calls`.
    pub fn ffmpeg_named(&self, dir: &Path, name: &str) -> Result<PathBuf, TestkitError> {
        let write = match self.output {
            Output::SeekMarker => {
                r#"case "$out" in *.wav) /bin/cp -f "$fixtures/tone.wav" "$out"; exit $? ;; esac
( printf 'PNG at %s' "$at" > "$out" ) 2>/dev/null || { echo "Error opening output file $out: No such file or directory" >&2; exit 1; }
exit 0
"#
            }
            Output::Fixture => {
                r#"case "$out" in
  *.png) src=image.png ;;
  *.jpg|*.jpeg) src=image.jpg ;;
  *.webp) src=image.webp ;;
  *.wav) src=tone.wav ;;
  *.mp4|*.mov|*.m4v) src=clip.mp4 ;;
  *) src="" ;;
esac
if [ -z "$src" ]; then
  ( : > "$out" ) 2>/dev/null || { echo "Error opening output file $out: No such file or directory" >&2; exit 1; }
  exit 0
fi
/bin/cp -f "$fixtures/$src" "$out" 2>/dev/null || { echo "Error opening output file $out: No such file or directory" >&2; exit 1; }
exit 0
"#
            }
        };
        let script = format!(
            r#"{start}if [ -f "$dir/ffmpeg-fails" ]; then echo 'Conversion failed!' >&2; exit 1; fi
out=""; yes=0; prev=""; lavfi=0; at=""
for a in "$@"; do [ "$a" = "lavfi" ] && lavfi=1; done
for a in "$@"; do
  [ "$a" = "-y" ] && yes=1
  [ "$prev" = "-ss" ] && at="$a"
  if [ "$prev" = "-i" ] && [ "$lavfi" -eq 0 ] && [ ! -e "$a" ]; then
    echo "Error opening input file $a: No such file or directory" >&2; exit 1
  fi
  prev="$a"; out="$a"
done
case "$out" in -*|"") exit 0 ;; esac
if [ -e "$out" ] && [ "$yes" -eq 0 ]; then echo "File '$out' already exists. Exiting." >&2; exit 1; fi
if [ -f "$dir/no-seek" ] && [ "$at" != '0.000' ]; then exit 0; fi
{write}"#,
            start = self.start("ffmpeg"),
        );
        write_script(dir, name, &script)
    }

    /// `dir/ffprobe` (the folder is made); its path.
    pub fn ffprobe(&self, dir: &Path) -> Result<PathBuf, TestkitError> {
        self.ffprobe_named(dir, "ffprobe")
    }

    /// [`FakeFfmpeg::ffprobe`] as `dir/name`; its records are still `ffprobe.log` and `ffprobe.calls`.
    pub fn ffprobe_named(&self, dir: &Path, name: &str) -> Result<PathBuf, TestkitError> {
        let script = format!(
            r#"{start}if [ -f "$dir/ffprobe.out" ]; then cat "$dir/ffprobe.out"; exit 0; fi
in=""
for a in "$@"; do in="$a"; done
if [ -f "$in.probe.json" ]; then cat "$in.probe.json"; exit 0; fi
if [ ! -e "$in" ]; then echo "$in: No such file or directory" >&2; exit 1; fi
case "$in" in
  *.png) src=image.png ;;
  *.jpg|*.jpeg) src=image.jpg ;;
  *.webp) src=image.webp ;;
  *.wav) src=tone.wav ;;
  *.mp4|*.mov|*.m4v) src=clip.mp4 ;;
  *) echo "$in: Invalid data found when processing input" >&2; exit 1 ;;
esac
while IFS= read -r line; do
  case "$line" in
    *@FILE@*) printf '%s%s%s\n' "${{line%%@FILE@*}}" "$in" "${{line#*@FILE@}}" ;;
    *) printf '%s\n' "$line" ;;
  esac
done < "$fixtures/probe/$src.json"
exit 0
"#,
            start = self.start("ffprobe"),
        );
        write_script(dir, name, &script)
    }
}

/// The stand-in `ffprobe` in `dir` for `media.info` (`dir/fake-ffprobe`): [`FakeFfmpeg`] as it
/// is. A test says what a file holds with [`set_fake_probe`].
pub fn fake_ffprobe(dir: &Path) -> Result<PathBuf, TestkitError> {
    FakeFfmpeg::default().ffprobe_named(dir, "fake-ffprobe")
}

/// The stand-in `ffmpeg` in `dir` for `media.poster` (`dir/fake-ffmpeg`): [`FakeFfmpeg`] that writes
/// `PNG at <the -ss argument>` into its output, or the kit's tone into one that ends in `.wav`
/// ([`Output::SeekMarker`]). While `dir/ffmpeg-fails` exists it fails with "Conversion failed!";
/// while `dir/no-seek` exists it writes nothing unless `-ss` is `0.000`.
pub fn fake_ffmpeg(dir: &Path) -> Result<PathBuf, TestkitError> {
    FakeFfmpeg { output: Output::SeekMarker, ..FakeFfmpeg::default() }.ffmpeg_named(dir, "fake-ffmpeg")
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
    write_script(dir, "whisper-cli", &script)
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

fn write_script(dir: &Path, name: &str, text: &str) -> Result<PathBuf, TestkitError> {
    let path = dir.join(name);
    let io = |source| TestkitError::Io { path: path.clone(), source };
    std::fs::create_dir_all(dir).map_err(io)?;
    std::fs::write(&path, text).map_err(io)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).map_err(io)?;
    }
    Ok(path)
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
        // Nothing said about a file whose name says nothing either: no media.
        let notes = tmp.path().join("notes.txt");
        std::fs::write(&notes, "x").unwrap();
        let out = std::process::Command::new(&ffprobe).arg("-i").arg(&notes).output().unwrap();
        assert!(!out.status.success() && String::from_utf8_lossy(&out.stderr).contains("Invalid data found"));
        // Nothing said about a video: the data of the kit's clip, with this file's path.
        let out = std::process::Command::new(&ffprobe).arg("-i").arg(&video).output().unwrap();
        let said = serde_json::from_slice::<serde_json::Value>(&out.stdout).unwrap();
        assert_eq!((said["format"]["filename"].as_str(), said["streams"][0]["codec_name"].as_str()), (video.to_str(), Some("h264")));
        // What the test says about the file comes first.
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
        // The same runs, argument by argument: the path with a space is one.
        let calls = crate::media::media_calls(&tmp.path().join("ffmpeg.log"));
        assert_eq!(calls.len(), 4);
        assert_eq!(calls[0], ["-ss", "1.500", "-i", video.to_str().unwrap(), png.to_str().unwrap()]);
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

    /// One stand-in: a version and a build of the test's own, and every answer of the plain one.
    #[test]
    fn one_stand_in_with_a_version_and_a_build() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("opt/ffmpeg/bin");
        let ffmpeg = crate::fake_deps::fake_ffmpeg(&dir, "9.1", FfmpegBuild::Plain).unwrap();
        let ffprobe = dir.join("ffprobe");
        assert_eq!(ffmpeg, dir.join("ffmpeg"));
        let said = |program: &Path, args: &[&str]| {
            let out = std::process::Command::new(program).args(args).output().unwrap();
            assert!(out.status.success(), "{args:?}: {out:?}");
            String::from_utf8(out.stdout).unwrap()
        };
        assert!(said(&ffmpeg, &["-version"]).starts_with("ffmpeg version 9.1 Copyright"));
        assert!(said(&ffprobe, &["-hide_banner", "-version"]).starts_with("ffprobe version 9.1 Copyright"));
        let filters = said(&ffmpeg, &["-hide_banner", "-filters"]);
        assert!(filters.contains(" loudnorm ") && !filters.contains(" drawtext "), "{filters}");
        assert!(said(&ffmpeg, &["-encoders"]).contains("libx264"));
        // And it works as the plain one: a fixture as its output, its data from ffprobe.
        let clip = tmp.path().join("clip.mp4");
        said(&ffmpeg, &["-f", "lavfi", "-i", "testsrc2", clip.to_str().unwrap()]);
        assert_eq!(crate::media::MediaKind::of_file(&clip), Some(crate::media::MediaKind::Mp4));
        let data: serde_json::Value = serde_json::from_str(&said(&ffprobe, &["-print_format", "json", clip.to_str().unwrap()])).unwrap();
        assert_eq!(data["format"]["filename"].as_str(), clip.to_str());
        // Copied elsewhere (as the stand-in installer does), it records beside itself.
        let keg = tmp.path().join("keg");
        std::fs::create_dir_all(&keg).unwrap();
        std::fs::copy(&ffmpeg, keg.join("ffmpeg")).unwrap();
        said(&keg.join("ffmpeg"), &["-y", "-f", "lavfi", "-i", "testsrc2", clip.to_str().unwrap()]);
        assert_eq!(std::fs::read_to_string(keg.join("ffmpeg.log")).unwrap().lines().count(), 1);
        // The registry's questions are in neither record: one run of the first copy.
        assert_eq!(crate::media::media_calls(&dir.join("ffmpeg.calls")).len(), 1);
    }
}

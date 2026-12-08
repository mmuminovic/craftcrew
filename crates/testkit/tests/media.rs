//! The media stand-ins used the way a test of media work uses them: a clip "trimmed" through the
//! stand-in `ffmpeg`, a file asked about through the stand-in `ffprobe`. No ffmpeg is installed
//! or run. A sample to copy: in a `Sandbox` of the CLI tests the two programs are already there,
//! as `CRAFTCREW_FFMPEG` and `CRAFTCREW_FFPROBE`.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::Path;
use std::process::{Command, Output};

use craftcrew_testkit::media::{CLIP_FRAMES, IMAGE_SIZE, MediaKind, TONE_SAMPLE_RATE, fail_next, media_calls, media_fixture};
use craftcrew_testkit::{fake_ffmpeg, fake_ffprobe};
use serde_json::Value;

fn run(program: &Path, args: &[&str]) -> Output {
    Command::new(program).args(args).output().unwrap()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn strings(args: &[&str]) -> Vec<String> {
    args.iter().map(|a| (*a).to_owned()).collect()
}

#[test]
fn a_clip_is_trimmed_through_the_stand_in_ffmpeg() {
    let dir = tempfile::tempdir().unwrap();
    let ffmpeg = fake_ffmpeg(dir.path()).unwrap();
    let source = media_fixture("clip.mp4");
    let trimmed = dir.path().join("out dir").join("trimmed.mp4");
    std::fs::create_dir(trimmed.parent().unwrap()).unwrap();
    let (source_s, trimmed_s) = (source.to_str().unwrap(), trimmed.to_str().unwrap());

    // What code that trims a clip runs.
    let args = ["-y", "-ss", "0.2", "-t", "0.5", "-i", source_s, "-c", "copy", trimmed_s];
    let out = run(&ffmpeg, &args);
    assert!(out.status.success(), "{}", stderr(&out));
    // The arguments, exactly (a path with a space stays one argument), and a real MP4 as the output.
    assert_eq!(media_calls(&dir.path().join("ffmpeg.log")), [strings(&args)]);
    assert_eq!(MediaKind::of_file(&trimmed), Some(MediaKind::Mp4));
    assert_eq!(std::fs::read(&trimmed).unwrap(), std::fs::read(&source).unwrap(), "the stand-in does not cut: the whole fixture");

    // As the real one: no `-y`, no overwriting.
    let out = run(&ffmpeg, &["-i", source_s, trimmed_s]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("already exists"), "{}", stderr(&out));
    // An input that is not there; a folder that is not there.
    let out = run(&ffmpeg, &["-y", "-i", "/nonexistent/in.mp4", trimmed_s]);
    assert!(out.status.code() == Some(1) && stderr(&out).contains("/nonexistent/in.mp4: No such file or directory"), "{}", stderr(&out));
    let out = run(&ffmpeg, &["-y", "-i", source_s, "/nonexistent/folder/out.mp4"]);
    assert!(out.status.code() == Some(1) && stderr(&out).contains("/nonexistent/folder/out.mp4"), "{}", stderr(&out));

    // A failure the test scripts: the next run only.
    fail_next(dir.path(), "ffmpeg", "Conversion failed!").unwrap();
    let out = run(&ffmpeg, &["-y", "-i", source_s, trimmed_s]);
    assert_eq!((out.status.code(), stderr(&out).trim()), (Some(1), "Conversion failed!"));
    assert!(run(&ffmpeg, &["-y", "-i", source_s, trimmed_s]).status.success(), "and the one after it works again");
    assert_eq!(media_calls(&dir.path().join("ffmpeg.log")).len(), 6, "every run is recorded, the failed ones too");
    // An empty argument stays an argument.
    assert!(run(&ffmpeg, &["-metadata", "", "-f", "null", "-"]).status.success());
    assert_eq!(media_calls(&dir.path().join("ffmpeg.log")).last().unwrap(), &strings(&["-metadata", "", "-f", "null", "-"]));

    let out = run(&ffmpeg, &["-version"]);
    assert!(out.status.success() && String::from_utf8_lossy(&out.stdout).starts_with("ffmpeg version "));
}

#[test]
fn the_output_is_a_fixture_of_the_kind_its_name_says() {
    let dir = tempfile::tempdir().unwrap();
    let ffmpeg = fake_ffmpeg(dir.path()).unwrap();
    let clip = media_fixture("clip.mp4");
    let kinds = [
        ("poster.png", MediaKind::Png),
        ("poster.jpg", MediaKind::Jpeg),
        ("poster.jpeg", MediaKind::Jpeg),
        ("poster.webp", MediaKind::Webp),
        ("sound.wav", MediaKind::Wav),
        ("clip.mov", MediaKind::Mp4),
    ];
    for (name, kind) in kinds {
        let out = dir.path().join(name);
        assert!(run(&ffmpeg, &["-i", clip.to_str().unwrap(), "-frames:v", "1", out.to_str().unwrap()]).status.success(), "{name}");
        assert_eq!(MediaKind::of_file(&out), Some(kind), "{name}");
    }
    // A kind without a fixture is an empty file; no output file at all is fine too.
    let subtitles = dir.path().join("captions.srt");
    assert!(run(&ffmpeg, &["-i", clip.to_str().unwrap(), subtitles.to_str().unwrap()]).status.success());
    assert_eq!(std::fs::read(&subtitles).unwrap(), b"");
    assert!(run(&ffmpeg, &["-i", clip.to_str().unwrap(), "-f", "null", "-"]).status.success());
    // A generated input (`-f lavfi -i testsrc2`) is not looked for on disk.
    let made = dir.path().join("made.mp4");
    assert!(run(&ffmpeg, &["-f", "lavfi", "-i", "testsrc2=size=96x64", "-t", "1", made.to_str().unwrap()]).status.success());
    assert_eq!(MediaKind::of_file(&made), Some(MediaKind::Mp4));
}

#[test]
fn the_stand_in_ffprobe_answers_with_the_fixture_s_data() {
    let dir = tempfile::tempdir().unwrap();
    let ffprobe = fake_ffprobe(dir.path()).unwrap();
    let clip = dir.path().join("my clip.mp4");
    std::fs::copy(media_fixture("clip.mp4"), &clip).unwrap();
    let args = ["-v", "error", "-print_format", "json", "-show_format", "-show_streams", clip.to_str().unwrap()];
    let out = run(&ffprobe, &args);
    assert!(out.status.success(), "{}", stderr(&out));
    let said: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(said["format"]["filename"], clip.to_str().unwrap(), "the file that was asked about");
    assert_eq!(said["format"]["duration"], "1.000000");
    let video = &said["streams"][0];
    assert_eq!((video["codec_name"].as_str(), video["width"].as_u64(), video["height"].as_u64()), (Some("h264"), Some(96), Some(64)));
    assert_eq!((u64::from(IMAGE_SIZE.0), u64::from(IMAGE_SIZE.1)), (96, 64));
    assert_eq!(video["nb_frames"], CLIP_FRAMES.to_string());
    assert_eq!(said["streams"][1]["codec_type"], "audio");
    assert_eq!(media_calls(&dir.path().join("ffprobe.log")), [strings(&args)]);

    // The tone, by its name.
    let tone = dir.path().join("voice.wav");
    std::fs::copy(media_fixture("tone.wav"), &tone).unwrap();
    let said: Value = serde_json::from_slice(&run(&ffprobe, &[tone.to_str().unwrap()]).stdout).unwrap();
    assert_eq!(said["streams"][0]["sample_rate"], TONE_SAMPLE_RATE.to_string());

    // A file that is not there, and one that is no media.
    let out = run(&ffprobe, &["/nonexistent/x.mp4"]);
    assert!(out.status.code() == Some(1) && stderr(&out).contains("/nonexistent/x.mp4: No such file or directory"), "{}", stderr(&out));
    let notes = dir.path().join("notes.txt");
    std::fs::write(&notes, "text").unwrap();
    let out = run(&ffprobe, &[notes.to_str().unwrap()]);
    assert!(out.status.code() == Some(1) && stderr(&out).contains("Invalid data found"), "{}", stderr(&out));

    // An answer of the test's own (another format, another file), and a scripted failure.
    std::fs::write(dir.path().join("ffprobe.out"), "12.5\n").unwrap();
    assert_eq!(run(&ffprobe, &["-show_entries", "format=duration", "-of", "csv=p=0", clip.to_str().unwrap()]).stdout, b"12.5\n");
    fail_next(dir.path(), "ffprobe", "moov atom not found").unwrap();
    let out = run(&ffprobe, &[clip.to_str().unwrap()]);
    assert_eq!((out.status.code(), stderr(&out).trim()), (Some(1), "moov atom not found"));
    assert!(run(&ffprobe, &[clip.to_str().unwrap()]).status.success());
    assert!(String::from_utf8_lossy(&run(&ffprobe, &["-version"]).stdout).starts_with("ffprobe version "));
}

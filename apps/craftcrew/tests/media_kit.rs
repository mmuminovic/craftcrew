//! Media work with the test kit, end to end through the daemon: a fake agent "generates" a
//! picture into its task's folder (`FAKE_WRITE_FILES`), and every sandbox has stand-ins for
//! `ffmpeg` and `ffprobe` to give its daemon (`Sandbox::ffmpeg_env`), so no test needs the real ones.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::path::PathBuf;
use std::process::Command;

use common::{Sandbox, sandbox_with_apps};
use craftcrew_core::db::Db;
use craftcrew_core::repo::{TaskFilter, list_tasks};
use craftcrew_core::runner::task_dir;
use craftcrew_proto::{CraftApp, TaskState};
use craftcrew_testkit::make_fake_app_bundle;
use craftcrew_testkit::media::{MediaKind, media_fixture};
use serde_json::Value;

#[test]
fn a_picture_the_agent_generated_arrives_in_the_task_folder() {
    let (s, apps, _) = sandbox_with_apps();
    make_fake_app_bundle(&apps, CraftApp::PhotoCraft, "0.7.0").unwrap();
    s.craftcrew(&["daemon", "--stop"]);
    let args_out = s.tmp.path().join("args.jsonl");
    let started = s
        .command(&["daemon"])
        // What the agent "made" while it worked: a picture, and a note in a folder of its own.
        .env("FAKE_WRITE_FILES_CLAUDE", r#"{"poster.png": "image.png", "work/prompt.txt": "text:a fox, flat colours"}"#)
        .env("FAKE_ARGS_OUT", &args_out)
        .output()
        .unwrap();
    assert!(started.status.success(), "{started:?}");

    let out = s.craftcrew(&["run", "Generate a poster of a fox", "--apps", "photocraft", "--agent", "claude"]);
    assert!(out.status.success(), "{out:?}");
    let tasks = Db::open(s.home().join("craftcrew.db")).unwrap().with(|c| list_tasks(c, &TaskFilter::default())).unwrap();
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0].state, TaskState::Done);

    // The folder the agent ran in is the task's, under the sandbox's workspace.
    let run: Value = serde_json::from_str(std::fs::read_to_string(&args_out).unwrap().lines().next().unwrap()).unwrap();
    let folder = PathBuf::from(run["cwd"].as_str().unwrap()).canonicalize().unwrap();
    assert_eq!(folder, task_dir(&tasks[0], &s.workspace()).canonicalize().unwrap());
    // The picture is there, a real PNG, byte for byte the fixture; the note too.
    let poster = folder.join("poster.png");
    assert_eq!(MediaKind::of_file(&poster), Some(MediaKind::Png));
    assert_eq!(std::fs::read(&poster).unwrap(), std::fs::read(media_fixture("image.png")).unwrap());
    assert_eq!(std::fs::read_to_string(folder.join("work/prompt.txt")).unwrap(), "a fox, flat colours");
}

#[test]
fn every_sandbox_has_stand_ins_for_ffmpeg_and_ffprobe() {
    let s = Sandbox::new();
    let [(_, ffmpeg), (_, ffprobe)] = s.ffmpeg_env();
    let (ffmpeg, ffprobe) = (PathBuf::from(ffmpeg), PathBuf::from(ffprobe));
    assert!(ffmpeg.starts_with(s.media_bin()) && ffprobe.starts_with(s.media_bin()), "in the sandbox, not the system's");

    let still = s.tmp.path().join("still.jpg");
    let clip = media_fixture("clip.mp4");
    let args = ["-y", "-ss", "0.4", "-i", clip.to_str().unwrap(), "-frames:v", "1", still.to_str().unwrap()];
    assert!(Command::new(&ffmpeg).args(args).status().unwrap().success());
    assert_eq!(s.ffmpeg_calls(), [args.map(str::to_owned).to_vec()]);
    assert_eq!(MediaKind::of_file(&still), Some(MediaKind::Jpeg));

    let said = Command::new(&ffprobe).args(["-print_format", "json", "-show_streams", still.to_str().unwrap()]).output().unwrap();
    let said: Value = serde_json::from_slice(&said.stdout).unwrap();
    assert_eq!(said["streams"][0]["codec_name"], "mjpeg");
    assert_eq!(s.ffprobe_calls().len(), 1);
}

/// A sandbox has no FFmpeg until a test gives it one; given the sandbox's stand-in, the
/// dependency registry reads it as a full build with its `ffprobe`, and the registry's questions
/// are not among the runs a test counts.
#[test]
fn the_registry_reads_the_sandbox_s_ffmpeg_as_a_full_build() {
    use craftcrew_proto::deps::{DepState, DepStatus};
    let s = Sandbox::new();
    let ffmpeg_of = |s: &Sandbox| -> DepStatus {
        // The command fails when the program is missing; the rows are printed either way.
        let out = s.craftcrew(&["deps", "check", "ffmpeg", "--json"]);
        let rows: Vec<DepStatus> = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
        rows.into_iter().next().unwrap()
    };
    let none = ffmpeg_of(&s);
    assert_eq!((none.state, none.path), (DepState::Missing, None), "nothing of this machine is looked for");

    s.craftcrew(&["daemon", "--stop"]);
    assert!(s.command(&["daemon"]).envs(s.ffmpeg_env()).output().unwrap().status.success());
    let found = ffmpeg_of(&s);
    assert_eq!((found.state, found.path.as_deref()), (DepState::Ok, s.media_bin().join("ffmpeg").to_str()), "{found:?}");
    assert!(found.version.as_deref().is_some_and(|v| v.starts_with("9.1")), "{found:?}");
    assert!(found.lacking.is_empty(), "{found:?}");
    assert!(s.ffmpeg_calls().is_empty() && s.ffprobe_calls().is_empty());
}

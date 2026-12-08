//! `media.info` and `media.poster` end to end: through the daemon's socket, with the testkit's
//! stand-ins for `ffprobe` and `ffmpeg` (FFmpeg itself is never run), in a sandbox home and
//! workspace.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use common::Sandbox;
use craftcrew_core::db::Db;
use craftcrew_core::repo::{NewTask, insert_task, set_task_folders};
use craftcrew_ipc::Client;
use craftcrew_proto::media::{MediaInfo, MediaKind, MediaPoster};
use craftcrew_proto::{AgentKind, CraftApp, PermissionMode, TaskKind};
use craftcrew_testkit::fake_media::{fake_ffmpeg, fake_ffprobe};
use craftcrew_testkit::{probe_sound, probe_video_with_sound, set_fake_probe};
use serde_json::{Value, json};

/// A sandbox whose daemon runs with the testkit's `ffprobe` and `ffmpeg` when asked, and
/// otherwise with a path that does not exist ("not installed").
fn sandbox_with(ffprobe: bool, ffmpeg: bool) -> Sandbox {
    let s = Sandbox::new();
    let tools = s.tmp.path().join("media-tools");
    fs::create_dir_all(&tools).unwrap();
    let ffprobe = if ffprobe { fake_ffprobe(&tools).unwrap() } else { tools.join("no-ffprobe") };
    let ffmpeg = if ffmpeg { fake_ffmpeg(&tools).unwrap() } else { tools.join("no-ffmpeg") };
    s.craftcrew(&["daemon", "--stop"]);
    let out = s.command(&["daemon"]).env("CRAFTCREW_FFPROBE", ffprobe).env("CRAFTCREW_FFMPEG", ffmpeg).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    s
}

fn lab() -> Sandbox {
    sandbox_with(true, true)
}

fn client(s: &Sandbox) -> Client {
    Client::connect(&s.socket()).unwrap().with_timeout(Duration::from_secs(60))
}

/// A file with `bytes` and what the stand-in `ffprobe` says it holds.
fn media(path: &Path, bytes: &str, probe: &Value) -> PathBuf {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
    set_fake_probe(path, probe).unwrap();
    path.to_owned()
}

fn error(c: &Client, method: &str, params: &Value) -> String {
    let answer: Result<Value, _> = c.call(method, params);
    answer.unwrap_err().to_string()
}

#[test]
fn info_and_poster_of_files_in_the_workspace() {
    let s = lab();
    let c = client(&s);
    let video = media(&s.workspace().join("sessions/promo/filmcraft/v1/promo.mp4"), "video bytes", &probe_video_with_sound());
    let info: MediaInfo = c.call("media.info", &json!({"path": video})).unwrap();
    assert_eq!(
        info,
        MediaInfo {
            kind: MediaKind::Video,
            width: Some(1920),
            height: Some(1080),
            duration_s: Some(12.513),
            fps: Some(29.97),
            video_codec: Some("h264".into()),
            audio_codec: Some("aac".into()),
            channels: Some(2),
            bytes: 11,
        }
    );

    // The poster: in the cache, made once.
    let poster: MediaPoster = c.call("media.poster", &json!({"path": video})).unwrap();
    assert!(poster.png_path.starts_with(s.home().join("cache/posters")), "{}", poster.png_path.display());
    assert_eq!(fs::read_to_string(&poster.png_path).unwrap(), "PNG at 1.251");
    let again: MediaPoster = c.call("media.poster", &json!({"path": video})).unwrap();
    assert_eq!(again, poster);
    // The size is kept within its limits: 16 px is asked, 64 px is made.
    let tiny: MediaPoster = c.call("media.poster", &json!({"path": video, "max_px": 16})).unwrap();
    assert_ne!(tiny, poster);
    // The file changes: a new poster.
    fs::write(&video, "other video bytes").unwrap();
    let changed: MediaPoster = c.call("media.poster", &json!({"path": video})).unwrap();
    assert_ne!(changed, poster);
    assert_eq!(fs::read_to_string(&changed.png_path).unwrap(), "PNG at 1.251");

    // Sound: its facts, and no picture.
    let voice = media(&s.workspace().join("narration/intro.wav"), "wav", &probe_sound());
    let info: MediaInfo = c.call("media.info", &json!({"path": voice})).unwrap();
    assert_eq!((info.kind, info.duration_s, info.channels, info.width), (MediaKind::Audio, Some(2.0), Some(1), None));
    let e = error(&c, "media.poster", &json!({"path": voice}));
    assert!(e.contains("no picture: intro.wav is a sound file"), "{e}");

    // Not media, and bad params.
    let notes = s.workspace().join("notes.txt");
    fs::write(&notes, "hello").unwrap();
    let e = error(&c, "media.info", &json!({"path": notes}));
    assert!(e.contains("notes.txt could not be read"), "{e}");
    assert!(error(&c, "media.info", &json!({})).contains("invalid params for media.info"));
}

#[test]
fn only_the_workspace_and_the_material_are_read() {
    let s = lab();
    let c = client(&s);
    let shoot = s.tmp.path().join("Movies/shoot");
    let clip = media(&shoot.join("day1/take.mov"), "take", &probe_video_with_sound());
    let logo = media(&s.tmp.path().join("Brand/intro.mp4"), "intro", &probe_video_with_sound());
    let beside = media(&s.tmp.path().join("Brand/private.mp4"), "private", &probe_video_with_sound());

    // Nobody gave these folders to a task: refused, and neither program is asked.
    for path in [&clip, &logo, &beside] {
        let e = error(&c, "media.info", &json!({"path": path}));
        assert!(e.contains("is outside the workspace and the folders given as material"), "{e}");
        let e = error(&c, "media.poster", &json!({"path": path}));
        assert!(e.contains("is outside the workspace and the folders given as material"), "{e}");
    }
    assert!(error(&c, "media.info", &json!({"path": "take.mov"})).contains("the path must be absolute"));
    let escape = s.workspace().join("../Movies/shoot/day1/take.mov");
    fs::create_dir_all(s.workspace()).unwrap();
    assert!(error(&c, "media.info", &json!({"path": escape})).contains("is outside the workspace"));

    // A task gets the folder and one file as material: those can be read, the file beside not.
    let db = Db::open(s.home().join("craftcrew.db")).unwrap();
    db.with(|conn| {
        let task = insert_task(
            conn,
            &NewTask {
                batch_id: None,
                kind: TaskKind::Agent,
                mode: None,
                apps: vec![CraftApp::FilmCraft],
                agent: Some(AgentKind::Claude),
                permission: PermissionMode::Standard,
                permission_source: Some("explicit".into()),
                prompt: "Cut the takes".into(),
                workdir: None,
                parent_task_id: None,
            },
        )?;
        set_task_folders(conn, &task.id, &[shoot.clone(), logo.clone()])
    })
    .unwrap();
    let info: MediaInfo = c.call("media.info", &json!({"path": clip})).unwrap();
    assert_eq!((info.kind, info.bytes), (MediaKind::Video, 4));
    let _: MediaPoster = c.call("media.poster", &json!({"path": logo})).unwrap();
    let e = error(&c, "media.info", &json!({"path": beside}));
    assert!(e.contains("is outside the workspace and the folders given as material"), "{e}");
}

#[test]
fn without_ffmpeg_the_error_says_what_to_install() {
    // The programs come from the dependency registry: its reason, then how to install.
    let s = sandbox_with(false, false);
    let c = client(&s);
    let video = media(&s.workspace().join("promo.mp4"), "video", &probe_video_with_sound());
    for method in ["media.info", "media.poster"] {
        let e = error(&c, method, &json!({"path": video}));
        assert!(e.contains("FFmpeg is not ready: CRAFTCREW_FFMPEG names ") && e.contains("no-ffmpeg, which is not a program."), "{method}: {e}");
        assert!(e.contains("Install it in Settings › Media tools, or with `craftcrew deps install ffmpeg`"), "{method}: {e}");
    }

    // ffprobe alone is of no use: it is the one that goes with a usable FFmpeg.
    let s = sandbox_with(true, false);
    let c = client(&s);
    let video = media(&s.workspace().join("promo.mp4"), "video", &probe_video_with_sound());
    assert!(error(&c, "media.info", &json!({"path": video})).contains("FFmpeg is not ready: CRAFTCREW_FFMPEG names "));

    // An FFmpeg without its ffprobe: said by name, and nothing is run.
    let s = sandbox_with(false, true);
    let c = client(&s);
    let video = media(&s.workspace().join("promo.mp4"), "video", &probe_video_with_sound());
    for method in ["media.info", "media.poster"] {
        let e = error(&c, method, &json!({"path": video}));
        assert!(e.contains("ffprobe was not found beside FFmpeg. Install it in Settings › Media tools"), "{method}: {e}");
    }
    assert!(!s.tmp.path().join("media-tools/ffmpeg.log").exists(), "the registry's questions are not logged and no picture was asked for");
}

/// The registry is where the programs come from: what `craftcrew deps` shows is what
/// `media.info` runs.
#[test]
fn the_programs_are_the_ones_the_registry_found() {
    let s = lab();
    let c = client(&s);
    let rows: Value = c.call("deps.list", &json!({})).unwrap();
    let ffmpeg = rows.as_array().unwrap().iter().find(|row| row["id"] == "ffmpeg").unwrap().clone();
    assert_eq!(ffmpeg["state"], "ok", "{ffmpeg}");
    assert_eq!(ffmpeg["path"], json!(s.tmp.path().join("media-tools/fake-ffmpeg")));
    let video = media(&s.workspace().join("promo.mp4"), "video", &probe_video_with_sound());
    let _: MediaInfo = c.call("media.info", &json!({"path": video})).unwrap();
    let _: MediaPoster = c.call("media.poster", &json!({"path": video})).unwrap();
    let log = |name: &str| fs::read_to_string(s.tmp.path().join("media-tools").join(name)).unwrap_or_default();
    assert!(log("ffprobe.log").contains("-show_format -show_streams"), "{}", log("ffprobe.log"));
    assert!(log("ffmpeg.log").contains("-frames:v 1"), "{}", log("ffmpeg.log"));
}

//! Videos and sounds in the window, with `egui_kittest` and a fake daemon: a video a message
//! made is a card with its poster and its length (`media.info`, `media.poster`) that plays in the
//! system's player, a sound is a row that plays and stops through the daemon (`media.play`,
//! `media.stop`), and without FFmpeg the card stays a plain tile that says where to get it.

// Tests: unwrapping and panicking on failure is fine here (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use craftcrew_ipc::{Ctx, Handler, Server, ServerHandle};
use craftcrew_proto::ipc::PROTOCOL_VERSION;
use craftcrew_ui_egui::CraftCrewApp;
use craftcrew_ui_egui::link::{DaemonLink, LinkConfig};
use craftcrew_ui_egui::media::{PLAYS_HERE, POSTER_PIXELS};
use craftcrew_ui_egui::state::{Screen, UiState};
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use serde_json::{Value, json};

const NO_FFMPEG: &str = "ffmpeg was not found: install FFmpeg (macOS: `brew install ffmpeg`) so CraftCrew can read videos and sound";

/// A daemon whose session `s1` (in `folder`) has one finished message that made a video and a
/// sound, and that knows what they hold, or (`ffmpeg: false`) has no FFmpeg to ask.
#[derive(Clone)]
struct MediaDaemon {
    calls: Arc<Mutex<Vec<(String, Value)>>>,
    folder: String,
    /// The poster it "made" of the video.
    poster: PathBuf,
    ffmpeg: bool,
}

impl MediaDaemon {
    fn calls(&self, method: &str) -> Vec<Value> {
        self.calls.lock().unwrap().iter().filter(|(m, _)| m == method).map(|(_, p)| p.clone()).collect()
    }
}

impl Handler for MediaDaemon {
    fn handle(&self, _: &mut Ctx, method: &str, params: Value) -> Result<Value, String> {
        self.calls.lock().unwrap().push((method.to_owned(), params.clone()));
        let summary = json!({"id": "s1", "title": "Launch promo", "workdir": self.folder, "created_at": 0, "updated_at": 1_000,
            "message_count": 1, "state": "done", "agent": "claude"});
        let path = params.get("path").and_then(Value::as_str).unwrap_or_default();
        match method {
            "hello" => Ok(json!({"protocol": PROTOCOL_VERSION, "version": "test", "pid": 1})),
            "tasks.list" | "approvals.list" | "tasks.events" => Ok(json!([])),
            "apps.list" => Ok(json!([])),
            "doctor" => Ok(json!({"agents": [], "apps": [], "updates": [], "shell_api_vars": [], "daemon_api_vars": []})),
            "sessions.list" => Ok(json!([summary])),
            "sessions.get" => {
                let mut info = summary;
                info["messages"] = json!([{
                    "task": {"id": "t1", "kind": "agent", "state": "done", "apps": ["filmcraft"], "agent": "claude", "permission": "standard",
                        "title": "Cut the promo", "created_at": 0, "started_at": 0, "finished_at": 125_000, "session": "s1", "batch_id": null,
                        "prompt": "Cut the promo", "permission_source": null, "session_id": "abc", "workdir": self.folder,
                        "final_text": "The promo is cut.", "error": null, "model": null, "max_turns": null, "usage": null},
                    "events": [], "approvals": []}]);
                Ok(info)
            }
            "sessions.results" => Ok(json!({"session": "s1", "manifests": [{"schema": 1, "session": "s1", "message": 1, "tasks": ["t1"], "files": [
                {"path": "filmcraft/v1/promo.mp4", "kind": "video", "bytes": 5, "role": "result", "task": "t1"},
                {"path": "assets/voice.wav", "kind": "audio", "bytes": 4, "role": "asset", "task": "t1"}]}]})),
            "media.info" | "media.poster" if !self.ffmpeg => Err(NO_FFMPEG.into()),
            "media.info" if path.ends_with(".mp4") => Ok(json!({"kind": "video", "width": 1920, "height": 1080, "duration_s": 72.0,
                "fps": 30.0, "video_codec": "h264", "audio_codec": "aac", "channels": 2, "bytes": 5})),
            "media.info" => Ok(json!({"kind": "audio", "duration_s": 3.0, "audio_codec": "pcm_s16le", "channels": 1, "bytes": 4})),
            "media.poster" if path.ends_with(".mp4") => Ok(json!({"png_path": self.poster})),
            "media.poster" => Err("no picture: voice.wav is a sound file".into()),
            "media.play" => Ok(json!({"playing": true, "path": path})),
            "media.playing" => Ok(json!({"playing": true})),
            "media.stop" => Ok(json!({"stopped": true})),
            _ => Err(format!("unknown method {method}")),
        }
    }
}

fn until(h: &mut Harness<'static, CraftCrewApp>, what: &str, done: impl Fn(&CraftCrewApp) -> bool) {
    let started = Instant::now();
    loop {
        h.step();
        if done(h.state()) {
            h.run_steps(2);
            return;
        }
        assert!(started.elapsed() < Duration::from_secs(10), "{what}: {:#?}", h.state().state.media);
        std::thread::sleep(Duration::from_millis(10));
    }
}

struct Lab {
    h: Harness<'static, CraftCrewApp>,
    daemon: MediaDaemon,
    folder: PathBuf,
    /// What the stand-in for the system's opener was asked.
    opened: PathBuf,
    handle: ServerHandle,
    _dir: tempfile::TempDir,
}

/// The window on session `s1` of a [`MediaDaemon`], opened, with an opener that writes down
/// what it is asked.
fn lab(ffmpeg: bool) -> Lab {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("s1");
    std::fs::create_dir_all(folder.join("filmcraft/v1")).unwrap();
    std::fs::create_dir_all(folder.join("assets")).unwrap();
    std::fs::write(folder.join("filmcraft/v1/promo.mp4"), "video").unwrap();
    std::fs::write(folder.join("assets/voice.wav"), "RIFF").unwrap();
    let poster = dir.path().join("posters/ab12.png");
    std::fs::create_dir_all(poster.parent().unwrap()).unwrap();
    let image = egui::ColorImage::new([64, 36], vec![egui::Color32::from_rgb(200, 90, 30); 64 * 36]);
    std::fs::write(&poster, craftcrew_ui_egui::control::encode_png(&image).unwrap()).unwrap();
    let opened = dir.path().join("open.log");
    let tool = dir.path().join("open");
    std::fs::write(&tool, format!("#!/bin/sh\necho \"$@\" >> '{}'\n", opened.display())).unwrap();
    std::fs::set_permissions(&tool, std::fs::Permissions::from_mode(0o755)).unwrap();

    let socket = dir.path().join("craftcrew.sock");
    let server = Server::bind(&socket).unwrap();
    let handle = server.handle();
    let daemon = MediaDaemon { calls: Arc::default(), folder: folder.display().to_string(), poster, ffmpeg };
    let served = daemon.clone();
    std::thread::spawn(move || server.run(served));
    let link =
        DaemonLink::spawn(LinkConfig { socket, client: "test".into(), starter: None, retry: Duration::from_millis(50) }, egui::Context::default());
    let state = UiState { screen: Screen::Sessions, ..UiState::default() };
    let mut h = Harness::builder().with_size(egui::vec2(1280.0, 860.0)).build_ui_state(
        |ui, app: &mut CraftCrewApp| {
            app.logic(ui.ctx());
            app.ui(ui);
        },
        CraftCrewApp::new(state).with_link(link).with_opener(&tool),
    );
    until(&mut h, "the list", |a| a.state.sessions.list.as_ref().is_some_and(|l| l.len() == 1));
    h.get_by_label("Launch promo").click();
    until(&mut h, "opened, its files read", |a| a.state.sessions.view.as_ref().is_some_and(|v| v.files.made_by("t1").is_some()));
    Lab { h, daemon, folder, opened, handle, _dir: dir }
}

fn opened(log: &Path, lines: usize) -> Vec<String> {
    let started = Instant::now();
    loop {
        let text = std::fs::read_to_string(log).unwrap_or_default();
        if text.lines().count() >= lines || started.elapsed() > Duration::from_secs(5) {
            return text.lines().map(str::to_owned).collect();
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn a_video_shows_its_poster_and_length_and_plays_in_the_system_s_player() {
    let Lab { mut h, daemon, folder, opened: log, handle, _dir } = lab(true);
    let video = folder.join("filmcraft/v1/promo.mp4").display().to_string();
    let poster = daemon.poster.display().to_string();
    // The daemon was asked what the file holds and for a picture of it; the picture is drawn.
    until(&mut h, "the poster", |a| a.thumbs.loaded_sized(&poster, POSTER_PIXELS));
    // (The sound beside it is asked about too, in either order.)
    assert!(daemon.calls("media.info").contains(&json!({"path": video})));
    assert_eq!(daemon.calls("media.poster"), [json!({"path": video, "max_px": 640})], "asked once");
    let card = h.get_by_role_and_label(Role::Button, "Play promo.mp4").rect();
    assert!(card.width() > 150.0 && card.height() > 100.0, "a card, not a chip: {card:?}");
    // Its length, on the picture.
    let length = h.get_by_label("1:12").rect();
    assert!(card.contains_rect(length), "{length:?} in {card:?}");
    assert!(card.top() > h.get_by_label("The promo is cut.").rect().bottom());

    // Play: the system's player gets the file; the icon beside its name shows it in its folder.
    h.get_by_role_and_label(Role::Button, "Play promo.mp4").click();
    h.run_steps(2);
    assert_eq!(opened(&log, 1), std::slice::from_ref(&video));
    h.get_by_role_and_label(Role::Button, &craftcrew_ui_egui::platform::in_file_manager("Show promo.mp4")).click();
    h.run_steps(2);
    let shown = opened(&log, 2);
    let expected = if cfg!(target_os = "macos") { format!("-R {video}") } else { folder.join("filmcraft/v1").display().to_string() };
    assert_eq!(shown.get(1), Some(&expected), "{shown:?}");

    // In the session's files the video is a row with its poster, its length before its size.
    h.get_by_role_and_label(Role::Button, "Files · 2").click();
    h.run_steps(4);
    assert_eq!(h.query_all_by_role_and_label(Role::Button, "Play promo.mp4").count(), 2);
    assert_eq!(h.query_all_by_label_contains("1:12 · 5 B").count(), 1);
    handle.stop();
}

#[test]
fn a_sound_plays_and_stops() {
    let Lab { mut h, daemon, folder, opened: log, handle, _dir } = lab(true);
    let voice = folder.join("assets/voice.wav").display().to_string();
    // The row: play, the name, the length once the daemon said it.
    until(&mut h, "the sound's length", |a| a.state.media.clone().duration(&voice, 4) == Some(3.0));
    h.get_by_label("voice.wav");
    h.get_by_label("0:03");
    h.get_by_role_and_label(Role::Button, "Play voice.wav").click();
    h.run_steps(2);
    if !PLAYS_HERE {
        // Where the daemon has no player, the system's opens.
        assert_eq!(opened(&log, 1), [voice]);
        handle.stop();
        return;
    }
    until(&mut h, "asked to play", |_| !daemon.calls("media.play").is_empty());
    assert_eq!(daemon.calls("media.play"), [json!({"path": voice})]);
    assert!(h.state().state.media.is_playing(&voice));
    // While it is heard the button stops it, and the row counts the seconds.
    assert!(h.query_by_role_and_label(Role::Button, "Play voice.wav").is_none());
    assert_eq!(h.query_all_by_label_contains(" / 0:03").count(), 1);
    h.get_by_role_and_label(Role::Button, "Stop voice.wav").click();
    h.run_steps(2);
    until(&mut h, "asked to stop", |_| !daemon.calls("media.stop").is_empty());
    assert!(h.state().state.media.playing.is_none());
    h.get_by_role_and_label(Role::Button, "Play voice.wav");
    h.get_by_label("0:03");
    assert!(opened(&log, 0).is_empty(), "nothing went to the system's player");
    handle.stop();
}

#[test]
fn without_ffmpeg_the_tile_stays_and_leads_to_the_settings() {
    let Lab { mut h, daemon, folder, opened: log, handle, _dir } = lab(false);
    until(&mut h, "the daemon said FFmpeg is missing", |a| a.state.media.no_tools());
    h.run_steps(3);
    // The card is there, without a picture and a length, and still plays.
    let card = h.get_by_role_and_label(Role::Button, "Play promo.mp4").rect();
    assert!(card.width() > 150.0, "{card:?}");
    assert!(h.query_by_label("1:12").is_none());
    h.get_by_role_and_label(Role::Button, "Play promo.mp4").click();
    h.run_steps(2);
    assert_eq!(opened(&log, 1), [folder.join("filmcraft/v1/promo.mp4").display().to_string()]);
    // The daemon is not asked again and again for what it cannot make.
    let asked = daemon.calls("media.poster").len() + daemon.calls("media.info").len();
    h.run_steps(20);
    assert_eq!(daemon.calls("media.poster").len() + daemon.calls("media.info").len(), asked);
    assert!(asked <= 4, "{asked}");
    // The way to get the tools: the Settings.
    let hint = h.get_by_role_and_label(Role::Button, "Install media tools").rect();
    assert!(card.contains_rect(hint), "{hint:?} in {card:?}");
    h.get_by_role_and_label(Role::Button, "Install media tools").click();
    h.run_steps(3);
    assert_eq!(h.state().state.screen, Screen::Settings);
    handle.stop();
}

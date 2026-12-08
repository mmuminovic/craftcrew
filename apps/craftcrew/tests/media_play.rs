//! `media.play`, `media.playing` and `media.stop` end to end: through the daemon's socket, with
//! the testkit's stand-in for `afplay` (no sound is made), in a sandbox home and workspace.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use common::Sandbox;
use craftcrew_ipc::Client;
use craftcrew_proto::playback::{MediaPlaying, MediaStopped};
use serde_json::{Value, json};

/// The stand-in player's log once it has `n` lines (it writes its line a moment after it starts).
fn played(s: &Sandbox, n: usize) -> Vec<String> {
    let started = Instant::now();
    loop {
        let log = fs::read_to_string(s.tmp.path().join("afplay.log")).unwrap_or_default();
        if log.lines().count() >= n || started.elapsed() > Duration::from_secs(5) {
            return log.lines().map(str::to_owned).collect();
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn sound(s: &Sandbox, rel: &str) -> PathBuf {
    let path = s.workspace().join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, "RIFF").unwrap();
    path
}

#[test]
fn a_sound_file_plays_is_heard_and_stops() {
    let s = Sandbox::new();
    // Any command starts the sandbox's daemon.
    s.ok(&["tasks"]);
    let c = Client::connect(&s.socket()).unwrap().with_timeout(Duration::from_secs(30));
    let silent: MediaPlaying = c.call("media.playing", &Value::Null).unwrap();
    assert_eq!(silent, MediaPlaying { playing: false, path: None });
    let nothing: MediaStopped = c.call("media.stop", &Value::Null).unwrap();
    assert!(!nothing.stopped);

    // A narration of a session: played by the player, with the file's real path.
    let voice = sound(&s, "sessions/promo/assets/vo_01.wav");
    let started: MediaPlaying = c.call("media.play", &json!({"path": voice})).unwrap();
    let real = voice.canonicalize().unwrap();
    assert_eq!(started, MediaPlaying { playing: true, path: Some(real.clone()) });
    let log = played(&s, 1);
    assert!(log[0].ends_with(&format!(" {}", real.display())), "{log:?}");
    let heard: MediaPlaying = c.call("media.playing", &Value::Null).unwrap();
    assert!(heard.playing);

    // Another sound stops the one before: one is heard at a time.
    let music = sound(&s, "sessions/promo/assets/music.mp3");
    let _: MediaPlaying = c.call("media.play", &json!({"path": music})).unwrap();
    let log = played(&s, 2);
    assert_eq!(log.len(), 2, "{log:?}");
    let first = log[0].split(' ').next().unwrap().to_owned();
    let gone = |pid: &str| {
        let started = Instant::now();
        while started.elapsed() < Duration::from_secs(5) {
            if !std::process::Command::new("kill").args(["-0", pid]).output().unwrap().status.success() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        false
    };
    assert!(gone(&first), "the first player was stopped");

    // Stop: the player is gone, and nothing is heard.
    let stopped: MediaStopped = c.call("media.stop", &Value::Null).unwrap();
    assert!(stopped.stopped);
    assert!(gone(log[1].split(' ').next().unwrap()), "the second player was stopped");
    let after: MediaPlaying = c.call("media.playing", &Value::Null).unwrap();
    assert!(!after.playing);

    // Only files the daemon may read: not one outside the workspace, not one that is not there.
    let outside = s.tmp.path().join("elsewhere.wav");
    fs::write(&outside, "RIFF").unwrap();
    let refused = |path: &std::path::Path| c.call::<_, Value>("media.play", &json!({"path": path})).unwrap_err().to_string();
    let e = refused(&outside);
    assert!(e.contains("outside the workspace"), "{e}");
    let e = refused(&s.workspace().join("none.wav"));
    assert!(e.contains("no such file"), "{e}");
    assert_eq!(played(&s, 2).len(), 2, "nothing more was played");
}

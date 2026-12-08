//! The check of a finished video that the video skills and templates name: `media_run` with the
//! media tools `probe` and `check`, through the hub of a task, with the real FFmpeg, Python and
//! tool pack of this computer. A manual check (ignored): it runs no app and no agent, and the
//! home and the workspace are the sandbox's temporary folders.
//!
//! Run it with the programs named (nothing is looked for):
//! `CRAFTCREW_TEST_SKILL=<ffmpeg-skill folder> CRAFTCREW_TEST_PYTHON=<python3>
//! CRAFTCREW_TEST_FFMPEG=<ffmpeg> cargo test -p craftcrew --test delivery_check -- --ignored
//! --nocapture`.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

use common::{BIN, Sandbox};
use craftcrew_core::db::Db;
use craftcrew_core::repo::{NewTask, insert_task, set_task_state};
use craftcrew_ipc::Client;
use craftcrew_mcp::{StdioClient, ToolResult};
use craftcrew_proto::media::MediaInfo;
use craftcrew_proto::{AgentKind, PermissionMode, TaskKind, TaskState};
use serde_json::{Value, json};

fn text(r: &ToolResult) -> String {
    r.content.iter().filter_map(|c| c["text"].as_str()).collect::<Vec<_>>().join("\n")
}

/// `ffmpeg args out`, which must end well.
fn make(ffmpeg: &str, args: &[&str], out: &Path) {
    let done = Command::new(ffmpeg).args(["-v", "error", "-y"]).args(args).arg(out).output().unwrap();
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
}

#[test]
#[ignore = "manual: needs Python, FFmpeg and a copy of ffmpeg-skill; see the comment"]
fn real_probe_and_check_of_a_test_clip() {
    let var = |name: &str| std::env::var(name).unwrap_or_else(|_| panic!("set {name}"));
    let (skill, python, ffmpeg) = (var("CRAFTCREW_TEST_SKILL"), var("CRAFTCREW_TEST_PYTHON"), var("CRAFTCREW_TEST_FFMPEG"));
    let ffprobe = Path::new(&ffmpeg).with_file_name("ffprobe");

    let s = Sandbox::new();
    s.craftcrew(&["daemon", "--stop"]);
    let out = s
        .command(&["daemon"])
        .env("CRAFTCREW_FFMPEG_SKILL", &skill)
        .env("CRAFTCREW_PYTHON", &python)
        .env("CRAFTCREW_FFMPEG", &ffmpeg)
        .env("CRAFTCREW_FFPROBE", &ffprobe)
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    println!("--- craftcrew deps\n{}", s.ok(&["deps"]));

    // A running task without apps: the media tools need none.
    let db = Db::open(s.home().join("craftcrew.db")).unwrap();
    let task = db
        .with(|c| {
            let t = insert_task(
                c,
                &NewTask {
                    batch_id: None,
                    kind: TaskKind::Agent,
                    mode: None,
                    apps: Vec::new(),
                    agent: Some(AgentKind::Claude),
                    permission: PermissionMode::Standard,
                    permission_source: Some("explicit".into()),
                    prompt: "Check the finished video".into(),
                    workdir: None,
                    parent_task_id: None,
                },
            )?;
            set_task_state(c, &t.id, TaskState::Running)?;
            Ok(t.id)
        })
        .unwrap();
    let folder = s.workspace().join("tasks").join(&task);
    std::fs::create_dir_all(&folder).unwrap();

    // Two test clips, made by FFmpeg itself. `delivery.mp4`: 1920×1080 at 30 fps, H.264 and
    // stereo AAC at 48 kHz, six seconds of a moving picture and a tone brought to about -14 LUFS.
    // `faulty.mp4`: 1280×720 at 24 fps, its first three seconds black and silent, then five
    // seconds of a still picture with a quiet tone.
    let h264 = ["-c:v", "libx264", "-pix_fmt", "yuv420p", "-c:a", "aac", "-ar", "48000", "-ac", "2", "-movflags", "+faststart"];
    make(
        &ffmpeg,
        &[
            &["-f", "lavfi", "-i", "testsrc2=size=1920x1080:rate=30", "-f", "lavfi", "-i", "sine=frequency=440:sample_rate=48000"][..],
            &["-t", "6", "-af", "loudnorm=I=-14:TP=-1.5:LRA=11"],
            &h264,
        ]
        .concat(),
        &folder.join("delivery.mp4"),
    );
    make(
        &ffmpeg,
        &[
            &[
                "-f",
                "lavfi",
                "-i",
                "color=c=black:size=1280x720:rate=24:duration=3",
                "-f",
                "lavfi",
                "-i",
                "smptebars=size=1280x720:rate=24:duration=5",
            ][..],
            &["-f", "lavfi", "-i", "anullsrc=r=48000:cl=stereo:d=3", "-f", "lavfi", "-i", "sine=frequency=440:sample_rate=48000:duration=5"],
            &["-filter_complex", "[0:v][1:v]concat=n=2:v=1:a=0[v];[3:a]volume=-12dB,aformat=channel_layouts=stereo[q];[2:a][q]concat=n=2:v=0:a=1[a]"],
            &["-map", "[v]", "-map", "[a]"],
            &h264,
        ]
        .concat(),
        &folder.join("faulty.mp4"),
    );

    // What the window reads of the file (`media.info`), through the same registry.
    let c = Client::connect(&s.socket()).unwrap().with_timeout(Duration::from_secs(60));
    let info: MediaInfo = c.call("media.info", &json!({"path": folder.join("delivery.mp4")})).unwrap();
    println!("--- media.info delivery.mp4\n{}", serde_json::to_string(&info).unwrap());
    assert_eq!((info.width, info.height, info.fps, info.video_codec.as_deref()), (Some(1920), Some(1080), Some(30.0), Some("h264")));

    let mut hub = StdioClient::start(Path::new(BIN), ["mcp", "--task", &task], &s.env(), Duration::from_secs(120)).unwrap();
    let mut show = |title: &str, tool: &str, arguments: Value, most: usize| {
        let started = Instant::now();
        let r = hub.call_tool(tool, arguments.clone()).unwrap();
        let said = text(&r);
        let shown: String = said.chars().take(most).collect();
        println!(
            "--- {title}: {tool} {arguments}\n    {} in {} ms, {} chars\n{shown}",
            if r.is_error { "ERROR" } else { "ok" },
            started.elapsed().as_millis(),
            said.len()
        );
        r
    };
    assert!(!show("what probe takes", "media_tools", json!({"tool": "probe"}), 1200).is_error);
    assert!(!show("what check takes", "media_tools", json!({"tool": "check"}), 3000).is_error);

    let probed = show("the reading", "media_run", json!({"tool": "probe", "arguments": {"inputs": ["delivery.mp4"]}}), 2500);
    assert!(!probed.is_error);
    assert!(text(&probed).contains("1920") && text(&probed).contains("h264"), "{}", text(&probed));

    let checked = show(
        "the check, a good file",
        "media_run",
        json!({"tool": "check", "arguments": {"input": "delivery.mp4", "platform": "youtube", "content": true}}),
        12_000,
    );
    assert!(text(&checked).contains("PASS"), "{}", text(&checked));

    // The faulty file: the answer names what is wrong (the tool ends with a failure, which the
    // hub hands on as the tool's own words).
    let faulty = show(
        "the check, a faulty file",
        "media_run",
        json!({"tool": "check", "arguments": {"input": "faulty.mp4", "platform": "youtube", "content": true}}),
        12_000,
    );
    let said = text(&faulty).to_lowercase();
    assert!(said.contains("loudness") && said.contains("black"), "{said}");

    s.ok(&["cancel", &task]);
}

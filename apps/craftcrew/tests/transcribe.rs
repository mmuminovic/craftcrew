//! The hub's `transcribe` end to end: an MCP client talks to `craftcrew mcp --task <id>`, the
//! daemon finds its programs through the dependency registry and runs the stand-in `ffmpeg` and
//! `whisper-cli` (`CRAFTCREW_FFMPEG`, `CRAFTCREW_WHISPER`, `CRAFTCREW_WHISPER_MODEL`). No real
//! FFmpeg, no speech model.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::path::{Path, PathBuf};
use std::time::Duration;

use common::{BIN, Sandbox};
use craftcrew_core::db::Db;
use craftcrew_core::repo::{NewTask, insert_task, list_audit, list_events};
use craftcrew_mcp::{StdioClient, ToolResult};
use craftcrew_proto::captions::Words;
use craftcrew_proto::{AgentKind, PermissionMode, TaskKind};
use craftcrew_testkit::fake_media::{fake_ffmpeg, fake_ffprobe, fake_whisper, set_fake_transcript, whisper_transcript};
use craftcrew_testkit::media::media_calls;
use serde_json::{Value, json};

struct Lab {
    s: Sandbox,
    task: String,
    /// The task's folder: `talk.mp4` is in it.
    dir: PathBuf,
    /// The folder of the stand-in programs and their logs.
    tools: PathBuf,
}

/// A sandbox whose daemon finds the stand-in `ffmpeg`, and `whisper-cli` and a model when asked
/// for, and a running task without apps in it.
fn lab(whisper: bool, model: bool, permission: PermissionMode) -> Lab {
    let s = Sandbox::new();
    let tools = s.tmp.path().join("speech-tools");
    std::fs::create_dir_all(&tools).unwrap();
    let ffmpeg = fake_ffmpeg(&tools).unwrap();
    let ffprobe = fake_ffprobe(&tools).unwrap();
    fake_whisper(&tools).unwrap();
    std::fs::write(tools.join("ggml-base.bin"), "not really a model").unwrap();
    s.craftcrew(&["daemon", "--stop"]);
    let mut daemon = s.command(&["daemon"]);
    daemon.env("CRAFTCREW_FFMPEG", ffmpeg).env("CRAFTCREW_FFPROBE", ffprobe);
    if whisper {
        daemon.env("CRAFTCREW_WHISPER", tools.join("whisper-cli"));
    }
    if model {
        daemon.env("CRAFTCREW_WHISPER_MODEL", tools.join("ggml-base.bin"));
    }
    let out = daemon.output().unwrap();
    assert!(out.status.success(), "{out:?}");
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
                    permission,
                    permission_source: Some("explicit".into()),
                    prompt: "Find the best minute of the talk".into(),
                    workdir: None,
                    parent_task_id: None,
                },
            )?;
            // Its agent "runs": the queue leaves it alone.
            craftcrew_core::repo::set_task_state(c, &t.id, craftcrew_proto::TaskState::Running)?;
            Ok(t.id)
        })
        .unwrap();
    let dir = s.workspace().join("tasks").join(&task);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("talk.mp4"), "not really a video").unwrap();
    Lab { s, task, dir, tools }
}

impl Lab {
    fn mcp(&self) -> StdioClient {
        StdioClient::start(Path::new(BIN), ["mcp", "--task", &self.task], &self.s.env(), Duration::from_secs(60)).unwrap()
    }

    fn db(&self) -> Db {
        Db::open(self.s.home().join("craftcrew.db")).unwrap()
    }

    /// The task's events of `kind`.
    fn events(&self, kind: &str) -> Vec<Value> {
        let events = self.db().with(|c| list_events(c, &self.task, 0, None)).unwrap();
        events.into_iter().map(|e| e.payload).filter(|p| p["type"] == kind).collect()
    }

    fn files(&self) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(&self.dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        names.sort();
        names
    }
}

fn text(r: &ToolResult) -> String {
    r.content.iter().filter_map(|c| c["text"].as_str()).collect::<Vec<_>>().join("\n")
}

#[test]
fn speech_becomes_three_files_beside_older_ones_and_an_audit_record() {
    let lab = lab(true, true, PermissionMode::Standard);
    let said = whisper_transcript(
        "en",
        &[("Thanks", 80, 400), ("for", 400, 520), ("coming.", 520, 1000), ("[MUSIC]", 1000, 3900), ("Let's", 4000, 4200), ("start.", 4200, 4700)],
    );
    set_fake_transcript(&lab.tools, &said).unwrap();
    let mut c = lab.mcp();

    // A task without an app has the tool.
    let tools = c.list_tools().unwrap();
    let tool = tools.iter().find(|t| t["name"] == "transcribe").expect("transcribe is listed");
    assert_eq!(tool["inputSchema"]["required"], json!(["path"]));

    let r = c.call_tool("transcribe", json!({"path": "talk.mp4"})).unwrap();
    assert!(!r.is_error, "{}", text(&r));
    let answer: Value = serde_json::from_str(&text(&r)).unwrap();
    let file = |name: &str| lab.dir.join(name);
    assert_eq!(answer["srt"].as_str(), file("talk.srt").to_str());
    assert_eq!(answer["words"].as_str(), file("talk.words.json").to_str());
    assert_eq!(answer["text"].as_str(), file("talk.txt").to_str());
    assert_eq!((answer["language"].as_str(), answer["word_count"].as_u64(), answer["model"].as_str()), (Some("en"), Some(5), Some("base")));
    // The stand-in ffmpeg writes half a second of sound.
    assert_eq!(answer["duration_s"].as_f64(), Some(0.5));
    assert!(answer.get("filmcraft").is_none(), "no FilmCraft in this task: {answer}");

    let words: Words = serde_json::from_slice(&std::fs::read(file("talk.words.json")).unwrap()).unwrap();
    assert_eq!(words.words.iter().map(|w| w.text.as_str()).collect::<Vec<_>>(), ["Thanks", "for", "coming.", "Let's", "start."]);
    assert_eq!((words.words[3].start_ms, words.words[3].end_ms, words.language.as_deref()), (4000, 4200, Some("en")));
    assert_eq!(std::fs::read_to_string(file("talk.txt")).unwrap(), "Thanks for coming.\n\nLet's start.\n");
    let srt = std::fs::read_to_string(file("talk.srt")).unwrap();
    assert!(srt.starts_with("1\n00:00:00,080 --> ") && srt.contains("\nThanks for coming.\n") && srt.contains("\nLet's start.\n"), "{srt}");

    // The registry's programs ran: ffmpeg once for the sound, whisper-cli on it with the model.
    let ffmpeg = media_calls_of(&lab.tools.join("ffmpeg.log"));
    assert_eq!(ffmpeg.len(), 1, "{ffmpeg:?}");
    assert!(ffmpeg[0].contains("-ar 16000") && ffmpeg[0].contains("talk.mp4"), "{ffmpeg:?}");
    let whisper = media_calls(&lab.tools.join("whisper.log"));
    assert_eq!(whisper[0][..2], ["-m".to_owned(), lab.tools.join("ggml-base.bin").display().to_string()]);
    let wav = Path::new(&whisper[0][3]);
    assert!(wav.starts_with(lab.s.home().join("cache/transcribe")) && !wav.exists(), "the scratch folder is under the cache and gone: {wav:?}");

    // Again, the language given: beside the first three, which stay as they were.
    let first = std::fs::read(file("talk.words.json")).unwrap();
    let again = c.call_tool("transcribe", json!({"path": file("talk.mp4"), "language": "bs", "name": "talk"})).unwrap();
    assert!(!again.is_error, "{}", text(&again));
    let answer: Value = serde_json::from_str(&text(&again)).unwrap();
    assert_eq!((answer["srt"].as_str(), answer["language"].as_str()), (file("talk-2.srt").to_str(), Some("bs")));
    assert_eq!(std::fs::read(file("talk.words.json")).unwrap(), first);
    assert_eq!(lab.files(), ["talk-2.srt", "talk-2.txt", "talk-2.words.json", "talk.mp4", "talk.srt", "talk.txt", "talk.words.json"]);

    // Six files of the task, and an audit record for each transcription.
    let written: Vec<String> = lab.events("file_written").iter().filter_map(|e| e["path"].as_str().map(str::to_owned)).collect();
    assert_eq!(written.len(), 6, "{written:?}");
    assert!(written.contains(&file("talk-2.txt").display().to_string()));
    let audit = lab.db().with(|c| list_audit(c, Some("transcribe"), None)).unwrap();
    assert_eq!(audit.len(), 2);
    let record = audit.iter().find(|a| a.details["srt"].as_str() == file("talk.srt").to_str()).expect("the first transcription");
    assert_eq!(record.task_id.as_deref(), Some(lab.task.as_str()));
    assert_eq!(
        (record.details["word_count"].as_u64(), record.details["language"].as_str(), record.details["model"].as_str()),
        (Some(5), Some("en"), Some("base"))
    );
    assert!(record.details["source"].as_str().unwrap().ends_with("talk.mp4"));
    assert!(lab.events("error").is_empty());
    // How far whisper-cli is shows on the task's row.
    let progress: Vec<String> = lab.events("progress").iter().filter_map(|e| e["text"].as_str().map(str::to_owned)).collect();
    assert!(
        progress.contains(&"transcribe: 0% (talk.mp4)".to_owned()) && progress.contains(&"transcribe: 100% (talk.mp4)".to_owned()),
        "{progress:?}"
    );
    assert!(progress.iter().all(|p| p.starts_with("transcribe: ")), "{progress:?}");
}

/// The log of my stand-in `ffmpeg`: one line of arguments for each run.
fn media_calls_of(log: &Path) -> Vec<String> {
    std::fs::read_to_string(log).unwrap_or_default().lines().map(str::to_owned).collect()
}

#[test]
fn a_missing_model_says_how_to_install_it_and_tells_the_user_once() {
    let lab = lab(true, false, PermissionMode::Standard);
    let mut c = lab.mcp();
    for _ in 0..2 {
        let r = c.call_tool("transcribe", json!({"path": "talk.mp4"})).unwrap();
        let said = text(&r);
        assert!(r.is_error, "{said}");
        assert!(said.contains("Speech to text is not ready on this computer: Speech model is missing."), "{said}");
        assert!(said.contains("`craftcrew deps install whisper-model`") && said.contains("Settings › Media tools"), "{said}");
        assert!(said.contains("Nothing was transcribed") && said.contains("Do not install anything yourself"), "{said}");
    }
    // The user hears it once, with the way to install it.
    let errors = lab.events("error");
    assert_eq!(errors.len(), 1, "{errors:?}");
    let message = errors[0]["message"].as_str().unwrap();
    assert!(message.contains("Speech model is missing") && message.contains("craftcrew deps install whisper-model"), "{message}");
    // Nothing ran and nothing was written.
    assert!(!lab.tools.join("ffmpeg.log").exists() && !lab.tools.join("whisper.log").exists());
    assert_eq!(lab.files(), ["talk.mp4"]);
    assert!(lab.db().with(|c| list_audit(c, Some("transcribe"), None)).unwrap().is_empty());
}

#[test]
fn a_missing_program_says_how_to_install_it() {
    let lab = lab(false, true, PermissionMode::Standard);
    let mut c = lab.mcp();
    let r = c.call_tool("transcribe", json!({"path": "talk.mp4"})).unwrap();
    let said = text(&r);
    assert!(r.is_error, "{said}");
    assert!(said.contains("Speech to text (whisper.cpp) is missing") && !said.contains("Speech model is missing"), "{said}");
    assert!(said.contains("`craftcrew deps install whisper`"), "{said}");
    assert_eq!(lab.events("error").len(), 1);
    assert_eq!(lab.files(), ["talk.mp4"]);

    // Neither is there: one sentence names both, and one command installs both.
    let lab = self::lab(false, false, PermissionMode::Standard);
    let r = lab.mcp().call_tool("transcribe", json!({"path": "talk.mp4"})).unwrap();
    let said = text(&r);
    assert!(said.contains("Speech to text (whisper.cpp) is missing; Speech model is missing"), "{said}");
    assert!(said.contains("`craftcrew deps install whisper whisper-model`"), "{said}");
}

#[test]
fn read_only_and_files_of_others_are_refused() {
    let lab_read = lab(true, true, PermissionMode::Read);
    let r = lab_read.mcp().call_tool("transcribe", json!({"path": "talk.mp4"})).unwrap();
    assert!(r.is_error && text(&r).contains("media tool `transcribe` writes a file, and the Read only mode allows only reading"), "{}", text(&r));
    assert_eq!(lab_read.files(), ["talk.mp4"]);
    assert!(!lab_read.tools.join("whisper.log").exists());

    let lab = lab(true, true, PermissionMode::Standard);
    let outside = lab.s.tmp.path().join("private.mp4");
    std::fs::write(&outside, "not the task's").unwrap();
    let mut c = lab.mcp();
    for (arguments, why) in [
        (json!({"path": outside}), "outside this task's folders and its material"),
        (json!({"path": "missing.mp4"}), "does not exist"),
        (json!({"path": "talk.mp4", "language": "the local one"}), "is not a language code"),
        (json!({"path": "talk.mp4", "name": "../up"}), "may hold only letters"),
        // Nothing was said in the recording.
        (json!({"path": "talk.mp4"}), "No speech was heard in"),
    ] {
        let r = c.call_tool("transcribe", arguments.clone()).unwrap();
        assert!(r.is_error && text(&r).contains(why), "{arguments}: {}", text(&r));
    }
    assert_eq!(lab.files(), ["talk.mp4"]);
    assert!(lab.events("file_written").is_empty());
}

//! The narrator end to end: `craftcrew tts …` through the daemon against `FakeEdge` and
//! `FakeElevenLabs` (never the real services), with stand-in `afconvert` / `afplay`; and the hub's
//! `narrate` / `narration_voices` for a task.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::fs;
use std::io::Write as _;
use std::os::unix::fs::PermissionsExt as _;
use std::process::{Output, Stdio};
use std::time::{Duration, Instant};

use common::Sandbox;
use craftcrew_core::db::Db;
use craftcrew_core::repo::{NewTask, insert_task, list_events};
use craftcrew_ipc::Client;
use craftcrew_proto::ipc::{AuditRecord, DoctorReport, Said, TtsPreview, TtsStatus};
use craftcrew_proto::{AgentKind, CraftApp, PermissionMode, TaskKind, TtsLanguage, TtsModel, TtsProvider, TtsVoice};
use craftcrew_testkit::{EDGE_HELLO_MP3, FakeEdge, FakeElevenLabs};
use serde_json::{Value, json};

const KEY: &str = FakeElevenLabs::KEY;
const RACHEL: &str = "21m00Tcm4TlvDq8ikWAM";

struct Lab {
    s: Sandbox,
    edge: FakeEdge,
    eleven: FakeElevenLabs,
}

fn lab() -> Lab {
    let s = Sandbox::new();
    let edge = FakeEdge::start().unwrap();
    let (_, eleven) = FakeElevenLabs::start().unwrap();
    s.ok(&["config", "set", "narration.edge.url", &edge.url()]);
    s.ok(&["config", "set", "narration.edge.voices_url", &edge.voices_url()]);
    s.ok(&["config", "set", "narration.elevenlabs.url", &eleven.url()]);
    Lab { s, edge, eleven }
}

impl Lab {
    fn json<T: serde::de::DeserializeOwned>(&self, args: &[&str]) -> T {
        serde_json::from_str(&self.s.ok(args)).unwrap()
    }

    /// `craftcrew tts key set` with `key` on stdin.
    fn set_key(&self, key: &str) -> Output {
        let mut child = self.s.command(&["tts", "key", "set"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        child.stdin.take().unwrap().write_all(format!("{key}\n").as_bytes()).unwrap();
        child.wait_with_output().unwrap()
    }

    fn client(&self) -> Client {
        Client::connect(&self.s.socket()).unwrap().with_timeout(Duration::from_secs(60))
    }

    fn audit(&self, action: &str) -> Vec<AuditRecord> {
        self.client().call("audit.list", &json!({"action": action})).unwrap()
    }

    fn file(&self, path: &str) -> String {
        fs::read_to_string(self.s.tmp.path().join(path)).unwrap_or_default()
    }

    /// `afplay.log` once it has `n` lines: the stand-in writes its line a moment after it starts.
    fn played(&self, n: usize) -> String {
        let started = Instant::now();
        loop {
            let log = self.file("afplay.log");
            if log.lines().count() >= n || started.elapsed() > Duration::from_secs(5) {
                return log;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

#[test]
fn edge_speaks_into_a_wav_with_subtitles_and_never_over_a_file() {
    let lab = lab();
    let said: Said = lab.json(&["tts", "say", "Hello world", "--json"]);
    let folder = lab.s.workspace().join("narration");
    assert_eq!(said.audio, folder.join("narration.wav"));
    assert_eq!(said.srt.as_deref(), Some(folder.join("narration.srt").as_path()));
    assert_eq!(
        (said.provider, said.voice.as_str(), said.language.as_deref(), said.chars),
        (TtsProvider::Edge, "en-US-AriaNeural", Some("en-US"), 11)
    );
    assert_eq!(said.note, None);
    // The stand-in afconvert copies its input: the WAV holds the MP3's bytes.
    assert_eq!(fs::read(&said.audio).unwrap(), EDGE_HELLO_MP3);
    assert!(!folder.join("narration.mp3").exists(), "the MP3 goes once it is a WAV");
    // The subtitle stays 0.2 s after the last word (heard until 1.05 s).
    assert_eq!(fs::read_to_string(said.srt.as_ref().unwrap()).unwrap(), "1\n00:00:00,100 --> 00:00:01,250\nHello world\n\n");
    // The words as Edge timed them, beside the subtitles.
    assert_eq!(said.words.as_deref(), Some(folder.join("narration.words.json").as_path()));
    let words: Value = serde_json::from_str(&fs::read_to_string(said.words.as_ref().unwrap()).unwrap()).unwrap();
    assert_eq!(words["language"], "en-US");
    assert_eq!(words["words"], json!([{"text": "Hello", "start_ms": 100, "end_ms": 500}, {"text": "world", "start_ms": 550, "end_ms": 1050}]));
    assert!(lab.file("afconvert.log").contains("-f WAVE -d LEI16 "), "{}", lab.file("afconvert.log"));

    let out = lab.s.ok(&["tts", "say", "Hello world", "--voice", "bs-BA-VesnaNeural"]);
    assert!(out.starts_with(&format!("{} (", folder.join("narration-2.wav").display())), "{out}");
    assert!(out.contains(&folder.join("narration-2.srt").display().to_string()), "{out}");
    assert!(out.contains(&folder.join("narration-2.words.json").display().to_string()), "{out}");
    assert_eq!(fs::read(folder.join("narration.wav")).unwrap(), EDGE_HELLO_MP3, "the first stays");
    let ssml = lab.edge.connections()[1].ssml().unwrap().to_owned();
    assert!(ssml.contains("xml:lang='bs-BA'"), "{ssml}");

    // A language without a voice picks one of its voices.
    let said: Said = lab.json(&["tts", "say", "Zdravo", "--language", "hr", "--out", lab.s.tmp.path().join("out").to_str().unwrap(), "--json"]);
    assert_eq!(said.voice, "hr-HR-GabrijelaNeural");
    assert_eq!(said.audio, lab.s.tmp.path().join("out/narration.wav"));

    let audit = lab.audit("narrate");
    assert_eq!(audit.len(), 3);
    assert_eq!(audit[0].details["provider"], "edge");
    assert_eq!(audit.iter().map(|a| a.details["chars"].as_u64().unwrap()).sum::<u64>(), 11 + 11 + 6);

    let e = lab.s.craftcrew(&["tts", "say", &"a".repeat(5001)]);
    assert!(!e.status.success());
    assert!(String::from_utf8_lossy(&e.stderr).contains("at most 5000 characters"), "{e:?}");
}

#[test]
fn without_afconvert_the_mp3_stays_with_a_note() {
    let lab = lab();
    fs::remove_file(lab.s.tmp.path().join("fake-afconvert")).unwrap();
    let said: Said = lab.json(&["tts", "say", "Hello world", "--json"]);
    assert_eq!(said.audio, lab.s.workspace().join("narration/narration.mp3"));
    assert_eq!(fs::read(&said.audio).unwrap(), EDGE_HELLO_MP3);
    assert!(!lab.s.workspace().join("narration/narration.wav").exists());
    let note = said.note.as_deref().unwrap();
    assert!(note.contains("MP3") && note.ends_with("(with FFmpeg installed, Settings › Media tools, it becomes a WAV)"), "{note}");
    assert_eq!(said.duration_ms, 100, "600 bytes at 48 kbit/s");
}

/// A lab whose daemon finds an FFmpeg through the dependency registry: the testkit's stand-in
/// that answers the registry's questions (the sandbox's default one does not, so the other tests
/// here go through `afconvert`).
fn lab_with_ffmpeg() -> (Lab, std::path::PathBuf) {
    let lab = lab();
    let tools = lab.s.tmp.path().join("media-tools");
    fs::create_dir_all(&tools).unwrap();
    let ffmpeg = craftcrew_testkit::fake_media::fake_ffmpeg(&tools).unwrap();
    let ffprobe = craftcrew_testkit::fake_media::fake_ffprobe(&tools).unwrap();
    lab.s.craftcrew(&["daemon", "--stop"]);
    let out = lab.s.command(&["daemon"]).env("CRAFTCREW_FFMPEG", ffmpeg).env("CRAFTCREW_FFPROBE", ffprobe).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    (lab, tools)
}

#[test]
fn with_ffmpeg_the_mp3_becomes_a_wav_without_afconvert() {
    let (lab, tools) = lab_with_ffmpeg();
    // afconvert is not there at all (as on Windows and Linux): FFmpeg makes the WAV.
    fs::remove_file(lab.s.tmp.path().join("fake-afconvert")).unwrap();
    let said: Said = lab.json(&["tts", "say", "Hello world", "--json"]);
    let folder = lab.s.workspace().join("narration");
    assert_eq!((said.audio.clone(), said.note.clone()), (folder.join("narration.wav"), None));
    assert!(!folder.join("narration.mp3").exists(), "the MP3 goes once it is a WAV");
    // The stand-in writes half a second of 16 kHz mono sound: a real WAV, its length read from it.
    assert_eq!(&fs::read(&said.audio).unwrap()[..4], b"RIFF");
    assert_eq!(said.duration_ms, 500);
    let log = fs::read_to_string(tools.join("ffmpeg.log")).unwrap();
    assert_eq!(
        log.trim(),
        format!(
            "-nostdin -hide_banner -loglevel error -n -i {} -vn -c:a pcm_s16le -f wav {}",
            folder.join("narration.mp3").display(),
            folder.join("narration.wav").display()
        )
    );
    assert_eq!(lab.file("afconvert.log"), "");
    // The words' file carries the length of the WAV.
    let words: Value = serde_json::from_str(&fs::read_to_string(said.words.as_ref().unwrap()).unwrap()).unwrap();
    assert_eq!(words["duration_ms"], 500);
}

#[test]
fn when_ffmpeg_fails_afconvert_makes_the_wav() {
    let (lab, tools) = lab_with_ffmpeg();
    fs::write(tools.join("ffmpeg-fails"), "").unwrap();
    let said: Said = lab.json(&["tts", "say", "Hello world", "--json"]);
    assert_eq!((said.audio.clone(), said.note), (lab.s.workspace().join("narration/narration.wav"), None));
    // The stand-in afconvert copies its input.
    assert_eq!(fs::read(&said.audio).unwrap(), EDGE_HELLO_MP3);
    assert!(fs::read_to_string(tools.join("ffmpeg.log")).unwrap().contains("-c:a pcm_s16le -f wav"));
    assert!(lab.file("afconvert.log").contains("-f WAVE -d LEI16 "));

    // Neither can: the MP3 stays, and since there is an FFmpeg the note does not ask to install one.
    fs::remove_file(lab.s.tmp.path().join("fake-afconvert")).unwrap();
    let said: Said = lab.json(&["tts", "say", "Hello world", "--json"]);
    assert_eq!(said.audio, lab.s.workspace().join("narration/narration-2.mp3"));
    let note = said.note.unwrap();
    assert!(note.contains("the narration is an MP3") && !note.contains("FFmpeg installed"), "{note}");
}

#[test]
fn the_elevenlabs_key_is_checked_kept_masked_and_never_shown() {
    let lab = lab();
    let status: TtsStatus = lab.json(&["tts", "status", "--json"]);
    assert!(!status.elevenlabs.key_set);
    assert_eq!(status.default_provider, TtsProvider::Edge);

    let wrong = "sk_wrong0key0that0must0never0show0beef";
    let out = lab.set_key(wrong);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("ElevenLabs refused the key"), "{out:?}");
    let key_file = lab.s.home().join("tokens/elevenlabs");
    assert!(!key_file.exists(), "a refused key is not saved");
    assert!(lab.audit("tts_key").is_empty());

    let out = lab.set_key(KEY);
    assert!(out.status.success(), "{out:?}");
    let masked = format!("sk_…{}", &KEY[KEY.len() - 4..]);
    assert!(String::from_utf8_lossy(&out.stdout).contains(&masked), "{out:?}");
    assert_eq!(fs::metadata(&key_file).unwrap().permissions().mode() & 0o777, 0o600);

    let text = lab.s.ok(&["tts", "status", "--json"]);
    let status: TtsStatus = serde_json::from_str(&text).unwrap();
    assert_eq!(status.elevenlabs.key_masked.as_deref(), Some(masked.as_str()));
    assert_eq!(status.elevenlabs.credits.as_ref().map(|c| (c.used, c.limit)), Some((12_345, 100_000)));

    lab.s.ok(&["config", "set", "narration.elevenlabs.voice", RACHEL]);
    let said: Said = lab.json(&["tts", "say", "Hi there.", "--provider", "elevenlabs", "--json"]);
    let wav = fs::read(&said.audio).unwrap();
    assert_eq!(&wav[..4], b"RIFF");
    assert_eq!(wav.len(), 44 + 48);
    assert_eq!(said.duration_ms, 1, "24 samples at 24 kHz");
    assert!(fs::read_to_string(said.srt.unwrap()).unwrap().contains("Hi there."));
    let post = lab.eleven.requests().into_iter().find(|r| r.method == "POST").unwrap();
    assert_eq!(post.json()["model_id"], "eleven_multilingual_v2");

    // No answer, audit record, log line or curl argument carries the key.
    let mut seen = vec![text, lab.s.ok(&["tts", "status"]), lab.s.ok(&["tts", "voices", "--provider", "elevenlabs", "--json"])];
    seen.push(serde_json::to_string(&lab.audit("tts_key")).unwrap());
    seen.push(lab.file("craftcrew-home/logs/daemon.log"));
    seen.push(lab.s.curl_log());
    for text in &seen {
        assert!(!text.contains(KEY) && !text.contains(wrong), "the key shows in: {text}");
    }
    let audit = lab.audit("tts_key");
    assert_eq!(audit.len(), 1);
    assert_eq!(audit[0].details, json!({"action": "set", "masked": masked}));

    assert!(!lab.s.craftcrew(&["tts", "key", "clear"]).status.success(), "asks first, and stdin is no terminal");
    lab.s.ok(&["tts", "key", "clear", "--yes"]);
    assert!(!key_file.exists());
    let status: TtsStatus = lab.json(&["tts", "status", "--json"]);
    assert!(!status.elevenlabs.key_set && status.elevenlabs.key_masked.is_none());
    assert_eq!(lab.audit("tts_key")[0].details, json!({"action": "clear"}));

    // The key is never an argument.
    assert!(!lab.s.craftcrew(&["tts", "key", "set", KEY]).status.success());
}

#[test]
fn voices_are_kept_a_day_and_filtered_by_language() {
    let lab = lab();
    let bosnian: Vec<TtsVoice> = lab.json(&["tts", "voices", "--provider", "edge", "--language", "bs", "--json"]);
    assert_eq!(bosnian.iter().map(|v| v.id.as_str()).collect::<Vec<_>>(), ["bs-BA-VesnaNeural"]);
    let all: Vec<TtsVoice> = lab.json(&["tts", "voices", "--json"]);
    assert_eq!(all.len(), 5);
    assert_eq!(lab.edge.http().requests().len(), 1, "the second list comes from the cache");
    assert!(lab.s.home().join("cache/tts/edge-voices.json").is_file());
    lab.s.ok(&["tts", "voices", "--refresh"]);
    assert_eq!(lab.edge.http().requests().len(), 2);

    let table = lab.s.ok(&["tts", "voices", "--language", "en-US"]);
    assert!(table.starts_with("ID "), "{table}");
    assert!(table.contains("en-US-AriaNeural  Aria  en-US     Female\n"), "{table}");
    assert!(lab.s.ok(&["tts", "languages"]).contains("bs-BA  Bosnian (Bosnia and Herzegovina)\n"));

    assert!(lab.set_key(KEY).status.success());
    // ElevenLabs: every voice speaks every language of the model, those that list it first.
    let ids = |voices: &[TtsVoice]| voices.iter().map(|v| v.id.clone()).collect::<Vec<_>>();
    let voices: Vec<TtsVoice> = lab.json(&["tts", "voices", "--provider", "elevenlabs", "--language", "bs", "--json"]);
    assert_eq!(ids(&voices), [RACHEL, "pNInz6obpgDQGcFmaJgB", "custom0001"]);
    let croatian: Vec<TtsVoice> = lab.json(&["tts", "voices", "--provider", "elevenlabs", "--language", "hr", "--json"]);
    assert_eq!(ids(&croatian), ["custom0001", RACHEL, "pNInz6obpgDQGcFmaJgB"]);
    let pages = |lab: &Lab| lab.eleven.requests().iter().filter(|r| r.path.starts_with("/v2/voices")).count();
    assert_eq!(pages(&lab), 2, "two pages, once");

    let languages: Vec<TtsLanguage> = lab.json(&["tts", "languages", "--provider", "elevenlabs", "--json"]);
    assert_eq!(languages.iter().map(|l| l.code.as_str()).collect::<Vec<_>>(), ["en", "hr", "de"]);
    let models: Vec<TtsModel> = lab.json(&["tts", "models", "--json"]);
    assert_eq!(models.len(), 2);

    // A new key is another account: its voices are asked again.
    assert!(lab.set_key(KEY).status.success());
    lab.s.ok(&["tts", "voices", "--provider", "elevenlabs"]);
    assert_eq!(pages(&lab), 4);
}

/// Process `pid` is gone (its waiting thread reaps it right after the kill).
fn gone(pid: &str) -> bool {
    let started = Instant::now();
    while started.elapsed() < Duration::from_secs(5) {
        if !std::process::Command::new("kill").args(["-0", pid]).stderr(Stdio::null()).status().unwrap().success() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    false
}

#[test]
fn previews_play_samples_and_stop_the_one_before() {
    let lab = lab();
    assert!(lab.set_key(KEY).status.success());
    let sample = format!("{}/samples/rachel.mp3", lab.eleven.url());
    let voices = json!({"voices": [{"voice_id": RACHEL, "name": "Rachel", "preview_url": sample}], "has_more": false});
    lab.eleven.respond("/v2/voices", 200, &voices.to_string());
    lab.eleven.respond("/samples/", 200, "sample bytes");

    let c = lab.client();
    let preview: TtsPreview = c.call("tts.preview", &json!({"provider": "elevenlabs", "voice": RACHEL})).unwrap();
    assert!(preview.sample);
    assert_eq!(fs::read_to_string(&preview.file).unwrap(), "sample bytes");
    assert!(!lab.eleven.requests().iter().any(|r| r.path.contains("text-to-speech")), "a sample spends no credits");
    lab.played(1);

    let preview: TtsPreview = c.call("tts.preview", &json!({"provider": "edge"})).unwrap();
    assert!(!preview.sample);
    let ssml = lab.edge.connections().last().unwrap().ssml().unwrap().to_owned();
    assert!(ssml.contains(">Hello, I will be the narrator of your video.<"), "{ssml}");
    let played = lab.played(2);
    let lines: Vec<&str> = played.lines().collect();
    assert_eq!(lines.len(), 2, "{played}");
    let (first, second) = (lines[0].split(' ').next().unwrap(), lines[1].split(' ').next().unwrap());
    assert!(lines[0].ends_with("sample.mp3"), "{played}");
    assert!(gone(first), "the new preview stopped the one before");

    let stopped: Value = c.call("tts.preview_stop", &Value::Null).unwrap();
    assert_eq!(stopped["stopped"], true);
    assert!(gone(second));

    let _: TtsPreview = c.call("tts.preview", &json!({"provider": "edge", "language": "bs-BA", "voice": "bs-BA-VesnaNeural"})).unwrap();
    let ssml = lab.edge.connections().last().unwrap().ssml().unwrap().to_owned();
    assert!(ssml.contains(">Zdravo, ja ću biti narator vašeg videa.<"), "{ssml}");
    let _: Value = c.call("tts.preview_stop", &Value::Null).unwrap();

    // A player that plays to its end is forgotten: stopping afterwards signals nothing (its
    // process id may be another process's by then).
    let script = lab.s.tmp.path().join("fake-afplay");
    let log = lab.s.tmp.path().join("afplay.log");
    fs::write(&script, format!("#!/bin/sh\necho \"$$ $*\" >> '{}'\nexit 0\n", log.display())).unwrap();
    // The preview stopped just above may not have written its line before it was stopped.
    std::thread::sleep(Duration::from_millis(300));
    let before = lab.file("afplay.log").lines().count();
    let _: TtsPreview = c.call("tts.preview", &json!({"provider": "edge"})).unwrap();
    let played = lab.played(before + 1);
    let ended = played.lines().last().unwrap().split(' ').next().unwrap().to_owned();
    assert!(gone(&ended), "the daemon reaped the player that ended");
    let stopped: Value = c.call("tts.preview_stop", &Value::Null).unwrap();
    assert_eq!(stopped["stopped"], false);
}

#[test]
fn doctor_shows_the_narrator() {
    let lab = lab();
    let report: DoctorReport = lab.json(&["doctor", "--json"]);
    assert_eq!(report.narration.edge_ok, None);
    assert!(!report.narration.elevenlabs_key_set);
    assert!(report.narration.afconvert && report.narration.afplay);
    lab.s.ok(&["tts", "say", "Hello"]);
    assert!(lab.set_key(KEY).status.success());
    let out = lab.s.ok(&["doctor"]);
    assert!(out.contains("\nNarrator\n  Edge TTS:    ✓ worked last time\n  ElevenLabs:  ✓ key set\n"), "{out}");
    assert!(out.contains("  afconvert:   ✓ found\n  afplay:      ✓ found\n"), "{out}");

    fs::remove_file(lab.s.tmp.path().join("fake-afplay")).unwrap();
    lab.s.ok(&["config", "set", "narration.edge.url", "ws://127.0.0.1:1/edge/v1"]);
    assert!(!lab.s.craftcrew(&["tts", "say", "Hello"]).status.success());
    let out = lab.s.ok(&["doctor"]);
    assert!(out.contains("  Edge TTS:    ✗ cannot reach the speech service: no connection to Edge TTS"), "{out}");
    assert!(out.contains("  afplay:      ✗ not found: voice previews cannot play\n"), "{out}");
}

/// A running agent task (the queue leaves it alone) for `hub.call`.
fn new_task(lab: &Lab, apps: &[CraftApp], permission: PermissionMode) -> String {
    let db = Db::open(lab.s.home().join("craftcrew.db")).unwrap();
    db.with(|c| {
        let t = insert_task(
            c,
            &NewTask {
                batch_id: None,
                kind: TaskKind::Agent,
                mode: None,
                apps: apps.to_vec(),
                agent: Some(AgentKind::Claude),
                permission,
                permission_source: Some("explicit".into()),
                prompt: "Make a promo video".into(),
                workdir: None,
                parent_task_id: None,
            },
        )?;
        craftcrew_core::repo::set_task_state(c, &t.id, craftcrew_proto::TaskState::Running)?;
        Ok(t.id)
    })
    .unwrap()
}

/// `hub.call` of the task: the result's text and whether it is an error.
fn hub(lab: &Lab, task: &str, name: &str, arguments: Value) -> (String, bool) {
    let r: Value = lab.client().call("hub.call", &json!({"task_id": task, "name": name, "arguments": arguments})).unwrap();
    let text = r["content"].as_array().unwrap().iter().filter_map(|c| c["text"].as_str()).collect::<Vec<_>>().join("\n");
    (text, r["isError"].as_bool().unwrap_or(false))
}

#[test]
fn the_hub_narrates_into_the_task_folder() {
    let lab = lab();
    let task = new_task(&lab, &[CraftApp::FilmCraft], PermissionMode::Standard);
    let folder = lab.s.workspace().join("tasks").join(&task);

    let (text, error) = hub(&lab, &task, "narrate", json!({"text": "Hello world", "name": "intro"}));
    assert!(!error, "{text}");
    let answer: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(answer["audio"], json!(folder.join("intro.wav")));
    assert_eq!(answer["srt"], json!(folder.join("intro.srt")));
    assert_eq!(answer["words"], json!(folder.join("intro.words.json")));
    assert_eq!(
        (answer["provider"].as_str(), answer["voice"].as_str(), answer["duration_s"].as_f64()),
        (Some("edge"), Some("en-US-AriaNeural"), Some(0.1))
    );
    assert_eq!(fs::read(folder.join("intro.wav")).unwrap(), EDGE_HELLO_MP3);
    assert!(folder.join("intro.srt").is_file());
    assert!(fs::read_to_string(folder.join("intro.words.json")).unwrap().contains("\"start_ms\": 550"));

    // The same name again: a new file next to it.
    let (text, _) = hub(&lab, &task, "narrate", json!({"text": "Hello world", "name": "intro"}));
    assert!(text.contains("intro-2.wav") && text.contains("intro-2.words.json"), "{text}");
    assert_eq!(fs::read(folder.join("intro.wav")).unwrap(), EDGE_HELLO_MP3);

    // The two clips' subtitles as one file for the cut, through the real hub.
    let clips = json!([{"srt": "intro.srt", "at_s": 0}, {"srt": folder.join("intro-2.srt"), "at_s": 4}]);
    let (text, error) = hub(&lab, &task, "captions_merge", json!({"clips": clips, "name": "cut"}));
    assert!(!error, "{text}");
    let merged: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(merged, json!({"srt": folder.join("cut.srt"), "subtitles": 2, "clips": 2, "end_s": 5.3}));
    assert_eq!(
        fs::read_to_string(folder.join("cut.srt")).unwrap(),
        "1\n00:00:00,100 --> 00:00:01,250\nHello world\n\n2\n00:00:04,100 --> 00:00:05,250\nHello world\n\n"
    );
    let (text, error) = hub(&lab, &task, "captions_merge", json!({"clips": [{"srt": "/etc/hosts.srt", "at_s": 0}]}));
    assert!(error && text.contains("clip 1:"), "{text}");

    // A voice by its exact name; the settings' voice otherwise.
    let (text, _) = hub(&lab, &task, "narrate", json!({"text": "Zdravo", "voice": "vesna"}));
    assert!(text.contains("\"voice\": \"bs-BA-VesnaNeural\""), "{text}");
    lab.s.ok(&["config", "set", "narration.edge.voice", "hr-HR-GabrijelaNeural"]);
    let (text, _) = hub(&lab, &task, "narrate", json!({"text": "Bok"}));
    assert!(text.contains("\"voice\": \"hr-HR-GabrijelaNeural\""), "{text}");

    let (text, error) = hub(&lab, &task, "narration_voices", json!({"language": "bs"}));
    assert!(!error, "{text}");
    let voices: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(voices["voices"][0]["id"], "bs-BA-VesnaNeural");
    assert_eq!(voices["total"], 1);

    // Files written and the audit, never the key.
    let db = Db::open(lab.s.home().join("craftcrew.db")).unwrap();
    let events: Vec<Value> = db.with(|c| list_events(c, &task, 0, None)).unwrap().into_iter().map(|e| e.payload).collect();
    let written: Vec<&str> = events.iter().filter(|e| e["type"] == "file_written").filter_map(|e| e["path"].as_str()).collect();
    assert!(
        written.contains(&folder.join("intro.wav").to_str().unwrap())
            && written.contains(&folder.join("intro.srt").to_str().unwrap())
            && written.contains(&folder.join("intro.words.json").to_str().unwrap())
            && written.contains(&folder.join("cut.srt").to_str().unwrap()),
        "{written:?}"
    );
    let audit = lab.audit("narrate");
    assert_eq!(audit.len(), 4);
    assert_eq!(audit[3].details["task"], json!(task));
    assert_eq!(audit[3].task_id.as_deref(), Some(task.as_str()));

    // ElevenLabs without a key: what to tell the user.
    let (text, error) = hub(&lab, &task, "narrate", json!({"text": "Hi", "provider": "elevenlabs"}));
    assert!(error);
    assert!(text.contains("ElevenLabs has no key: ask the user to add it in Settings › Narrator, or use provider edge."), "{text}");
    assert!(lab.set_key(KEY).status.success());
    let (text, _) = hub(&lab, &task, "narrate", json!({"text": "Hi", "provider": "elevenlabs", "voice": "Rachel", "speed": 1.2}));
    assert!(text.contains(&format!("\"voice\": \"{RACHEL}\"")), "{text}");
    let post = lab.eleven.requests().into_iter().find(|r| r.method == "POST").unwrap();
    assert_eq!(post.json()["voice_settings"]["speed"], 1.2);
    assert!(!serde_json::to_string(&lab.audit("narrate")).unwrap().contains(KEY));

    // Bad arguments: nothing is spoken.
    let spoken = lab.edge.connections().len();
    for args in [json!({"text": ""}), json!({"text": "Hi", "name": "../x"}), json!({"text": "Hi", "speed": 3})] {
        let (text, error) = hub(&lab, &task, "narrate", args.clone());
        assert!(error, "{args}: {text}");
    }
    assert_eq!(lab.edge.connections().len(), spoken);

    // A read-only task may list voices but not narrate.
    let read = new_task(&lab, &[CraftApp::FilmCraft], PermissionMode::Read);
    let (text, error) = hub(&lab, &read, "narrate", json!({"text": "Hi"}));
    assert!(error && text.contains("Narration writes a file, and the Read only mode allows only reading"), "{text}");
    assert!(!hub(&lab, &read, "narration_voices", json!({})).1);
}

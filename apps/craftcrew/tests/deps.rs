// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::path::Path;

use common::{Sandbox, sandbox_with_apps};
use craftcrew_proto::deps::DepProgress;
use craftcrew_proto::deps::{DepId, DepState, DepStatus};
use craftcrew_proto::ipc::DoctorReport;
use craftcrew_proto::ipc::Push;
use craftcrew_testkit::fake_deps::{FfmpegBuild, fake_brew, fake_ffmpeg, fake_program, fake_python};

/// `craftcrew args` with `env` laid over the sandbox's; the first call starts the daemon, which
/// keeps that environment. The sandbox's stand-in `ffmpeg` and `ffprobe` are left out: these tests
/// say themselves which programs the registry finds, and with none it finds none.
fn run(s: &Sandbox, args: &[&str], env: &[(&str, &Path)]) -> (bool, String, String) {
    let mut command = s.command(args);
    command.env_remove("CRAFTCREW_FFMPEG").env_remove("CRAFTCREW_FFPROBE");
    let out = command.envs(env.iter().map(|(k, v)| (*k, v.as_os_str()))).output().unwrap();
    (out.status.success(), String::from_utf8(out.stdout).unwrap(), String::from_utf8(out.stderr).unwrap())
}

/// The rows a `--json` command printed: the one JSON document on stdout, also when a required
/// row cannot be used and the command fails (the rows say which; the exit code says it failed).
fn rows(json: &str) -> Vec<DepStatus> {
    serde_json::from_str(json).unwrap_or_else(|e| panic!("stdout is not one JSON document of rows ({e}): {json}"))
}

fn row(rows: &[DepStatus], id: DepId) -> &DepStatus {
    rows.iter().find(|r| r.id == id).unwrap_or_else(|| panic!("no {id} row"))
}

#[test]
fn fake_programs_read_as_what_they_can_do() {
    let s = Sandbox::new();
    let bin = s.tmp.path().join("deps-bin");
    let ffmpeg = fake_ffmpeg(&bin, "9.1", FfmpegBuild::Plain).unwrap();
    let python = fake_python(&bin, "python3", "3.9.6").unwrap();
    let env = [("CRAFTCREW_FFMPEG", ffmpeg.as_path()), ("CRAFTCREW_PYTHON", python.as_path())];

    // Homebrew's plain build and the system's old Python: found, and not usable.
    let (ok, out, _) = run(&s, &["deps", "check", "--json"], &env);
    assert!(!ok, "required rows are not usable: exit 1");
    // With `--json` stdout is one document, the rows: they say what cannot be used, and nothing
    // follows them (an error object after them would be a second document).
    let found = rows(&out);
    let unusable: Vec<&str> = found.iter().filter(|r| !r.optional && !r.ok()).map(|r| r.id.as_str()).collect();
    assert_eq!(unusable, ["ffmpeg", "python", "ffmpeg-skill"]);
    // In words, the same failure names them on stderr.
    let (ok, _, err) = run(&s, &["deps", "check"], &env);
    assert!(!ok && err.contains("error: the media tools cannot run without: ffmpeg, python, ffmpeg-skill"), "{err}");
    // A name that is no row is wrong usage, as a JSON error with `--json`.
    let out = {
        let mut command = s.command(&["deps", "check", "imagemagick", "--json"]);
        command.output().unwrap()
    };
    assert_eq!(out.status.code(), Some(2));
    let error: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!((error["kind"].as_str(), error["exit_code"].as_u64()), (Some("usage"), Some(2)), "{error}");
    assert!(error["error"].as_str().unwrap().starts_with("unknown dependency \"imagemagick\""), "{error}");
    assert_eq!(s.craftcrew(&["deps", "install", "--json"]).status.code(), Some(2), "no row named and no --missing");
    let plain = row(&found, DepId::Ffmpeg);
    assert_eq!((plain.state, plain.version.as_deref(), plain.path.as_deref()), (DepState::Incomplete, Some("9.1"), ffmpeg.to_str()));
    assert_eq!(plain.lacking, ["drawtext", "subtitles", "vidstabdetect", "vidstabtransform"]);
    assert!(plain.problem.as_deref().unwrap().contains("drawtext, subtitles, vidstabdetect"), "{plain:?}");
    let old = row(&found, DepId::Python);
    assert_eq!((old.state, old.version.as_deref()), (DepState::TooOld, Some("3.9.6")));
    assert_eq!(found.iter().map(|r| r.id).collect::<Vec<_>>().first(), Some(&DepId::Ffmpeg), "registry order");

    // The table says the same, with what to do.
    let (_, text, _) = run(&s, &["deps"], &[]);
    assert!(text.contains("FFmpeg (full build)             ✗ 9.1 (incomplete)  "), "{text}");
    assert!(text.contains("this build has no drawtext, subtitles, vidstabdetect, vidstabtransform"), "{text}");
    assert!(text.contains("Python                          ✗ 3.9.6 (too old)  "), "{text}");
    assert!(text.contains("Speech model                    – missing · optional\n"), "{text}");

    // The full build and a new Python in the same places: `deps check` looks again.
    fake_ffmpeg(&bin, "9.1", FfmpegBuild::Full).unwrap();
    fake_python(&bin, "python3", "3.12.4").unwrap();
    let (_, out, _) = run(&s, &["deps", "check", "ffmpeg", "python", "--json"], &[]);
    let found = rows(&out);
    assert_eq!(found.len(), 2, "only the rows named");
    let full = row(&found, DepId::Ffmpeg);
    assert_eq!((full.state, full.lacking.len(), full.recipe.is_none(), full.problem.is_none()), (DepState::Ok, 0, true, true));
    assert_eq!((row(&found, DepId::Python).state, row(&found, DepId::Python).version.as_deref()), (DepState::Ok, Some("3.12.4")));

    // FFmpeg 5.1 (Debian 12) is refused whatever it was built with.
    fake_ffmpeg(&bin, "5.1.6-0+deb12u1", FfmpegBuild::Full).unwrap();
    let (_, out, _) = run(&s, &["deps", "check", "ffmpeg", "--json"], &[]);
    let found = rows(&out);
    let old = row(&found, DepId::Ffmpeg);
    assert_eq!((old.state, old.version.as_deref()), (DepState::TooOld, Some("5.1.6-0+deb12u1")));
    assert!(old.problem.as_deref().unwrap().contains("older than 6.1"));

    let (ok, _, err) = run(&s, &["deps", "check", "imagemagick"], &[]);
    assert!(!ok && err.contains("unknown dependency \"imagemagick\""), "{err}");
}

#[test]
fn a_daemon_with_a_dock_path_finds_the_keg_only_build() {
    let s = Sandbox::new();
    // A Homebrew prefix: the plain `ffmpeg` in its `bin`, `ffmpeg-full` keg-only under `opt`.
    let prefix = s.tmp.path().join("homebrew");
    let brew = fake_program(&prefix.join("bin"), "brew", "echo 'Homebrew 7.0.20'").unwrap();
    fake_ffmpeg(&prefix.join("bin"), "9.1", FfmpegBuild::Plain).unwrap();
    let full = fake_ffmpeg(&prefix.join("opt/ffmpeg-full/bin"), "9.1", FfmpegBuild::Full).unwrap();
    // What a daemon started from the Dock has: no Homebrew folder at all on PATH.
    let env = [("PATH", Path::new("/usr/bin:/bin")), ("CRAFTCREW_BREW", brew.as_path())];
    let (_, out, err) = run(&s, &["deps", "check", "ffmpeg", "homebrew", "--deep", "--json"], &env);
    let found = rows(&out);
    let ffmpeg = row(&found, DepId::Ffmpeg);
    assert_eq!((ffmpeg.state, ffmpeg.path.as_deref()), (DepState::Ok, full.to_str()), "{err}");
    // Homebrew is a row on macOS only.
    if cfg!(target_os = "macos") {
        let homebrew = row(&found, DepId::Homebrew);
        assert_eq!((homebrew.state, homebrew.version.as_deref(), homebrew.deep), (DepState::Ok, Some("7.0.20"), true));
    }
}

#[test]
fn doctor_has_a_media_tools_part() {
    let s = Sandbox::new();
    let bin = s.tmp.path().join("deps-bin");
    let ffmpeg = fake_ffmpeg(&bin, "9.1", FfmpegBuild::Full).unwrap();
    let env = [("CRAFTCREW_FFMPEG", ffmpeg.as_path())];
    let (_, out, _) = run(&s, &["doctor", "--json"], &env);
    let report: DoctorReport = serde_json::from_str(&out).unwrap();
    assert_eq!(
        report.deps.iter().map(|r| r.id).collect::<Vec<_>>(),
        DepId::ALL.iter().copied().filter(|id| cfg!(target_os = "macos") || *id != DepId::Homebrew).collect::<Vec<_>>()
    );
    assert_eq!(row(&report.deps, DepId::Ffmpeg).state, DepState::Ok);
    assert_eq!(row(&report.deps, DepId::Python).state, DepState::Missing, "nothing of this machine is searched in a test");
    assert_eq!(
        row(&report.deps, DepId::FfmpegSkill).recipe.as_ref().unwrap().command.as_deref(),
        Some("https://registry.npmjs.org/ffmpeg-skill/-/ffmpeg-skill-4.40.11.tgz")
    );

    let (_, text, _) = run(&s, &["doctor"], &[]);
    let media = text.split("\nMedia tools\n").nth(1).unwrap_or_else(|| panic!("no Media tools part: {text}"));
    assert!(media.starts_with("  FFmpeg (full build)             ✓ 9.1  "), "{text}");
    assert!(media.contains("  Python                          ✗ missing\n"), "{text}");
    assert!(text.find("\nNarrator\n").unwrap() < text.find("\nMedia tools\n").unwrap());
    assert!(text.find("\nMedia tools\n").unwrap() < text.find("\nUpdates\n").unwrap());
}

/// The `dep_install` rows of the audit.
fn audit_rows(s: &Sandbox) -> Vec<serde_json::Value> {
    let (_, out, _) = run(s, &["audit", "--json", "--limit", "50"], &[]);
    let all: Vec<serde_json::Value> = serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {out}"));
    all.into_iter().filter(|r| r["action"] == "dep_install").collect()
}

// The recipes that go through Homebrew are macOS's.
#[cfg(target_os = "macos")]
#[test]
fn a_fake_brew_installs_ffmpeg_after_the_plan_is_agreed_to() {
    let s = Sandbox::new();
    let prefix = s.tmp.path().join("homebrew");
    let brew = fake_brew(&prefix).unwrap();
    let env = [("CRAFTCREW_BREW", brew.as_path())];
    let brew_log = || std::fs::read_to_string(prefix.join("brew.log")).unwrap_or_default();

    let (_, text, _) = run(&s, &["deps"], &env);
    assert!(text.contains("FFmpeg (full build)             ✗ missing\n"), "{text}");
    assert!(text.contains("To install: brew install ffmpeg-full (about 60 MB"), "{text}");

    // The plan is shown and one question asked; without an answer nothing runs.
    let (ok, out, err) = run(&s, &["deps", "install", "ffmpeg"], &[]);
    assert!(!ok && err.contains("confirmation needed: run it in a terminal or add --yes"), "{err}");
    assert!(out.starts_with("Media tools: what will be done\n  1. Install FFmpeg (full build): `brew install ffmpeg-full` (about 60 MB"), "{out}");
    let (ok, out, _) = run(&s, &["deps", "install", "ffmpeg", "--json"], &[]);
    let plan: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert!(ok && plan["plan"]["commands"] == serde_json::json!(["brew install ffmpeg-full"]) && plan.get("installed").is_none(), "{out}");
    assert_eq!(brew_log(), "", "nothing ran before the install was agreed to");
    assert!(audit_rows(&s).is_empty());

    // A subscribed client (the desktop app) hears each step.
    let client = craftcrew_ipc::Client::connect(&s.socket()).unwrap();
    let pushes = client.subscribe().unwrap();
    let (ok, out, err) = run(&s, &["deps", "install", "ffmpeg", "--yes"], &[]);
    assert!(ok, "{out}{err}");
    let full = prefix.join("opt/ffmpeg-full/bin/ffmpeg");
    assert!(out.contains(&format!("✓ FFmpeg (full build) 9.1: installed ({})\n", full.display())), "{out}");
    assert!(out.contains("] ffmpeg: Installing FFmpeg (full build): brew install ffmpeg-full\n"), "the steps as they happen: {out}");
    let steps: Vec<DepProgress> = pushes.try_iter().filter_map(|p| if let Push::Dep(p) = p { Some(p) } else { None }).collect();
    assert!(steps.len() >= 2 && steps.iter().all(|p| p.id == DepId::Ffmpeg && p.total == 1), "{steps:?}");
    assert_eq!(steps.last().map(|p| (p.step.as_str(), p.done)), Some(("FFmpeg (full build) is installed", 1)));
    assert_eq!(brew_log(), "install ffmpeg-full\n");

    let audit = audit_rows(&s);
    assert_eq!(audit.len(), 1, "{audit:?}");
    let details = &audit[0]["details"];
    assert_eq!(
        (details["id"].as_str(), details["command"].as_str(), details["success"].as_bool()),
        (Some("ffmpeg"), Some("brew install ffmpeg-full"), Some(true))
    );
    let log = s.home().join("logs/deps/ffmpeg-install.log");
    assert_eq!(details["log"].as_str(), log.to_str());
    assert!(std::fs::read_to_string(&log).unwrap().contains("==> Pouring ffmpeg-full"));

    let (_, out, _) = run(&s, &["deps", "check", "ffmpeg", "--json"], &[]);
    let found = rows(&out);
    assert_eq!((row(&found, DepId::Ffmpeg).state, row(&found, DepId::Ffmpeg).path.as_deref()), (DepState::Ok, full.to_str()));
    // Asked again, there is nothing to do and nothing runs.
    let (ok, out, _) = run(&s, &["deps", "install", "ffmpeg", "--yes"], &[]);
    assert!(ok && out.contains("Note: FFmpeg (full build) is already there (9.1).") && out.ends_with("Nothing to install.\n"), "{out}");
    assert_eq!(brew_log(), "install ffmpeg-full\n");

    // An installer that fails: its last lines, the row as it was.
    std::fs::write(prefix.join("fail"), "").unwrap();
    let (ok, out, err) = run(&s, &["deps", "install", "whisper", "--yes"], &[]);
    assert!(!ok && err.contains("not installed: whisper"), "{err}");
    assert!(out.contains("✗ Speech to text (whisper.cpp): `brew install whisper-cpp` failed (its output: "), "{out}");
    assert!(out.contains("    Error: whisper-cpp: no bottle available!\n"), "{out}");
    let (_, out, _) = run(&s, &["deps", "check", "whisper", "--json"], &[]);
    assert_eq!(row(&rows(&out), DepId::Whisper).state, DepState::Missing);
    assert_eq!(audit_rows(&s).len(), 2);
}

#[cfg(target_os = "macos")]
#[test]
fn without_homebrew_the_plan_says_so_and_opens_nothing() {
    let s = Sandbox::new();
    // A stand-in terminal: it only notes the command it was given.
    let opened = s.tmp.path().join("terminal.log");
    let terminal = fake_program(&s.tmp.path().join("term"), "terminal", &format!("echo \"$1\" >> '{}'", opened.display())).unwrap();
    let env = [("CRAFTCREW_TERMINAL", terminal.as_path())];
    let (ok, out, err) = run(&s, &["deps", "install", "ffmpeg", "--yes"], &env);
    assert!(!ok && err.contains("nothing can be installed from here for: ffmpeg"), "{err}");
    assert!(out.contains("Note: FFmpeg (full build) needs Homebrew, which is not installed, so nothing is installed for it."), "{out}");
    assert!(out.contains("`craftcrew deps install homebrew` opens Homebrew's own installer in a terminal window."), "{out}");
    assert!(!opened.exists(), "no installer is opened for a row that was not asked for");
    assert!(audit_rows(&s).is_empty());

    // Asked for by name: the plan says a terminal opens, and only `deps install` opens it.
    let (_, out, _) = run(&s, &["deps", "install", "homebrew", "--json"], &[]);
    let plan: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!((plan["plan"]["opens_terminal"].as_bool(), plan["plan"]["needs_admin"].as_bool()), (Some(true), Some(true)));
    assert!(!opened.exists());
    let (ok, out, err) = run(&s, &["deps", "install", "homebrew", "ffmpeg", "--yes"], &[]);
    assert!(ok, "{out}{err}");
    assert!(out.contains("Note: FFmpeg (full build) comes after Homebrew"), "{out}");
    assert!(out.contains("→ Homebrew: a terminal window was opened. Finish there, then run `craftcrew deps check homebrew`.\n"), "{out}");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while !opened.exists() && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let command = std::fs::read_to_string(&opened).unwrap();
    assert!(command.contains("https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh"), "{command}");
    assert_eq!(command.lines().count(), 1);
    assert_eq!(audit_rows(&s)[0]["details"]["opened_terminal"].as_bool(), Some(true));
}

#[test]
fn a_download_with_the_wrong_checksum_unpacks_nothing() {
    let s = Sandbox::new();
    // A `curl` that "downloads" something else than the pinned tool pack.
    let curl = fake_program(
        &s.tmp.path().join("net"),
        "curl",
        "while [ $# -gt 0 ]; do if [ \"$1\" = \"-o\" ]; then shift; out=\"$1\"; fi; shift; done\necho 'not the tool pack' > \"$out\"",
    )
    .unwrap();
    let env = [("CRAFTCREW_CURL", curl.as_path())];
    let (ok, out, err) = run(&s, &["deps", "install", "ffmpeg-skill", "--yes"], &env);
    assert!(!ok && err.contains("not installed: ffmpeg-skill"), "{err}");
    assert!(out.contains("1. Download Media tool pack (ffmpeg-skill) from https://registry.npmjs.org/ffmpeg-skill/-/ffmpeg-skill-4.40.11.tgz (1.3 MB download, 3.9 MB on disk), check its SHA-256 (1c4d1d681315…)"), "{out}");
    assert!(out.contains("is not the file CraftCrew expects (SHA-256 ") && out.contains("nothing was unpacked"), "{out}");
    assert!(!s.home().join("tools").exists(), "nothing under ~/.craftcrew/tools");
    let (_, out, _) = run(&s, &["deps", "check", "ffmpeg-skill", "--json"], &[]);
    assert_eq!(row(&rows(&out), DepId::FfmpegSkill).state, DepState::Missing);
    assert_eq!(audit_rows(&s)[0]["details"]["success"].as_bool(), Some(false));
}

#[test]
fn the_users_own_copy_of_the_tool_pack_is_named_in_the_settings() {
    let s = Sandbox::new();
    let own = s.tmp.path().join("skills/ffmpeg-skill");
    std::fs::create_dir_all(own.join("mcp")).unwrap();
    std::fs::write(own.join("mcp/server.py"), "").unwrap();
    std::fs::write(own.join("package.json"), r#"{"name":"ffmpeg-skill","version":"4.40.11"}"#).unwrap();
    let (_, out, _) = run(&s, &["deps", "check", "ffmpeg-skill", "--json"], &[]);
    assert_eq!(row(&rows(&out), DepId::FfmpegSkill).state, DepState::Missing);
    // `~` is the home folder, which is the sandbox's here.
    s.ok(&["config", "set", "media.skill_dir", "~/skills/ffmpeg-skill"]);
    assert!(s.config().contains("[media]\n"), "{}", s.config());
    let (_, out, _) = run(&s, &["deps", "check", "ffmpeg-skill", "--json"], &[]);
    let found = rows(&out);
    let skill = row(&found, DepId::FfmpegSkill);
    assert_eq!(
        (skill.state, skill.version.as_deref(), skill.path.as_deref(), skill.problem.as_deref()),
        (DepState::Ok, Some("4.40.11"), own.to_str(), None)
    );
    // A folder that is not the tool pack is said, not silently replaced by the pinned one.
    s.ok(&["config", "set", "media.skill_dir", "~/skills"]);
    let (_, out, _) = run(&s, &["deps", "check", "ffmpeg-skill", "--json"], &[]);
    let found = rows(&out);
    assert_eq!(row(&found, DepId::FfmpegSkill).state, DepState::Missing);
    assert!(row(&found, DepId::FfmpegSkill).problem.as_deref().unwrap().contains("has no mcp/server.py"));
}

/// A sandbox with VectorCraft installed and the daemon started with `env` (and none of the
/// sandbox's stand-in media programs).
fn with_an_app(env: &[(&str, &Path)]) -> (Sandbox, craftcrew_ipc::Client) {
    let (s, dir, _) = sandbox_with_apps();
    craftcrew_testkit::make_fake_app_bundle(&dir, craftcrew_proto::CraftApp::VectorCraft, "0.9.0").unwrap();
    s.craftcrew(&["daemon", "--stop"]);
    let (ok, _, err) = run(&s, &["daemon"], env);
    assert!(ok, "{err}");
    let client = craftcrew_ipc::Client::connect(&s.socket()).unwrap().with_timeout(std::time::Duration::from_secs(60));
    (s, client)
}

#[test]
fn a_message_whose_skill_needs_the_media_tools_says_what_is_missing_before_its_agent_starts() {
    use craftcrew_proto::TaskState;
    use craftcrew_proto::ipc::SessionSent;
    use serde_json::json;
    // Nothing of the media tools is on this computer.
    let (s, c) = with_an_app(&[]);
    let sent: SessionSent = c.call("sessions.send", &json!({"prompt": "Cut the pauses out of the interview", "skills": ["video-editing"]})).unwrap();
    // Said in the answer to the message itself, with its task still waiting for its turn.
    assert_eq!(sent.task.state, TaskState::Queued);
    assert_eq!(sent.missing_deps, [DepId::Ffmpeg, DepId::Python, DepId::FfmpegSkill, DepId::Whisper, DepId::WhisperModel]);
    assert_eq!(
        sent.warnings,
        ["the skill video-editing needs the media tools and speech to text, and on this computer FFmpeg (full build) is missing, \
          Python is missing, Media tool pack (ffmpeg-skill) is missing, Speech to text (whisper.cpp) is missing, Speech model is missing: \
          the agent cannot cut, caption or export a video, or get the words of a recording, until that is installed. \
          Install it in Settings › Media tools, or with `craftcrew deps install ffmpeg python ffmpeg-skill whisper whisper-model`."]
    );
    // A skill that works from the words of a recording needs speech to text (and FFmpeg for the sound).
    let captions: SessionSent = c.call("sessions.send", &json!({"prompt": "Caption the interview", "skills": ["captions"]})).unwrap();
    assert_eq!((captions.task.state, &captions.missing_deps[..]), (TaskState::Queued, &[DepId::Ffmpeg, DepId::Whisper, DepId::WhisperModel][..]));
    assert!(
        captions
            .warnings
            .iter()
            .any(|w| w.starts_with("the skill captions needs speech to text, and on this computer FFmpeg (full build) is missing")
                && w.contains("the agent cannot get the words of a recording with `transcribe` until that is installed")
                && w.ends_with("`craftcrew deps install ffmpeg whisper whisper-model`.")),
        "{:?}",
        captions.warnings
    );
    // One that names `transcribe` for a case only is not warned.
    let voice: SessionSent = c.call("sessions.send", &json!({"prompt": "Write the narration", "skills": ["voice-over"]})).unwrap();
    assert!(voice.missing_deps.is_empty(), "{:?}", voice.warnings);
    // A template that names the skill says the same; a message that needs none of it says nothing.
    let by_template: SessionSent =
        c.call("sessions.send", &json!({"prompt": "Check the export", "template": "edit-delivery-check-and-fix"})).unwrap();
    assert_eq!(by_template.missing_deps, sent.missing_deps);
    assert!(
        by_template.warnings.iter().any(|w| w.starts_with("the skill video-editing needs the media tools and speech to text")),
        "{:?}",
        by_template.warnings
    );
    let plain: SessionSent = c.call("sessions.send", &json!({"prompt": "Draw a logo", "skills": ["typography"]})).unwrap();
    assert!(plain.warnings.is_empty() && plain.missing_deps.is_empty(), "{:?}", plain.warnings);
    // Talk starts no work: nothing to warn of.
    let talk: SessionSent = c.call("sessions.send", &json!({"prompt": "How would you cut it?", "skills": ["video-editing"], "talk": true})).unwrap();
    assert!(talk.missing_deps.is_empty(), "{:?}", talk.warnings);
    // The terminal says it too.
    let (ok, _, err) = run(&s, &["session", "send", "Trim the start", "--skills", "video-editing", "--agent", "claude", "--detach"], &[]);
    assert!(ok && err.contains("craftcrew deps install ffmpeg python ffmpeg-skill whisper whisper-model"), "{err}");

    // With the media tools in place only speech to text is asked for, by every skill that needs it.
    let probe = Sandbox::new();
    let bin = probe.tmp.path().join("deps-bin");
    let ffmpeg = fake_ffmpeg(&bin, "9.1", FfmpegBuild::Full).unwrap();
    let python = fake_python(&bin, "python3", "3.12.4").unwrap();
    let pack = probe.tmp.path().join("ffmpeg-skill");
    std::fs::create_dir_all(pack.join("mcp")).unwrap();
    std::fs::write(pack.join("mcp/server.py"), "").unwrap();
    std::fs::write(pack.join("package.json"), r#"{"name":"ffmpeg-skill","version":"4.40.11"}"#).unwrap();
    let env = [("CRAFTCREW_FFMPEG", ffmpeg.as_path()), ("CRAFTCREW_PYTHON", python.as_path()), ("CRAFTCREW_FFMPEG_SKILL", pack.as_path())];
    let (_s, c) = with_an_app(&env);
    let sent: SessionSent =
        c.call("sessions.send", &json!({"prompt": "Cut the pauses out of the interview", "skills": ["video-editing", "talking-head-edit"]})).unwrap();
    assert_eq!(sent.missing_deps, [DepId::Whisper, DepId::WhisperModel]);
    assert_eq!(
        sent.warnings,
        ["the skills video-editing, talking-head-edit need speech to text, and on this computer Speech to text (whisper.cpp) is missing, \
          Speech model is missing: the agent cannot get the words of a recording with `transcribe` until that is installed. \
          Install it in Settings › Media tools, or with `craftcrew deps install whisper whisper-model`."]
    );
    // With speech to text in place too there is nothing to say.
    let whisper = craftcrew_testkit::fake_media::fake_whisper(&bin).unwrap();
    let model = probe.tmp.path().join("ggml-base.bin");
    std::fs::write(&model, "not really a model").unwrap();
    let env = [env.as_slice(), &[("CRAFTCREW_WHISPER", whisper.as_path()), ("CRAFTCREW_WHISPER_MODEL", model.as_path())]].concat();
    let (_s, c) = with_an_app(&env);
    for skills in [json!(["video-editing"]), json!(["captions", "shorts-cutdowns", "youtube-package", "broll-cutaways", "talking-head-edit"])] {
        let sent: SessionSent = c.call("sessions.send", &json!({"prompt": "Cut the pauses out of the interview", "skills": skills})).unwrap();
        assert!(sent.warnings.is_empty() && sent.missing_deps.is_empty(), "{skills}: {:?}", sent.warnings);
    }
    drop(probe);
}

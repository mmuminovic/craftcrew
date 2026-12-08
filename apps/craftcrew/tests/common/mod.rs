// Shared by the integration tests; not every test file uses every helper.
#![allow(dead_code, clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

pub const BIN: &str = env!("CARGO_BIN_EXE_craftcrew");

/// How long the sandbox's daemon waits for an app it asked to quit (`CRAFTCREW_STOP_TIMEOUT_MS`).
pub const STOP_TIMEOUT_MS: &str = "1500";

/// The variables of the test's own environment that a `craftcrew` of the sandbox still sees; every
/// other one is dropped ([`Sandbox::command`]): the temp folder, who and where the user is for the
/// system's own programs, and what a coverage run or a backtrace needs. Not `PATH`, `HOME` or
/// `NVM_DIR` (the installed agent CLIs are found through them), no proxy, no key, no `CRAFTCREW_*`
/// or `FAKE_*` of the person running the tests.
pub const PASSED_ON: &[&str] =
    &["TMPDIR", "TMP", "TEMP", "USER", "LOGNAME", "LANG", "LC_ALL", "LC_CTYPE", "TZ", "SystemRoot", "LLVM_PROFILE_FILE", "RUST_BACKTRACE"];

/// Set empty by [`Sandbox::env`], for a caller that lays it over its own environment instead of
/// starting from an empty one (`StdioClient::start`, a shell): through `NVM_DIR` the installed
/// `codex` was found, and with a proxy variable a request to a stand-in service on this machine
/// goes to the user's proxy. Keys need no line: an agent's environment never has them
/// (`craftcrew_agents::env`).
pub const EMPTIED: &[&str] = &["NVM_DIR", "http_proxy", "https_proxy", "all_proxy", "HTTP_PROXY", "HTTPS_PROXY", "ALL_PROXY"];

/// `craftcrew` with `HOME`, `CRAFTCREW_HOME` and `CRAFTCREW_WORKSPACE` in a temporary folder: never
/// the user's real `~/.craftcrew` or `~/CraftCrew`. `claude` and `codex` on `PATH` are
/// `fake-agent`, signed in as [`Sandbox::set_fake_auth`] says (the subscription by default),
/// so no test reaches the real CLIs. `osascript` and `launchctl` are stand-ins
/// that only record (and quit fake apps), so no test touches a real app or the session; `curl`
/// records its calls; `afconvert` copies and `afplay` only records (no sound). On drop the daemon is stopped and fake apps started from the sandbox are
/// killed.
pub struct Sandbox {
    pub tmp: tempfile::TempDir,
    osascript: PathBuf,
    launchctl: PathBuf,
    curl: PathBuf,
    afconvert: PathBuf,
    afplay: PathBuf,
    ffmpeg: PathBuf,
    ffprobe: PathBuf,
}

impl Sandbox {
    pub fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let osascript = craftcrew_testkit::fake_osascript(tmp.path()).unwrap();
        let launchctl = craftcrew_testkit::fake_launchctl(tmp.path()).unwrap();
        let curl = craftcrew_testkit::fake_curl(tmp.path()).unwrap();
        let afconvert = craftcrew_testkit::fake_afconvert(tmp.path()).unwrap();
        let afplay = craftcrew_testkit::fake_afplay(tmp.path()).unwrap();
        // Stand-ins too, for a test to give its daemon (`ffmpeg_env`): a test of media work never
        // needs (or runs) an installed ffmpeg.
        let media = tmp.path().join("media-bin");
        fs::create_dir_all(&media).unwrap();
        let ffmpeg = craftcrew_testkit::fake_ffmpeg(&media).unwrap();
        let ffprobe = craftcrew_testkit::fake_ffprobe(&media).unwrap();
        // CraftCrew's own update asks who signed an app: never the real `codesign`.
        craftcrew_testkit::fake_codesign(tmp.path()).unwrap();
        craftcrew_testkit::link_fake_agents(&tmp.path().join("agents-bin")).unwrap();
        Self { tmp, osascript, launchctl, curl, afconvert, afplay, ffmpeg, ffprobe }
    }

    /// How the fake `claude` / `codex` are signed in from now on, also for a daemon that already
    /// runs: `subscription`, `api` or `none` for both, or lines `claude=…` / `codex=…`.
    pub fn set_fake_auth(&self, state: &str) {
        fs::write(self.tmp.path().join("fake-auth"), state).unwrap();
    }

    /// Every call the fake agents got, one JSON object each.
    pub fn agent_calls(&self) -> Vec<serde_json::Value> {
        let log = fs::read_to_string(self.tmp.path().join("agents.jsonl")).unwrap_or_default();
        log.lines().map(|l| serde_json::from_str(l).unwrap()).collect()
    }

    /// What the stand-in `osascript` / `launchctl` were asked.
    pub fn osascript_log(&self) -> String {
        fs::read_to_string(self.tmp.path().join("osascript.log")).unwrap_or_default()
    }

    /// `CRAFTCREW_FFMPEG` and `CRAFTCREW_FFPROBE` for a `craftcrew` (or the daemon) that should have
    /// FFmpeg: the sandbox's stand-ins, which the dependency registry reads as a full build of
    /// FFmpeg 9.1 (`craftcrew_testkit::FakeFfmpeg`). A sandbox has no FFmpeg unless a test gives
    /// it one (`s.command(&["daemon"]).envs(s.ffmpeg_env())`): the narrator then converts with
    /// `afconvert`, and the media tools say what is missing, as on a machine without it.
    pub fn ffmpeg_env(&self) -> [(String, String); 2] {
        [("CRAFTCREW_FFMPEG".into(), self.ffmpeg.display().to_string()), ("CRAFTCREW_FFPROBE".into(), self.ffprobe.display().to_string())]
    }

    /// The folder of the stand-in `ffmpeg` and `ffprobe` ([`Sandbox::ffmpeg_env`]),
    /// with their logs and what a test scripts for them (`craftcrew_testkit::media::fail_next`).
    pub fn media_bin(&self) -> PathBuf {
        self.tmp.path().join("media-bin")
    }

    /// Every run of the stand-in `ffmpeg`, its arguments.
    pub fn ffmpeg_calls(&self) -> Vec<Vec<String>> {
        craftcrew_testkit::media::media_calls(&self.media_bin().join("ffmpeg.calls"))
    }

    /// Every run of the stand-in `ffprobe`, its arguments.
    pub fn ffprobe_calls(&self) -> Vec<Vec<String>> {
        craftcrew_testkit::media::media_calls(&self.media_bin().join("ffprobe.calls"))
    }

    /// One line per `curl` run.
    pub fn curl_log(&self) -> String {
        fs::read_to_string(self.tmp.path().join("curl.log")).unwrap_or_default()
    }

    pub fn launchctl_log(&self) -> String {
        fs::read_to_string(self.tmp.path().join("launchctl.log")).unwrap_or_default()
    }

    pub fn home(&self) -> PathBuf {
        self.tmp.path().join("craftcrew-home")
    }

    pub fn workspace(&self) -> PathBuf {
        self.tmp.path().join("workspace")
    }

    pub fn socket(&self) -> PathBuf {
        self.home().join("craftcrew.sock")
    }

    pub fn config(&self) -> String {
        fs::read_to_string(self.home().join("config.toml")).unwrap()
    }

    /// The environment every `craftcrew` of the sandbox runs with (and the daemon it starts).
    pub fn env(&self) -> Vec<(String, String)> {
        let path = |p: &std::path::Path| p.display().to_string();
        let mut env: Vec<(String, String)> = vec![
            ("HOME".into(), path(self.tmp.path())),
            ("CRAFTCREW_HOME".into(), path(&self.home())),
            ("CRAFTCREW_WORKSPACE".into(), path(&self.workspace())),
            ("CRAFTCREW_OSASCRIPT".into(), path(&self.osascript)),
            ("CRAFTCREW_LAUNCHCTL".into(), path(&self.launchctl)),
            ("CRAFTCREW_CURL".into(), path(&self.curl)),
            ("CRAFTCREW_AFCONVERT".into(), path(&self.afconvert)),
            ("CRAFTCREW_AFPLAY".into(), path(&self.afplay)),
            ("CRAFTCREW_CODESIGN".into(), path(&self.tmp.path().join("fake-codesign"))),
            // Releases are read for a Mac, also when the tests run on Linux; a test may say otherwise.
            ("CRAFTCREW_PLATFORM".into(), "macos-aarch64".into()),
            ("PATH".into(), format!("{}:/usr/bin:/bin:/usr/sbin:/sbin", self.tmp.path().join("agents-bin").display())),
            // The media tools' programs are looked for nowhere: never the ones really installed.
            ("CRAFTCREW_DEPS_SEARCH".into(), String::new()),
            ("FAKE_AUTH_FILE".into(), path(&self.tmp.path().join("fake-auth"))),
            ("FAKE_AGENT_LOG".into(), path(&self.tmp.path().join("agents.jsonl"))),
            ("FAKE_CRAFT_LOG".into(), path(&self.tmp.path().join("requests.jsonl"))),
            // An app that keeps asking about unsaved changes is waited for this long, not the
            // 30 s of a real one; a test about the wait gives the daemon its own value.
            ("CRAFTCREW_STOP_TIMEOUT_MS".into(), STOP_TIMEOUT_MS.into()),
        ];
        env.extend(EMPTIED.iter().map(|name| ((*name).to_owned(), String::new())));
        env
    }

    /// Every request the fake apps started by the daemon received.
    pub fn app_requests(&self) -> Vec<serde_json::Value> {
        let log = fs::read_to_string(self.tmp.path().join("requests.jsonl")).unwrap_or_default();
        log.lines().filter_map(|l| serde_json::from_str(l).ok()).collect()
    }

    /// `craftcrew args` with the sandbox's environment and nothing else of the test's own but
    /// [`PASSED_ON`]: what the person running the tests has exported (a proxy, a key, `NVM_DIR`,
    /// a `CRAFTCREW_*` variable) never reaches the program, the daemon it starts or their agents.
    pub fn command(&self, args: &[&str]) -> Command {
        let mut cmd = Command::new(BIN);
        cmd.args(args).env_clear();
        cmd.envs(PASSED_ON.iter().filter_map(|name| std::env::var_os(name).map(|value| (*name, value))));
        cmd.envs(self.env());
        cmd
    }

    pub fn craftcrew(&self, args: &[&str]) -> Output {
        self.command(args).output().unwrap()
    }

    /// Runs `craftcrew`, which must succeed; returns stdout.
    pub fn ok(&self, args: &[&str]) -> String {
        let out = self.craftcrew(args);
        assert!(out.status.success(), "craftcrew {args:?}: {out:?}");
        String::from_utf8(out.stdout).unwrap()
    }

    /// Runs `craftcrew`, which must end with exit code 6: the work it followed stopped for the user
    /// (a plan or a phase waits for a decision). Returns stdout.
    pub fn waits(&self, args: &[&str]) -> String {
        let out = self.craftcrew(args);
        assert_eq!(out.status.code(), Some(6), "craftcrew {args:?}: {out:?}");
        assert!(out.stderr.is_empty() || !String::from_utf8_lossy(&out.stderr).contains("error:"), "craftcrew {args:?}: {out:?}");
        String::from_utf8(out.stdout).unwrap()
    }

    /// The pid `craftcrew daemon --status` reports, if the daemon runs.
    pub fn daemon_pid(&self) -> Option<u32> {
        let out = self.craftcrew(&["daemon", "--status"]);
        let text = String::from_utf8(out.stdout).unwrap();
        out.status.success().then(|| text.lines().find_map(|l| l.trim().strip_prefix("pid:")).unwrap().trim().parse().unwrap())
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = self.craftcrew(&["daemon", "--stop"]);
        let mine = self.tmp.path().to_string_lossy().into_owned();
        let ps = Command::new("ps").args(["-axww", "-o", "pid=,command="]).output().unwrap();
        for line in String::from_utf8_lossy(&ps.stdout).lines() {
            let line = line.trim_start();
            if let Some((pid, command)) = line.split_once(' ')
                && command.starts_with(&mine)
            {
                let _ = Command::new("kill").args(["-9", pid]).status();
            }
        }
    }
}

/// The sandbox finds apps only in its own `Applications` folder, and every app has a free
/// port: the test never looks at `/Applications` or probes a port a real app may use. The ports
/// follow `CraftApp::ALL` and come from one block (`unused_ports`), so an app moved off a taken
/// port never lands on a port of another test running at the same time.
pub fn sandbox_with_apps() -> (Sandbox, PathBuf, Vec<u16>) {
    let s = Sandbox::new();
    let apps = s.tmp.path().join("Applications");
    fs::create_dir_all(&apps).unwrap();
    s.ok(&["config", "set", "app_dirs", apps.to_str().unwrap()]);
    let ports = craftcrew_testkit::unused_ports(craftcrew_proto::CraftApp::ALL.len());
    for (app, port) in craftcrew_proto::CraftApp::ALL.iter().zip(&ports) {
        s.ok(&["config", "set", &format!("apps.{app}.control_port"), &port.to_string()]);
    }
    (s, apps, ports)
}

/// A table printed by the CLI with its first column at 13 characters (wider names keep one
/// space), so the expected tables don't change each time an app with a longer name is added:
/// the CLI makes the column as wide as the longest app name.
pub fn narrow(table: &str) -> String {
    let mut out = String::new();
    for line in table.split_inclusive('\n') {
        let trimmed = line.trim_start_matches(' ');
        let indent = line.len() - trimmed.len();
        if indent > 0 {
            // A continuation line under the first column.
            out.push_str(&" ".repeat(13.min(indent)));
            out.push_str(trimmed);
        } else if let Some((first, rest)) = line.split_once(' ') {
            // A table row: the CLI pads the first column with at least two spaces.
            let gap = rest.len() - rest.trim_start_matches(' ').len() + 1;
            let rest = rest.trim_start_matches(' ');
            if rest.is_empty() || first.is_empty() || gap < 2 {
                out.push_str(line);
            } else {
                out.push_str(&format!("{first:<w$}{rest}", w = 13.max(first.chars().count() + 1)));
            }
        } else {
            out.push_str(line);
        }
    }
    out
}

/// One run of `claude -p --output-format stream-json` for `FAKE_FIXTURE_DIR_CLAUDE`: its
/// session, its answer, whether it succeeded (otherwise `text` is its error).
pub fn claude_run(session: &str, text: &str, ok: bool) -> String {
    use serde_json::{Value, json};
    let usage = json!({"input_tokens": 3, "cache_creation_input_tokens": 0, "cache_read_input_tokens": 9000, "output_tokens": 40, "service_tier": "standard"});
    let lines = [
        json!({"type": "system", "subtype": "init", "cwd": "/tmp", "session_id": session, "tools": ["Read"], "mcp_servers": [], "model": "claude-opus-5-5",
            "permissionMode": "default", "apiKeySource": "none", "claude_code_version": "2.1.296", "output_style": "default", "uuid": "0e1f2a3b-4c5d-4e6f-8a9b-0c1d2e3f4a5b"}),
        json!({"type": "assistant", "message": {"model": "claude-opus-5-5", "id": "msg_01Run", "type": "message", "role": "assistant",
            "content": [{"type": "text", "text": text}], "stop_reason": null, "stop_sequence": null, "usage": usage},
            "parent_tool_use_id": null, "session_id": session, "uuid": "00000000-0000-4000-8000-000000000001"}),
        if ok {
            json!({"type": "result", "subtype": "success", "is_error": false, "duration_ms": 900, "duration_api_ms": 850, "num_turns": 1, "result": text,
                "stop_reason": "end_turn", "session_id": session, "total_cost_usd": 0, "usage": usage})
        } else {
            json!({"type": "result", "subtype": "error_during_execution", "is_error": true, "duration_ms": 900, "duration_api_ms": 850, "num_turns": 1,
                "session_id": session, "total_cost_usd": 0, "usage": usage, "errors": [text]})
        },
    ];
    lines.iter().map(Value::to_string).collect::<Vec<_>>().join("\n") + "\n"
}

/// A sandbox with VectorCraft and PhotoCraft whose daemon's `claude` answers `runs` one after the
/// other (`FAKE_FIXTURE_DIR_CLAUDE`).
pub fn sandbox_answering(runs: &[String]) -> Sandbox {
    let (s, dir, _) = sandbox_with_apps();
    craftcrew_testkit::make_fake_app_bundle(&dir, craftcrew_proto::CraftApp::VectorCraft, "0.9.0").unwrap();
    craftcrew_testkit::make_fake_app_bundle(&dir, craftcrew_proto::CraftApp::PhotoCraft, "0.7.0").unwrap();
    let fixtures = s.tmp.path().join("answers");
    fs::create_dir_all(&fixtures).unwrap();
    for (i, run) in runs.iter().enumerate() {
        fs::write(fixtures.join(format!("{:02}.jsonl", i + 1)), run).unwrap();
    }
    s.craftcrew(&["daemon", "--stop"]);
    let out = s.command(&["daemon"]).env("FAKE_FIXTURE_DIR_CLAUDE", &fixtures).env("FAKE_DELAY_MS_CLAUDE", "20").output().unwrap();
    assert!(out.status.success(), "{out:?}");
    s
}

/// A plan answer with `phases` (`craftcrew_proto::phases`).
pub fn plan_answer(phases: serde_json::Value) -> String {
    format!(
        "The plan.\n\n```craftcrew-plan\n{}\n```",
        serde_json::json!({"brief": "A fox logo and a poster", "phases": phases, "missing": ["The real logo"], "assumptions": ["Orange"]})
    )
}

/// A phase in a plan: `id`, its apps.
pub fn plan_phase(id: &str, apps: &[&str]) -> serde_json::Value {
    serde_json::json!({"id": id, "title": format!("The {id}"), "deliverable": format!("{id}.png"), "review": "Look at it", "done": ["It is there"],
        "apps": apps, "preview": format!("{id}.png")})
}

/// A phase's answer with a report that names no file: what it says is all there is to check.
pub fn plain_report(summary: &str) -> String {
    format!(
        "{summary}\n\n```craftcrew-phase\n{}\n```",
        serde_json::json!({"summary": summary, "done": ["It is there"], "not_done": [], "files": [], "previews": [], "notes": []})
    )
}

/// A phase's answer with its report.
pub fn report_answer(summary: &str, not_done: &[&str], files: &[&str]) -> String {
    format!(
        "{summary}\n\n```craftcrew-phase\n{}\n```",
        serde_json::json!({"summary": summary, "done": ["It is there"], "not_done": not_done, "files": files, "previews": ["work/previews/phase-01/a.png"], "notes": []})
    )
}

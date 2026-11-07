// Shared by the integration tests; not every test file uses every helper.
#![allow(dead_code, clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

pub const BIN: &str = env!("CARGO_BIN_EXE_craftcrew");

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
}

impl Sandbox {
    pub fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let osascript = craftcrew_testkit::fake_osascript(tmp.path()).unwrap();
        let launchctl = craftcrew_testkit::fake_launchctl(tmp.path()).unwrap();
        let curl = craftcrew_testkit::fake_curl(tmp.path()).unwrap();
        let afconvert = craftcrew_testkit::fake_afconvert(tmp.path()).unwrap();
        let afplay = craftcrew_testkit::fake_afplay(tmp.path()).unwrap();
        craftcrew_testkit::link_fake_agents(&tmp.path().join("agents-bin")).unwrap();
        Self { tmp, osascript, launchctl, curl, afconvert, afplay }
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
        vec![
            ("HOME".into(), path(self.tmp.path())),
            ("CRAFTCREW_HOME".into(), path(&self.home())),
            ("CRAFTCREW_WORKSPACE".into(), path(&self.workspace())),
            ("CRAFTCREW_OSASCRIPT".into(), path(&self.osascript)),
            ("CRAFTCREW_LAUNCHCTL".into(), path(&self.launchctl)),
            ("CRAFTCREW_CURL".into(), path(&self.curl)),
            ("CRAFTCREW_AFCONVERT".into(), path(&self.afconvert)),
            ("CRAFTCREW_AFPLAY".into(), path(&self.afplay)),
            // Releases are read for a Mac, also when the tests run on Linux; a test may say otherwise.
            ("CRAFTCREW_PLATFORM".into(), "macos-aarch64".into()),
            ("PATH".into(), format!("{}:/usr/bin:/bin:/usr/sbin:/sbin", self.tmp.path().join("agents-bin").display())),
            ("FAKE_AUTH_FILE".into(), path(&self.tmp.path().join("fake-auth"))),
            ("FAKE_AGENT_LOG".into(), path(&self.tmp.path().join("agents.jsonl"))),
            ("FAKE_CRAFT_LOG".into(), path(&self.tmp.path().join("requests.jsonl"))),
        ]
    }

    /// Every request the fake apps started by the daemon received.
    pub fn app_requests(&self) -> Vec<serde_json::Value> {
        let log = fs::read_to_string(self.tmp.path().join("requests.jsonl")).unwrap_or_default();
        log.lines().filter_map(|l| serde_json::from_str(l).ok()).collect()
    }

    pub fn command(&self, args: &[&str]) -> Command {
        let mut cmd = Command::new(BIN);
        cmd.args(args).envs(self.env()).env_remove("FAKE_AUTH");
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

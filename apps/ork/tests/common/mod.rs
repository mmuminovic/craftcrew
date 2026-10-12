// Shared by the integration tests; not every test file uses every helper.
#![allow(dead_code, clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

pub const BIN: &str = env!("CARGO_BIN_EXE_ork");

/// `ork` with `HOME`, `ORKESTAR_HOME` and `ORKESTAR_WORKSPACE` in a temporary folder: never
/// the user's real `~/.orkestar` or `~/Orkestar`. The daemon it starts is stopped on drop.
pub struct Sandbox {
    pub tmp: tempfile::TempDir,
}

impl Sandbox {
    pub fn new() -> Self {
        Self { tmp: tempfile::tempdir().unwrap() }
    }

    pub fn home(&self) -> PathBuf {
        self.tmp.path().join("orkestar-home")
    }

    pub fn workspace(&self) -> PathBuf {
        self.tmp.path().join("radni-prostor")
    }

    pub fn socket(&self) -> PathBuf {
        self.home().join("ork.sock")
    }

    pub fn config(&self) -> String {
        fs::read_to_string(self.home().join("config.toml")).unwrap()
    }

    pub fn command(&self, args: &[&str]) -> Command {
        let mut cmd = Command::new(BIN);
        cmd.args(args).env("HOME", self.tmp.path()).env("ORKESTAR_HOME", self.home()).env("ORKESTAR_WORKSPACE", self.workspace());
        cmd
    }

    pub fn ork(&self, args: &[&str]) -> Output {
        self.command(args).output().unwrap()
    }

    /// Runs `ork`, which must succeed; returns stdout.
    pub fn ok(&self, args: &[&str]) -> String {
        let out = self.ork(args);
        assert!(out.status.success(), "ork {args:?}: {out:?}");
        String::from_utf8(out.stdout).unwrap()
    }

    /// The pid `ork daemon --status` reports, if the daemon runs.
    pub fn daemon_pid(&self) -> Option<u32> {
        let out = self.ork(&["daemon", "--status"]);
        let text = String::from_utf8(out.stdout).unwrap();
        out.status.success().then(|| text.lines().find_map(|l| l.trim().strip_prefix("pid:")).unwrap().trim().parse().unwrap())
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = self.ork(&["daemon", "--stop"]);
    }
}

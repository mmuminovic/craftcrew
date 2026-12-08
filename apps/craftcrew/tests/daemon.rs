// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common;

use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixListener;
use std::process::Stdio;
use std::time::{Duration, Instant};

use common::Sandbox;

fn stderr(out: &std::process::Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn the_first_call_starts_the_daemon_and_later_calls_reuse_it() {
    let s = Sandbox::new();
    let out = s.craftcrew(&["daemon", "--status"]);
    assert!(!out.status.success());
    assert_eq!(stderr(&out), "error: daemon is not running\n");
    assert!(!s.home().exists(), "--status starts nothing");

    s.ok(&["config", "get", "default_permission"]);
    let pid = s.daemon_pid().expect("the daemon runs in the background");
    assert_ne!(pid, std::process::id());

    s.ok(&["config", "set", "max_turns", "12"]);
    s.ok(&["config", "path"]);
    assert_eq!(s.daemon_pid(), Some(pid), "the same daemon serves every call");
    assert_eq!(s.ok(&["daemon"]), format!("daemon is already running (pid {pid})\n"));

    let mode = |p: &std::path::Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode(&s.socket()), 0o600);
    assert_eq!(mode(&s.home()), 0o700);
    let log = std::fs::read_to_string(s.home().join("logs/daemon.log")).unwrap();
    assert!(log.contains(&format!("daemon started: pid {pid}")), "{log}");
    assert!(log.contains("config.set max_turns = 12"), "{log}");
}

#[test]
fn craftcrew_daemon_starts_it_explicitly() {
    let s = Sandbox::new();
    let first = s.ok(&["daemon"]);
    let pid = s.daemon_pid().unwrap();
    assert_eq!(first, format!("daemon started (pid {pid})\n"));
}

#[test]
fn a_second_daemon_refuses_to_start() {
    let s = Sandbox::new();
    s.ok(&["daemon"]);
    let pid = s.daemon_pid().unwrap();
    let out = s.craftcrew(&["daemon", "--foreground"]);
    assert!(!out.status.success());
    assert_eq!(stderr(&out), format!("error: daemon is already running (pid {pid}); stop it with `craftcrew daemon --stop`\n"));
    assert_eq!(s.daemon_pid(), Some(pid));
}

#[test]
fn a_stale_socket_is_cleaned_up() {
    let s = Sandbox::new();
    std::fs::create_dir_all(s.home()).unwrap();
    // What a daemon that crashed leaves behind.
    drop(UnixListener::bind(s.socket()).unwrap());
    assert!(s.socket().exists());
    assert_eq!(stderr(&s.craftcrew(&["daemon", "--status"])), "error: daemon is not running\n");
    s.ok(&["config", "path"]);
    assert!(s.daemon_pid().is_some());
}

#[test]
fn foreground_status_and_stop() {
    let s = Sandbox::new();
    let mut child = s.command(&["daemon", "--foreground"]).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
    let start = Instant::now();
    let pid = loop {
        if let Some(pid) = s.daemon_pid() {
            break pid;
        }
        assert!(start.elapsed() < Duration::from_secs(5), "foreground daemon did not come up");
        std::thread::sleep(Duration::from_millis(25));
    };
    assert_eq!(pid, child.id(), "the daemon runs in the foreground process");
    let status = s.ok(&["daemon", "--status"]);
    for needle in
        ["daemon is running", &format!("version:     {} (protocol 1)", env!("CARGO_PKG_VERSION")), &format!("socket:      {}", s.socket().display())]
    {
        assert!(status.contains(needle), "{needle} in:\n{status}");
    }

    assert_eq!(s.ok(&["daemon", "--stop"]), format!("daemon stopped (pid {pid})\n"));
    let start = Instant::now();
    let exit = loop {
        if let Some(exit) = child.try_wait().unwrap() {
            break exit;
        }
        assert!(start.elapsed() < Duration::from_secs(5), "foreground daemon did not exit");
        std::thread::sleep(Duration::from_millis(25));
    };
    assert!(exit.success(), "{exit}");
    assert!(!s.socket().exists());
    assert_eq!(s.daemon_pid(), None);
    assert_eq!(s.ok(&["daemon", "--stop"]), "daemon is not running\n");
}

#[test]
fn three_clients_at_once() {
    let s = Sandbox::new();
    s.ok(&["daemon"]);
    let keys = ["concurrency.global", "concurrency.claude", "concurrency.codex"];
    std::thread::scope(|scope| {
        for (n, key) in keys.iter().enumerate() {
            let s = &s;
            scope.spawn(move || {
                for i in 1..=5 {
                    let value = (n + 1) * 10 + i;
                    assert_eq!(s.ok(&["config", "set", key, &value.to_string()]), format!("{key} = {value}\n"));
                    assert_eq!(s.ok(&["config", "get", key]), format!("{value}\n"));
                }
            });
        }
    });
    assert_eq!(s.ok(&["config", "get", "concurrency.global"]), "15\n");
    assert_eq!(s.ok(&["config", "get", "concurrency.claude"]), "25\n");
    assert_eq!(s.ok(&["config", "get", "concurrency.codex"]), "35\n");
}

#[test]
fn many_first_calls_at_once_share_one_daemon() {
    let s = Sandbox::new();
    // Output into files, not pipes: on macOS a child's pipe is made close-on-exec only after it
    // is created, so an `craftcrew` started by another thread at that moment can inherit it and hand
    // it to the daemon it starts, which then keeps it open, and reading the pipe never ends.
    std::thread::scope(|scope| {
        for i in 0..3 {
            let s = &s;
            scope.spawn(move || {
                let out = s.tmp.path().join(format!("out-{i}.txt"));
                let file = std::fs::File::create(&out).unwrap();
                let status = s.command(&["config", "get", "default_agent"]).stdout(file.try_clone().unwrap()).stderr(file).status().unwrap();
                assert!(status.success(), "{}", std::fs::read_to_string(&out).unwrap_or_default());
            });
        }
    });
    let pid = s.daemon_pid().unwrap();
    let log = std::fs::read_to_string(s.home().join("logs/daemon.log")).unwrap();
    assert_eq!(log.matches("daemon started").count(), 1, "{log}");
    assert!(log.contains(&format!("pid {pid}")));
}

#[test]
fn conflicting_flags_are_refused() {
    let s = Sandbox::new();
    let out = s.craftcrew(&["daemon", "--stop", "--status"]);
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert!(!s.home().exists());
}

/// A daemon of another version of CraftCrew: it answers `hello` with its own protocol number,
/// and `status` and `shutdown` as every version does.
struct OtherVersion;

impl craftcrew_ipc::Handler for OtherVersion {
    fn handle(&self, ctx: &mut craftcrew_ipc::Ctx, method: &str, _: serde_json::Value) -> Result<serde_json::Value, String> {
        use serde_json::json;
        match method {
            "hello" => Ok(json!({"protocol": 2, "version": "9.9.9", "pid": 4242})),
            "status" => Ok(json!({"pid": 4242, "version": "9.9.9", "protocol": 2})),
            "shutdown" => {
                ctx.stop_after_reply();
                Ok(json!({"stopping": true}))
            }
            other => Err(format!("unknown method \"{other}\"")),
        }
    }
}

/// With a daemon of another version on the socket, a command says so at once (it neither waits
/// for a timeout nor starts a second daemon), `--status` shows which one runs, and `--stop`
/// stops it.
#[test]
fn a_daemon_of_another_version_is_named_and_can_be_stopped() {
    let s = Sandbox::new();
    std::fs::create_dir_all(s.home()).unwrap();
    let server = craftcrew_ipc::Server::bind(&s.socket()).unwrap();
    let thread = std::thread::spawn(move || server.run(OtherVersion));

    let started = Instant::now();
    let out = s.craftcrew(&["config", "get", "default_permission"]);
    assert!(!out.status.success());
    assert_eq!(
        stderr(&out),
        "error: the running daemon speaks protocol 2 and this program protocol 1: they are different versions of CraftCrew. \
         Stop the daemon with `craftcrew daemon --stop` (that works across versions) and run the command again\n"
    );
    assert!(started.elapsed() < Duration::from_secs(4), "no timeout: {:?}", started.elapsed());
    assert!(!s.home().join("logs/daemon.log").exists(), "no second daemon was started");

    let status = s.ok(&["daemon", "--status"]);
    assert!(status.starts_with("daemon is running, but it is another version of CraftCrew\n"), "{status}");
    assert!(status.contains("pid:         4242") && status.contains("version:     9.9.9 (protocol 2; this program speaks 1)"), "{status}");

    assert_eq!(s.ok(&["daemon", "--stop"]), "daemon stopped (pid 4242)\n");
    thread.join().unwrap().unwrap();
}

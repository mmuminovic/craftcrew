// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
// The stand-in server and the process checks are Unix's.
#![cfg(unix)]

//! Long calls to an MCP server: a longer timeout for one call, giving a call up, progress, and a
//! server that is stopped together with what it started. The server is `fake-craft mcp` (a
//! headless session) with its test tools.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use craftcrew_mcp::{CallOptions, McpError, McpProcess, Progress, ServerSpec, StdioClient};
use serde_json::json;

fn spec(timeout: Duration, cwd: Option<PathBuf>) -> ServerSpec {
    ServerSpec { command: craftcrew_testkit::fake_craft_bin().unwrap(), args: vec!["mcp".into()], envs: Vec::new(), timeout, cwd, clean_env: false }
}

/// Whether the process `pid` runs (a zombie waiting to be reaped does not count).
fn runs(pid: u32) -> bool {
    let out = std::process::Command::new("ps").args(["-o", "stat=", "-p", &pid.to_string()]).output().unwrap();
    let stat = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    !stat.is_empty() && !stat.starts_with('Z')
}

fn gone_within(pid: u32, time: Duration) -> bool {
    let until = Instant::now() + time;
    while runs(pid) {
        if Instant::now() > until {
            return false;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    true
}

/// `<child pid> <server pid>`, once the stuck tool wrote them.
fn pids(file: &Path) -> (u32, u32) {
    let until = Instant::now() + Duration::from_secs(20);
    loop {
        if let Ok(text) = std::fs::read_to_string(file)
            && let Some((child, server)) = text.split_once(' ')
            && let (Ok(child), Ok(server)) = (child.parse(), server.trim().parse())
        {
            return (child, server);
        }
        assert!(Instant::now() < until, "the server never wrote {}", file.display());
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn a_call_with_a_longer_timeout_outlives_the_usual_one() {
    let mut server = McpProcess::new(spec(Duration::from_millis(400), None));
    // The usual timeout is too short for this call…
    let started = Instant::now();
    let short = server.call_tool("test_wait", json!({"ms": 1500}));
    assert!(matches!(short, Err(McpError::Timeout(t)) if t == Duration::from_millis(400)), "{short:?}");
    assert!(started.elapsed() < Duration::from_millis(1400), "given up at the timeout, not at the end of the call");
    // …and the server, which stopped the call when told, is the same one afterwards.
    let pid = server.pid().expect("a server that answers after a call was given up is kept");
    // The same call with its own, longer timeout ends well.
    let long = server
        .call_tool_with("test_wait", json!({"ms": 1500}), CallOptions { timeout: Some(Duration::from_secs(20)), ..CallOptions::default() })
        .unwrap();
    assert!(!long.is_error && long.to_value().to_string().contains("waited_ms"), "{long:?}");
    assert_eq!((server.pid(), server.starts), (Some(pid), 1));
}

#[test]
fn a_server_stuck_in_a_call_is_stopped_with_its_child_at_the_timeout() {
    let tmp = tempfile::tempdir().unwrap();
    let pid_file = tmp.path().join("pids");
    let mut server = McpProcess::new(spec(Duration::from_secs(2), None));
    // The watcher reads the pids while the call hangs.
    let (child, server_pid) = std::thread::scope(|s| {
        let watcher = s.spawn(|| {
            let found = pids(&pid_file);
            assert!(runs(found.0) && runs(found.1), "both run while the call is under way");
            found
        });
        let result = server.call_tool("test_spawn", json!({"seconds": 300, "pid_file": pid_file}));
        assert!(matches!(result, Err(McpError::Timeout(_))), "{result:?}");
        watcher.join().unwrap()
    });
    assert_eq!(server.pid(), None, "a server that does not answer after the timeout is let go");
    assert!(gone_within(server_pid, Duration::from_secs(5)), "the server");
    assert!(gone_within(child, Duration::from_secs(5)), "its child: `sleep` does not go on for five minutes");
    // The next call starts a new server.
    assert!(!server.call_tool("doc_inspect", json!({})).unwrap().is_error);
    assert_eq!(server.starts, 2);
}

#[test]
fn a_cancelled_call_stops_a_stuck_server_with_its_child() {
    let tmp = tempfile::tempdir().unwrap();
    let pid_file = tmp.path().join("pids");
    let mut server = McpProcess::new(spec(Duration::from_secs(120), None));
    let cancel = AtomicBool::new(false);
    let cancelled = || cancel.load(Ordering::SeqCst);
    let started = Instant::now();
    let (child, server_pid) = std::thread::scope(|s| {
        let watcher = s.spawn(|| {
            let found = pids(&pid_file);
            // The task is cancelled while its call runs.
            cancel.store(true, Ordering::SeqCst);
            found
        });
        let result = server.call_tool_with(
            "test_spawn",
            json!({"seconds": 300, "pid_file": pid_file}),
            CallOptions { cancelled: Some(&cancelled), ..CallOptions::default() },
        );
        assert!(matches!(result, Err(McpError::Cancelled)), "{result:?}");
        watcher.join().unwrap()
    });
    assert!(started.elapsed() < Duration::from_secs(60), "not the timeout");
    assert_eq!(server.pid(), None);
    assert!(gone_within(server_pid, Duration::from_secs(5)) && gone_within(child, Duration::from_secs(5)));
}

#[test]
fn a_server_that_honours_the_cancel_is_kept() {
    let mut server = McpProcess::new(spec(Duration::from_secs(120), None));
    let calls = std::sync::atomic::AtomicU32::new(0);
    // Cancelled the third time it is asked (about 200 ms in).
    let cancelled = || calls.fetch_add(1, Ordering::SeqCst) >= 2;
    let started = Instant::now();
    let result = server.call_tool_with("test_wait", json!({"ms": 60_000}), CallOptions { cancelled: Some(&cancelled), ..CallOptions::default() });
    assert!(matches!(result, Err(McpError::Cancelled)), "{result:?}");
    assert!(started.elapsed() < Duration::from_secs(10));
    let pid = server.pid().expect("kept");
    assert!(!server.call_tool("doc_inspect", json!({})).unwrap().is_error);
    assert_eq!((server.pid(), server.starts), (Some(pid), 1));
}

#[test]
fn progress_of_a_call_reaches_its_caller() {
    let mut server = McpProcess::new(spec(Duration::from_secs(60), None));
    let mut seen: Vec<Progress> = Vec::new();
    let mut report = |p: Progress| seen.push(p);
    let result =
        server.call_tool_with("test_progress", json!({"steps": 3}), CallOptions { progress: Some(&mut report), ..CallOptions::default() }).unwrap();
    assert!(!result.is_error);
    assert_eq!(seen.len(), 3);
    assert_eq!(seen.first(), Some(&Progress { progress: 1.0, total: Some(3.0), message: Some("step 1 of 3".into()) }));
    assert_eq!(seen.last().map(|p| p.progress), Some(3.0));
    // Without a listener the call carries no token, and the server reports nothing.
    assert!(!server.call_tool("test_progress", json!({"steps": 3})).unwrap().is_error);
}

#[test]
fn a_server_starts_in_the_folder_it_is_given_and_ends_with_its_client() {
    let tmp = tempfile::tempdir().unwrap();
    let folder = std::fs::canonicalize(tmp.path()).unwrap();
    let s = spec(Duration::from_secs(60), Some(folder.clone()));
    let mut client = StdioClient::start_in(&s.command, &s.args, &s.envs, s.cwd.as_deref(), s.timeout).unwrap();
    let pid = client.pid();
    // A relative path is the server's own folder: the export lands in `folder`.
    let exported = client.call_tool("export", json!({"path": "made-here.svg"})).unwrap();
    assert!(!exported.is_error, "{exported:?}");
    assert!(folder.join("made-here.svg").is_file());
    // Its process group is its own, so stopping the group never reaches the caller's.
    let group = String::from_utf8(std::process::Command::new("ps").args(["-o", "pgid=", "-p", &pid.to_string()]).output().unwrap().stdout).unwrap();
    assert_eq!(group.trim().parse::<u32>().ok(), Some(pid));
    client.close();
    assert!(gone_within(pid, Duration::from_secs(5)));
}

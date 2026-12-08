//! The runner against small scripts standing in for an agent CLI: JSON lines, a broken line,
//! bytes that are not UTF-8, an exit code, the usage limit, and cancelling the process group.

// Integration tests: unwrapping and panicking on failure is fine here, unlike in shipped code (AGENTS.md › Rules).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use craftcrew_agents::adapter::{AgentAdapter, AgentRunOptions, CommandSpec, LineParser};
use craftcrew_agents::run::{CancelTimings, run_adapter};
use craftcrew_proto::{AgentEvent, AgentKind, PermissionMode};

/// Runs `bin` and reads each line as an `AgentEvent` in JSON; records every line it is given.
struct ScriptAdapter {
    kind: AgentKind,
    bin: PathBuf,
    lines: Arc<Mutex<Vec<String>>>,
}

struct JsonParser {
    lines: Arc<Mutex<Vec<String>>>,
}

impl LineParser for JsonParser {
    fn parse_line(&mut self, line: &str) -> Vec<AgentEvent> {
        self.lines.lock().unwrap().push(line.to_owned());
        match serde_json::from_str(line) {
            Ok(event) => vec![event],
            Err(e) => {
                log::debug!("invalid line ({e}): {line}");
                Vec::new()
            }
        }
    }
}

impl AgentAdapter for ScriptAdapter {
    fn kind(&self) -> AgentKind {
        self.kind
    }

    fn build_command(&self, opts: &AgentRunOptions) -> CommandSpec {
        CommandSpec { bin: self.bin.clone(), args: vec!["--json".into()], stdin: Some(opts.prompt.clone()) }
    }

    fn new_parser(&self, _opts: &AgentRunOptions) -> Box<dyn LineParser> {
        Box::new(JsonParser { lines: Arc::clone(&self.lines) })
    }
}

struct Lab {
    dir: tempfile::TempDir,
}

impl Lab {
    fn new() -> Self {
        Self { dir: tempfile::tempdir().unwrap() }
    }

    fn script(&self, name: &str, body: &str) -> ScriptAdapter {
        use std::os::unix::fs::PermissionsExt as _;
        let path = self.dir.path().join(name);
        std::fs::write(&path, format!("#!/bin/sh\n{body}")).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        ScriptAdapter { kind: AgentKind::Claude, bin: path, lines: Arc::default() }
    }

    fn opts(&self, prompt: &str) -> AgentRunOptions {
        AgentRunOptions::new(self.dir.path(), self.dir.path(), prompt, PermissionMode::Standard)
    }

    fn path(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }
}

#[test]
fn json_lines_a_broken_line_and_bytes_that_are_not_utf8() {
    let lab = Lab::new();
    let adapter = lab.script(
        "agent",
        r#"read -r prompt
pwd > cwd.txt
printf '{"type":"session_started","session_id":"s-1"}\n'
printf '{"type":"text","text":"%s"}\n' "$prompt"
printf 'this is not json\n'
printf '\377\376 bytes\n'
printf '\n'
printf '{"type":"tool_call","name":"mcp__craftcrew__app_call","input":{}}\r\n'
echo "warning on stderr" >&2
printf '{"type":"done","ok":true,"final_text":"done"}'
"#,
    );
    let run = run_adapter(&adapter, &lab.opts("Draw a logo")).unwrap();
    let events: Vec<AgentEvent> = run.events.iter().collect();
    let result = run.wait();
    assert_eq!(
        events,
        [
            AgentEvent::SessionStarted { session_id: "s-1".into() },
            AgentEvent::Text { text: "Draw a logo".into() },
            AgentEvent::ToolCall { name: "mcp__craftcrew__app_call".into(), input: serde_json::json!({}) },
            AgentEvent::Done { ok: true, final_text: Some("done".into()) },
        ]
    );
    // Every non-empty line reached the parser; bytes that are not UTF-8 as U+FFFD.
    let lines = adapter.lines.lock().unwrap().clone();
    assert_eq!(lines.len(), 6, "{lines:?}");
    assert_eq!(lines[2], "this is not json");
    assert_eq!(lines[3], "\u{FFFD}\u{FFFD} bytes");
    assert!(!lines[4].ends_with('\r'));
    assert_eq!((result.exit_code, result.signal, result.ok, result.cancelled), (Some(0), None, true, false));
    assert_eq!((result.session_id.as_deref(), result.final_text.as_deref()), (Some("s-1"), Some("done")));
    assert_eq!(result.stderr_tail, ["warning on stderr"]);
    assert_eq!(result.limit, None);
    let cwd = std::fs::read_to_string(lab.path("cwd.txt")).unwrap();
    assert_eq!(Path::new(cwd.trim()).canonicalize().unwrap(), lab.dir.path().canonicalize().unwrap());
}

#[test]
fn an_exit_code_without_a_result_is_an_error() {
    let lab = Lab::new();
    let adapter = lab.script(
        "agent",
        r#"printf '{"type":"text","text":"working"}\n'
i=0; while [ $i -lt 250 ]; do echo "line $i" >&2; i=$((i+1)); done
echo "Error: something broke" >&2
exit 3
"#,
    );
    let run = run_adapter(&adapter, &lab.opts("x")).unwrap();
    let events: Vec<AgentEvent> = run.events.iter().collect();
    let result = run.wait();
    assert_eq!(
        events,
        [
            AgentEvent::Text { text: "working".into() },
            AgentEvent::Error { message: "Claude Code exited with code 3 without a result: Error: something broke".into() },
            AgentEvent::Done { ok: false, final_text: None },
        ]
    );
    assert_eq!((result.exit_code, result.ok), (Some(3), false));
    // Only the last 200 lines of stderr are kept.
    assert_eq!(result.stderr_tail.len(), 200);
    assert_eq!(result.stderr_tail.first().map(String::as_str), Some("line 51"));
    assert_eq!(result.stderr_tail.last().map(String::as_str), Some("Error: something broke"));
}

#[test]
fn a_success_with_a_failing_exit_code_is_not_ok() {
    let lab = Lab::new();
    let adapter = lab.script("agent", "printf '{\"type\":\"done\",\"ok\":true,\"final_text\":null}\\n'\nexit 1\n");
    let run = run_adapter(&adapter, &lab.opts("x")).unwrap();
    assert_eq!(run.events.iter().count(), 1);
    let result = run.wait();
    assert_eq!((result.exit_code, result.ok), (Some(1), false));
}

#[test]
fn the_usage_limit_on_stderr() {
    let lab = Lab::new();
    let adapter = lab.script("agent", "echo 'Claude AI usage limit reached|1791817200' >&2\nexit 1\n");
    let run = run_adapter(&adapter, &lab.opts("x")).unwrap();
    let events: Vec<AgentEvent> = run.events.iter().collect();
    let result = run.wait();
    assert_eq!(events[0], AgentEvent::LimitReached { resets_at_ms: Some(1_791_817_200_000), raw: "Claude AI usage limit reached|1791817200".into() });
    assert!(matches!(events.last(), Some(AgentEvent::Done { ok: false, .. })));
    assert_eq!(result.limit.map(|l| l.resets_at_ms), Some(Some(1_791_817_200_000)));
}

#[test]
fn the_usage_limit_in_an_error_event_follows_it_once() {
    let lab = Lab::new();
    let mut adapter = lab.script(
        "agent",
        r#"printf '{"type":"error","message":"You'"'"'ve hit your usage limit. Upgrade to Plus, or try again in 2 hours."}\n'
printf '{"type":"done","ok":false,"final_text":"You'"'"'ve hit your usage limit."}\n'
echo "You've hit your usage limit." >&2
exit 1
"#,
    );
    adapter.kind = AgentKind::Codex;
    let run = run_adapter(&adapter, &lab.opts("x")).unwrap();
    let events: Vec<AgentEvent> = run.events.iter().collect();
    let result = run.wait();
    assert!(matches!(&events[0], AgentEvent::Error { .. }));
    assert!(matches!(&events[1], AgentEvent::LimitReached { resets_at_ms: Some(_), .. }), "{events:?}");
    assert_eq!(events.iter().filter(|e| matches!(e, AgentEvent::LimitReached { .. })).count(), 1, "{events:?}");
    assert_eq!(result.limit.map(|l| l.agent), Some(AgentKind::Codex));
}

#[test]
fn an_overlong_line_is_skipped() {
    let lab = Lab::new();
    let adapter =
        lab.script("agent", "head -c 17000000 /dev/zero | tr '\\000' 'a'\necho\nprintf '{\"type\":\"done\",\"ok\":true,\"final_text\":null}\\n'\n");
    let run = run_adapter(&adapter, &lab.opts("x")).unwrap();
    let events: Vec<AgentEvent> = run.events.iter().collect();
    assert_eq!(events, [AgentEvent::Done { ok: true, final_text: None }]);
    assert!(run.wait().ok);
    assert!(adapter.lines.lock().unwrap().iter().all(|l| l.len() < 100));
}

fn is_alive(pid: i32) -> bool {
    rustix::process::Pid::from_raw(pid).is_some_and(|p| rustix::process::test_kill_process(p).is_ok())
}

fn wait_dead(pid: i32) {
    let started = Instant::now();
    while is_alive(pid) {
        assert!(started.elapsed() < Duration::from_secs(5), "process {pid} still runs");
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn read_pid(path: &Path) -> i32 {
    let started = Instant::now();
    loop {
        if let Some(pid) = std::fs::read_to_string(path).ok().and_then(|t| t.trim().parse().ok()) {
            return pid;
        }
        assert!(started.elapsed() < Duration::from_secs(5), "{} was not written", path.display());
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn cancel_stops_the_whole_group() {
    let lab = Lab::new();
    // A background child ignores SIGINT (as in any non-interactive shell): SIGTERM gets it.
    let adapter = lab.script("agent", "sleep 30 &\necho $! > child.pid\nwait\n");
    let run = run_adapter(&adapter, &lab.opts("x")).unwrap();
    let child = read_pid(&lab.path("child.pid"));
    let started = Instant::now();
    run.cancel_with(CancelTimings { term_after: Duration::from_millis(300), kill_after: Duration::from_secs(5) });
    let events: Vec<AgentEvent> = run.events.iter().collect();
    let result = run.wait();
    wait_dead(child);
    assert!(started.elapsed() < Duration::from_secs(4), "SIGKILL was not needed");
    assert!(result.cancelled && !result.ok);
    // `sh` ends on SIGINT (by the signal or with 130, depending on the shell). Started with
    // SIGINT ignored (`cargo test &`, `nohup`), `sh` ignores it too and SIGTERM ends it.
    let by = if craftcrew_testkit::sigint_ignored() { 15 } else { 2 };
    assert!(result.signal == Some(by) || result.exit_code.is_some_and(|c| c != 0), "{result:?}");
    assert!(matches!(&events[0], AgentEvent::Error { message } if message == "Claude Code was cancelled without a result"), "{events:?}");
}

#[test]
fn cancel_ends_with_sigkill_when_signals_are_ignored() {
    let lab = Lab::new();
    let adapter = lab.script("agent", "trap '' INT TERM\nsleep 30 &\necho $! > child.pid\nwhile :; do sleep 1; done\n");
    let run = run_adapter(&adapter, &lab.opts("x")).unwrap();
    let child = read_pid(&lab.path("child.pid"));
    let leader = i32::try_from(run.pid()).unwrap();
    let started = Instant::now();
    run.cancel_with(CancelTimings { term_after: Duration::from_millis(300), kill_after: Duration::from_millis(300) });
    run.cancel(); // a second cancel changes nothing
    let result = run.wait();
    let took = started.elapsed();
    wait_dead(child);
    assert!(!is_alive(leader));
    assert_eq!(result.signal, Some(9));
    assert!(took >= Duration::from_millis(600), "SIGINT → 300 ms → SIGTERM → 300 ms → SIGKILL, took {took:?}");
    assert!(took < Duration::from_secs(5), "{took:?}");
}

#[test]
fn default_cancel_timings() {
    assert_eq!(CancelTimings::default(), CancelTimings { term_after: Duration::from_secs(5), kill_after: Duration::from_secs(10) });
}

#[test]
fn a_missing_agent_is_an_error() {
    let lab = Lab::new();
    let adapter = ScriptAdapter { kind: AgentKind::Codex, bin: lab.path("missing"), lines: Arc::default() };
    let err = run_adapter(&adapter, &lab.opts("x")).unwrap_err();
    assert!(err.to_string().contains("missing"), "{err}");
}

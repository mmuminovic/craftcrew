//! Running an agent: the life cycle every adapter shares.
//!
//! [`run_adapter`] starts the command through [`spawn_agent_process`] (cleaned environment, own
//! process group, no shell), writes the prompt to stdin and closes it, and then:
//!
//! - a thread reads stdout line by line (`read_until`, bytes → `from_utf8_lossy`, so nothing
//!   assumes UTF-8; a line over [`MAX_LINE_BYTES`] is skipped) and sends the parser's events;
//! - a thread keeps the last [`STDERR_LINES`] lines of stderr;
//! - a waiter thread reaps the process and sends what the output did not: `LimitReached` when
//!   [`detect_limit`] finds the usage limit in an error, stderr or a failed result, and `Error` +
//!   `Done { ok: false }` when the agent ended without `Done`.
//!
//! Events arrive on [`AgentRun::events`] (an `mpsc` channel, closed when the run is over), so a
//! consumer reads them to the end and then calls [`AgentRun::wait`]. [`AgentRun::cancel`] stops
//! the whole process group: SIGINT, SIGTERM after [`CancelTimings::term_after`], SIGKILL after
//! [`CancelTimings::kill_after`] more. A soft signal that cannot be delivered while the group is
//! still there (Windows: `taskkill` without `/F` on a console program) goes straight to the forced
//! end.

use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::Duration;

use craftcrew_proto::{AgentEvent, AgentKind};

use crate::adapter::{AgentAdapter, AgentRunOptions, LineParser};
use crate::limits::{LimitInfo, detect_limit};
use crate::spawn::{AgentStdin, GroupSignal, SpawnError, SpawnOptions, group_exists, path_with_bin_dir, signal_process_group, spawn_agent_process};

/// Lines of stderr kept for the result and error messages.
pub const STDERR_LINES: usize = 200;
/// A longer stdout line is skipped rather than held in memory.
pub const MAX_LINE_BYTES: usize = 16 * 1024 * 1024;
/// A longer stderr line is cut.
const STDERR_LINE_CHARS: usize = 4096;

#[derive(Debug, thiserror::Error)]
pub enum RunError {
    #[error("{} (`{}`) was not found on PATH or in the usual folders", agent_name(*.0), .0.as_str())]
    NotFound(AgentKind),
    #[error(transparent)]
    Spawn(#[from] SpawnError),
    #[error("cannot start a thread for the agent: {0}")]
    Thread(std::io::Error),
}

fn agent_name(agent: AgentKind) -> &'static str {
    match agent {
        AgentKind::Claude => "Claude Code",
        AgentKind::Codex => "Codex",
        AgentKind::Gemini => "Gemini",
    }
}

/// How [`AgentRun::cancel`] escalates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CancelTimings {
    /// From SIGINT to SIGTERM.
    pub term_after: Duration,
    /// From SIGTERM to SIGKILL.
    pub kill_after: Duration,
}

impl Default for CancelTimings {
    fn default() -> Self {
        Self { term_after: Duration::from_secs(5), kill_after: Duration::from_secs(10) }
    }
}

/// How a run ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentResult {
    pub agent: AgentKind,
    /// The exit code; `None` when a signal ended it.
    pub exit_code: Option<i32>,
    pub signal: Option<i32>,
    /// The agent said it succeeded (`Done { ok: true }`) and exited with 0.
    pub ok: bool,
    /// [`AgentRun::cancel`] was called.
    pub cancelled: bool,
    pub session_id: Option<String>,
    pub final_text: Option<String>,
    /// The usage limit, if the run hit it.
    pub limit: Option<LimitInfo>,
    /// The agent used up its turns (`max_turns`): the run is not `ok`, `final_text` says so for
    /// the user, and the conversation (`session_id`) can go on.
    pub out_of_turns: bool,
    /// The last [`STDERR_LINES`] lines of stderr.
    pub stderr_tail: Vec<String>,
}

/// A running agent.
pub struct AgentRun {
    /// Every event, in order; closed when the run is over.
    pub events: Receiver<AgentEvent>,
    agent: AgentKind,
    pid: u32,
    cancelled: Arc<AtomicBool>,
    waiter: JoinHandle<AgentResult>,
}

impl std::fmt::Debug for AgentRun {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AgentRun").field("agent", &self.agent).field("pid", &self.pid).finish_non_exhaustive()
    }
}

/// Cancels a run from another thread (the one reading its events keeps the [`AgentRun`]).
#[derive(Debug, Clone)]
pub struct Canceller {
    agent: AgentKind,
    pid: u32,
    cancelled: Arc<AtomicBool>,
}

impl Canceller {
    pub fn cancel(&self) {
        self.cancel_with(CancelTimings::default());
    }

    pub fn cancel_with(&self, timings: CancelTimings) {
        if self.cancelled.swap(true, Ordering::SeqCst) {
            return;
        }
        log::info!("{}: cancelling (group {})", agent_name(self.agent), self.pid);
        stop_group(self.pid, timings);
    }
}

impl AgentRun {
    pub fn canceller(&self) -> Canceller {
        Canceller { agent: self.agent, pid: self.pid, cancelled: Arc::clone(&self.cancelled) }
    }

    /// The agent's pid, which is also its process group.
    pub fn pid(&self) -> u32 {
        self.pid
    }

    /// Stop the agent and everything it started, with the default timings (SIGINT, 5 s,
    /// SIGTERM, 10 s, SIGKILL). Returns at once.
    pub fn cancel(&self) {
        self.cancel_with(CancelTimings::default());
    }

    pub fn cancel_with(&self, timings: CancelTimings) {
        self.canceller().cancel_with(timings);
    }

    /// Wait for the run to end. Read [`Self::events`] first (or from another thread): they are
    /// not kept anywhere else.
    pub fn wait(self) -> AgentResult {
        let agent = self.agent;
        let cancelled = self.cancelled.load(Ordering::SeqCst);
        self.waiter.join().unwrap_or_else(|_| AgentResult {
            agent,
            exit_code: None,
            signal: None,
            ok: false,
            cancelled,
            session_id: None,
            final_text: None,
            limit: None,
            out_of_turns: false,
            stderr_tail: vec!["craftcrew: the agent thread crashed".into()],
        })
    }
}

/// The signal that ended the process (Unix only).
fn exit_signal(status: &std::process::ExitStatus) -> Option<i32> {
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt as _;
        status.signal()
    }
    #[cfg(windows)]
    {
        let _ = status;
        None
    }
}

/// How often the escalation looks whether the group is gone.
const STOP_POLL: Duration = Duration::from_millis(50);

/// What stopping a process group needs from the system. The real one is [`OsGroup`]; the tests
/// give their own, so the order of the escalation is checked without a process and without
/// waiting.
trait GroupControl {
    /// Sends `signal`. `NotFound`: the group is gone; another error: it could not be delivered.
    fn signal(&mut self, signal: GroupSignal) -> std::io::Result<()>;
    /// Whether the group still has a process.
    fn exists(&mut self) -> bool;
    fn pause(&mut self, time: Duration);
}

/// The process group `pid` ([`signal_process_group`], [`group_exists`]).
struct OsGroup(u32);

impl GroupControl for OsGroup {
    fn signal(&mut self, signal: GroupSignal) -> std::io::Result<()> {
        signal_process_group(self.0, signal)
    }

    fn exists(&mut self) -> bool {
        group_exists(self.0)
    }

    fn pause(&mut self, time: Duration) {
        std::thread::sleep(time);
    }
}

/// How an escalation ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stopped {
    /// The group went away by itself after a soft signal, or was not there.
    Gone,
    /// The group was ended by force.
    Killed,
    /// Even the forced end could not be delivered and the group is still there.
    Failed,
}

/// Stops a group: [`GroupSignal::Interrupt`], [`GroupSignal::Terminate`] after
/// `timings.term_after`, [`GroupSignal::Kill`] after `timings.kill_after` more, each only while
/// the group is still there. The forced end is always reached unless the group goes away first:
///
/// - a soft signal that was delivered is given its time, and when the group outlives it the next
///   one follows;
/// - a soft signal that could **not** be delivered while the group is still there goes straight
///   to the forced end, without waiting. That is every cancel on Windows, where a console program
///   cannot be asked to close ("can only be terminated forcefully"). Reading that failure as
///   "the group is gone" left the whole process tree running.
fn escalate(group: &mut dyn GroupControl, timings: CancelTimings) -> Stopped {
    for (signal, wait) in [(GroupSignal::Interrupt, timings.term_after), (GroupSignal::Terminate, timings.kill_after)] {
        match group.signal(signal) {
            Ok(()) => {
                if gone_within(group, wait) {
                    return Stopped::Gone;
                }
                // A daemon started with SIGINT ignored (`cmd &` in a script, `nohup`) hands that to
                // its agents: the first signal then does nothing and the stop takes that much longer.
                log::info!("stopping: still running {} ms after {signal:?} (ignored or slow); going on", wait.as_millis());
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Stopped::Gone,
            Err(e) => {
                // A group of nothing but ended processes refuses a signal too (macOS: EPERM).
                if !group.exists() {
                    return Stopped::Gone;
                }
                log::info!("stopping: {signal:?} could not be sent ({e}); ending the group by force");
                break;
            }
        }
    }
    match group.signal(GroupSignal::Kill) {
        Ok(()) => Stopped::Killed,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Stopped::Gone,
        Err(_) if !group.exists() => Stopped::Gone,
        Err(e) => {
            log::warn!("stopping: the group could not be ended by force: {e}");
            Stopped::Failed
        }
    }
}

/// Waits up to `wait` for the group to go, looking every [`STOP_POLL`]; whether it went.
fn gone_within(group: &mut dyn GroupControl, wait: Duration) -> bool {
    let mut waited = Duration::ZERO;
    loop {
        if !group.exists() {
            return true;
        }
        if waited >= wait {
            return false;
        }
        let step = STOP_POLL.min(wait - waited);
        group.pause(step);
        waited += step;
    }
}

/// Stop the process group `pid` on a thread of its own ([`escalate`]): SIGINT, then SIGTERM and
/// SIGKILL after `timings`, until the group is gone; on Windows `taskkill /T`, then `/F`.
fn stop_group(pid: u32, timings: CancelTimings) {
    let stop = move || {
        let end = escalate(&mut OsGroup(pid), timings);
        log::debug!("stopping: group {pid}: {end:?}");
    };
    if let Err(e) = std::thread::Builder::new().name("agent-stop".into()).spawn(stop) {
        log::warn!("stopping: the thread did not start ({e}); sending SIGKILL now");
        let _ = signal_process_group(pid, GroupSignal::Kill);
    }
}

/// Start `adapter` with `opts`.
pub fn run_adapter(adapter: &dyn AgentAdapter, opts: &AgentRunOptions) -> Result<AgentRun, RunError> {
    run_adapter_with(adapter, opts, CancelTimings::default())
}

/// [`run_adapter`], with how a run that stops itself (it went over its turn limit) is escalated:
/// `stop` instead of the default timings.
pub fn run_adapter_with(adapter: &dyn AgentAdapter, opts: &AgentRunOptions, stop: CancelTimings) -> Result<AgentRun, RunError> {
    let agent = adapter.kind();
    let spec = adapter.build_command(opts);
    let bin = resolve_bin(agent, &spec.bin)?;
    let mut extra_env: Vec<(String, String)> = path_with_bin_dir(&bin).into_iter().collect();
    // How long the CLI waits for the hub; what the caller set itself comes after and wins.
    extra_env.extend(crate::env::tool_deadline(agent, opts.mcp_tool_deadline));
    // A `PATH` of the caller's (the media programs first) still starts with the CLI's own folder.
    extra_env.extend(opts.extra_env.iter().map(|(name, value)| match name.as_str() {
        "PATH" => (name.clone(), crate::spawn::path_with_dir_first(&bin, value)),
        _ => (name.clone(), value.clone()),
    }));
    let stdin = spec.stdin.map_or(AgentStdin::Null, |s| AgentStdin::Bytes(s.into_bytes()));
    let mut process = spawn_agent_process(&bin, &spec.args, SpawnOptions { cwd: Some(opts.cwd.clone()), stdin, extra_env })?;
    let pid = process.pid();

    let (tx, rx) = mpsc::channel();
    let stderr_tail = Arc::new(Mutex::new(VecDeque::with_capacity(STDERR_LINES)));
    let spawn = |name: &str, f: Box<dyn FnOnce() -> Summary + Send>| std::thread::Builder::new().name(name.into()).spawn(f);
    let stdout_thread = {
        let stdout = process.child.stdout.take();
        let parser = adapter.new_parser(opts);
        let tx = tx.clone();
        spawn("agent-stdout", Box::new(move || read_stdout(agent, pid, stop, stdout, parser, &tx)))
    };
    let stderr_thread = {
        let stderr = process.child.stderr.take();
        let tail = Arc::clone(&stderr_tail);
        std::thread::Builder::new().name("agent-stderr".into()).spawn(move || read_stderr(agent, stderr, &tail))
    };
    let (stdout_thread, stderr_thread) = match (stdout_thread, stderr_thread) {
        (Ok(o), Ok(e)) => (o, e),
        (Err(e), _) | (_, Err(e)) => {
            let _ = process.signal_group(GroupSignal::Kill);
            let _ = process.child.wait();
            return Err(RunError::Thread(e));
        }
    };

    let cancelled = Arc::new(AtomicBool::new(false));
    let waiter = {
        let cancelled = Arc::clone(&cancelled);
        std::thread::Builder::new()
            .name("agent-wait".into())
            .spawn(move || {
                let summary = stdout_thread.join().unwrap_or_default();
                let status = process.child.wait();
                let _ = stderr_thread.join();
                let stderr_tail: Vec<String> = stderr_tail.lock().unwrap_or_else(PoisonError::into_inner).iter().cloned().collect();
                finish(agent, summary, status, stderr_tail, cancelled.load(Ordering::SeqCst), &tx)
            })
            .map_err(RunError::Thread)?
    };
    Ok(AgentRun { events: rx, agent, pid, cancelled, waiter })
}

/// A bare name (`claude`) is looked up like the subscription check does; a path is used as is.
fn resolve_bin(agent: AgentKind, bin: &Path) -> Result<PathBuf, RunError> {
    if bin.components().count() > 1 || bin.is_absolute() {
        return Ok(bin.to_path_buf());
    }
    if bin == Path::new(crate::auth::bin_name(agent)) {
        return crate::auth::locate(agent).ok_or(RunError::NotFound(agent));
    }
    Ok(bin.to_path_buf())
}

/// What stdout said that the result needs.
#[derive(Debug, Default)]
struct Summary {
    session_id: Option<String>,
    done: Option<(bool, Option<String>)>,
    limit: Option<LimitInfo>,
    /// The parser said the run stopped at its turns.
    out_of_turns: bool,
}

impl Summary {
    /// Note `event`; a usage limit in an error or a failed result gives a `LimitReached` too.
    fn note(&mut self, agent: AgentKind, event: &AgentEvent) -> Option<AgentEvent> {
        let failure = match event {
            AgentEvent::SessionStarted { session_id } => {
                self.session_id = Some(session_id.clone());
                None
            }
            AgentEvent::Done { ok, final_text } => {
                self.done = Some((*ok, final_text.clone()));
                final_text.as_deref().filter(|_| !ok)
            }
            AgentEvent::Error { message } => Some(message.as_str()),
            AgentEvent::LimitReached { resets_at_ms, raw } => {
                self.limit.get_or_insert(LimitInfo { agent, resets_at_ms: *resets_at_ms, raw: raw.clone(), pattern: "parser" });
                None
            }
            _ => None,
        };
        if self.limit.is_some() {
            return None;
        }
        let limit = detect_limit(agent, failure?)?;
        let event = limit.event();
        self.limit = Some(limit);
        Some(event)
    }
}

fn read_stdout(
    agent: AgentKind,
    pid: u32,
    stop: CancelTimings,
    stdout: Option<impl Read>,
    mut parser: Box<dyn LineParser>,
    tx: &Sender<AgentEvent>,
) -> Summary {
    let mut summary = Summary::default();
    let mut stopping = false;
    let Some(stdout) = stdout else { return summary };
    let mut reader = BufReader::new(stdout);
    let mut buf = Vec::new();
    loop {
        buf.clear();
        let read = (&mut reader).take(MAX_LINE_BYTES as u64).read_until(b'\n', &mut buf);
        match read {
            Ok(0) => break,
            Ok(_) => {}
            Err(e) => {
                log::debug!("{agent}: reading the output stopped: {e}");
                break;
            }
        }
        if !buf.ends_with(b"\n") && buf.len() >= MAX_LINE_BYTES {
            log::debug!("{agent}: a line longer than {MAX_LINE_BYTES} B was skipped");
            let _ = reader.skip_until(b'\n');
            continue;
        }
        let line = String::from_utf8_lossy(&buf);
        let line = line.trim_end_matches(['\n', '\r']);
        if line.trim().is_empty() {
            continue;
        }
        for event in parser.parse_line(line) {
            let extra = summary.note(agent, &event);
            // A consumer that stopped listening does not stop the run.
            let _ = tx.send(event);
            if let Some(extra) = extra {
                let _ = tx.send(extra);
            }
        }
        summary.out_of_turns = parser.out_of_turns();
        if !stopping && let Some(why) = parser.stop_reason() {
            stopping = true;
            log::info!("{agent}: stopping (group {pid}): {why}");
            stop_group(pid, stop);
        }
    }
    summary
}

fn read_stderr(agent: AgentKind, stderr: Option<impl Read>, tail: &Mutex<VecDeque<String>>) {
    let Some(stderr) = stderr else { return };
    let mut reader = BufReader::new(stderr);
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match (&mut reader).take(MAX_LINE_BYTES as u64).read_until(b'\n', &mut buf) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        let line: String = String::from_utf8_lossy(&buf).trim_end_matches(['\n', '\r']).chars().take(STDERR_LINE_CHARS).collect();
        log::debug!("{agent} stderr: {line}");
        let mut tail = tail.lock().unwrap_or_else(PoisonError::into_inner);
        if tail.len() == STDERR_LINES {
            tail.pop_front();
        }
        tail.push_back(line);
    }
}

/// The result, and the events stdout did not send.
fn finish(
    agent: AgentKind,
    mut summary: Summary,
    status: std::io::Result<std::process::ExitStatus>,
    stderr_tail: Vec<String>,
    cancelled: bool,
    tx: &Sender<AgentEvent>,
) -> AgentResult {
    let (exit_code, signal) = match &status {
        Ok(s) => (s.code(), exit_signal(s)),
        Err(e) => {
            log::warn!("{agent}: cannot wait for the process: {e}");
            (None, None)
        }
    };
    let succeeded = exit_code == Some(0);
    if summary.limit.is_none() && !succeeded {
        summary.limit = detect_limit(agent, &stderr_tail.join("\n"));
        if let Some(limit) = &summary.limit {
            let _ = tx.send(limit.event());
        }
    }
    let (said_ok, final_text) = match summary.done.take() {
        Some(done) => done,
        None => {
            let how = match (exit_code, signal) {
                _ if cancelled => "was cancelled".to_owned(),
                (Some(code), _) => format!("exited with code {code}"),
                (None, Some(sig)) => format!("was stopped by signal {sig}"),
                (None, None) => "exited".to_owned(),
            };
            let last = stderr_tail.iter().rev().find(|l| !l.trim().is_empty());
            let message = match last {
                // `agy` without a sign-in: what to do rather than its own words.
                _ if agent == AgentKind::Gemini && stderr_tail.iter().any(|l| crate::auth::is_gemini_auth_error(l)) => {
                    crate::auth::GEMINI_NOT_LOGGED_IN.to_owned()
                }
                Some(line) => format!("{} {how} without a result: {line}", agent_name(agent)),
                None => format!("{} {how} without a result", agent_name(agent)),
            };
            // Not signed in: that is the task's error, not the CLI's own last words.
            let final_text = (message == crate::auth::GEMINI_NOT_LOGGED_IN).then(|| message.clone());
            let _ = tx.send(AgentEvent::Error { message });
            let _ = tx.send(AgentEvent::Done { ok: false, final_text: final_text.clone() });
            (false, final_text)
        }
    };
    // Signed out in the middle of a trusted pass: the next task is checked, not started.
    if final_text.as_deref() == Some(crate::auth::GEMINI_NOT_LOGGED_IN) {
        crate::auth::forget_pass(agent);
    }
    AgentResult {
        agent,
        exit_code,
        signal,
        ok: said_ok && succeeded && !cancelled,
        cancelled,
        session_id: summary.session_id,
        final_text,
        // Not when it was cancelled, and a usage limit says more than the turns.
        out_of_turns: summary.out_of_turns && !cancelled && summary.limit.is_none(),
        limit: summary.limit,
        stderr_tail,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;

    use super::*;

    /// One thing the escalation did.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Did {
        Sent(GroupSignal),
        Waited(Duration),
    }

    /// A process group played by a script: how each signal is answered, and after how much
    /// waiting (if ever) the group goes away by itself.
    struct Scripted {
        /// The answer to each signal in turn (`None` when the script ran out: delivered).
        answers: VecDeque<Result<(), std::io::ErrorKind>>,
        /// The group is gone once this much was waited; `None`: it stays until ended by force.
        gone_after: Option<Duration>,
        waited: Duration,
        killed: bool,
        did: Vec<Did>,
    }

    impl Scripted {
        fn new(answers: &[Result<(), std::io::ErrorKind>], gone_after: Option<Duration>) -> Self {
            Self { answers: answers.iter().copied().collect(), gone_after, waited: Duration::ZERO, killed: false, did: Vec::new() }
        }

        /// What was sent, in order.
        fn sent(&self) -> Vec<GroupSignal> {
            self.did.iter().filter_map(|d| if let Did::Sent(s) = d { Some(*s) } else { None }).collect()
        }

        /// The waiting between the signals, joined: one entry per signal that was waited after.
        fn waits(&self) -> Vec<Duration> {
            let mut waits = Vec::new();
            let mut current: Option<Duration> = None;
            for d in &self.did {
                match d {
                    Did::Waited(t) => current = Some(current.unwrap_or_default() + *t),
                    Did::Sent(_) => waits.extend(current.take()),
                }
            }
            waits.extend(current);
            waits
        }
    }

    impl GroupControl for Scripted {
        fn signal(&mut self, signal: GroupSignal) -> std::io::Result<()> {
            self.did.push(Did::Sent(signal));
            let answer = self.answers.pop_front().unwrap_or(Ok(()));
            if answer.is_ok() && signal == GroupSignal::Kill {
                self.killed = true;
            }
            answer.map_err(|kind| std::io::Error::new(kind, "scripted"))
        }

        fn exists(&mut self) -> bool {
            !self.killed && self.gone_after.is_none_or(|t| self.waited < t)
        }

        fn pause(&mut self, time: Duration) {
            self.waited += time;
            self.did.push(Did::Waited(time));
        }
    }

    const TIMINGS: CancelTimings = CancelTimings { term_after: Duration::from_secs(5), kill_after: Duration::from_secs(10) };
    use GroupSignal::{Interrupt, Kill, Terminate};

    /// Windows: `taskkill` without `/F` cannot close a console program ("can only be terminated
    /// forcefully"), and the process is still there. The forced end follows at once. Before, the
    /// failure was read as "the group is gone" and nothing more was sent.
    #[test]
    fn a_soft_signal_that_fails_goes_straight_to_the_forced_end() {
        let mut group = Scripted::new(&[Err(std::io::ErrorKind::Other)], None);
        assert_eq!(escalate(&mut group, TIMINGS), Stopped::Killed);
        assert_eq!(group.sent(), [Interrupt, Kill]);
        assert!(group.waits().is_empty(), "no waiting for a signal that never arrived: {:?}", group.did);
        assert!(group.killed);
    }

    /// The soft signals are delivered but the process stays (it ignores them, or on Windows it
    /// has a window and does not close): each gets its time, then the forced end.
    #[test]
    fn a_group_that_stays_is_ended_by_force_after_both_waits() {
        let mut group = Scripted::new(&[], None);
        assert_eq!(escalate(&mut group, TIMINGS), Stopped::Killed);
        assert_eq!(group.sent(), [Interrupt, Terminate, Kill]);
        assert_eq!(group.waits(), [TIMINGS.term_after, TIMINGS.kill_after]);
        assert_eq!(group.did.last(), Some(&Did::Sent(Kill)), "nothing after the forced end");
        // The first soft signal is delivered, the second is not: force without the second wait.
        let mut group = Scripted::new(&[Ok(()), Err(std::io::ErrorKind::PermissionDenied)], None);
        assert_eq!(escalate(&mut group, TIMINGS), Stopped::Killed);
        assert_eq!(group.sent(), [Interrupt, Terminate, Kill]);
        assert_eq!(group.waits(), [TIMINGS.term_after]);
    }

    /// A group that goes away is left alone: nothing is sent to a pid that may be someone else's.
    #[test]
    fn a_group_that_goes_gets_no_further_signal() {
        // After the first signal, within its time.
        let mut group = Scripted::new(&[], Some(Duration::from_millis(120)));
        assert_eq!(escalate(&mut group, TIMINGS), Stopped::Gone);
        assert_eq!(group.sent(), [Interrupt]);
        assert_eq!(group.waits(), [Duration::from_millis(150)], "seen at the next look, every 50 ms");
        // Only after the second.
        let mut group = Scripted::new(&[], Some(TIMINGS.term_after + Duration::from_secs(1)));
        assert_eq!(escalate(&mut group, TIMINGS), Stopped::Gone);
        assert_eq!(group.sent(), [Interrupt, Terminate]);
        // Already gone when cancelled.
        let mut group = Scripted::new(&[Err(std::io::ErrorKind::NotFound)], None);
        assert_eq!(escalate(&mut group, TIMINGS), Stopped::Gone);
        assert_eq!(group.sent(), [Interrupt]);
        // Gone between the waits: the next signal finds nothing.
        let mut group = Scripted::new(&[Ok(()), Err(std::io::ErrorKind::NotFound)], None);
        assert_eq!(escalate(&mut group, TIMINGS), Stopped::Gone);
        assert_eq!(group.sent(), [Interrupt, Terminate]);
        // A signal refused by a group that has only ended processes left (macOS) is not a reason
        // for force.
        let mut group = Scripted::new(&[Err(std::io::ErrorKind::PermissionDenied)], Some(Duration::ZERO));
        assert_eq!(escalate(&mut group, TIMINGS), Stopped::Gone);
        assert_eq!(group.sent(), [Interrupt]);
    }

    /// The forced end itself can fail (access denied): that is said, not taken for success.
    #[test]
    fn a_forced_end_that_fails_is_reported() {
        let denied = Err(std::io::ErrorKind::PermissionDenied);
        let mut group = Scripted::new(&[denied, denied], None);
        assert_eq!(escalate(&mut group, TIMINGS), Stopped::Failed);
        assert_eq!(group.sent(), [Interrupt, Kill]);
        // Zero timings (a test's, or a caller in a hurry) still send all three in order.
        let mut group = Scripted::new(&[], None);
        let now = CancelTimings { term_after: Duration::ZERO, kill_after: Duration::ZERO };
        assert_eq!(escalate(&mut group, now), Stopped::Killed);
        assert_eq!(group.sent(), [Interrupt, Terminate, Kill]);
        assert!(group.waits().is_empty());
    }
}

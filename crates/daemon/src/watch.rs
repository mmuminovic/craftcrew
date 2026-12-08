//! Whether a running part of a session still gives signs of life, and how long its run takes.
//!
//! Nothing limits how long an agent's run takes, and a process that hangs says nothing: its task
//! would stay "running" for hours. So the runner keeps a [`Watch`] for every task it runs. Each
//! event of the task is a sign of life ([`Watch::sign`]) — the agent's own (text, a tool call, its
//! result) and the hub's for it (a job it follows reports progress, so a long export is not
//! silence). The scheduler looks at it on every round ([`Watch::look`]): silent for longer than
//! `sessions.stall_minutes`, the task is marked as stalled (told, not stopped; the next sign
//! takes the mark off); running for longer than `sessions.max_minutes`, it is stopped.
//!
//! Work the hub follows may be quiet for longer than an agent may: while the last sign is a
//! progress report, or the agent is in a call that only waits (`app_wait`, `media_job`), the
//! limit is `hub.job_minutes` when that is more. The time a task waits for the user's approval
//! is nobody's silence and is not counted, in either limit.

use std::time::{Duration, Instant};

use craftcrew_proto::AgentEvent;

/// The hub's tools that only wait for work that runs elsewhere, by the end of their name (an
/// agent's CLI names them with its own prefix: `mcp__craftcrew__app_wait`).
const WAITING_TOOLS: [&str; 2] = ["app_wait", "media_job"];

/// The limits of one look (`sessions.stall_minutes`, `hub.job_minutes`, `sessions.max_minutes`).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Limits {
    /// Silence after which a task is marked as stalled; `None`: never.
    pub stall: Option<Duration>,
    /// How long followed work may be silent, when that is more than `stall`.
    pub job: Duration,
    /// How long one run may take; `None`: as long as it does.
    pub run: Option<Duration>,
}

/// What a look found to do.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct Look {
    /// Just marked as stalled: silent for this long.
    pub stalled: Option<Duration>,
    /// Its run is over the limit, found now: stop it.
    pub over: bool,
}

/// What a task does now, for its progress.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Activity {
    pub tool: Option<String>,
    pub in_call: bool,
    pub idle: Duration,
    pub stalled: bool,
}

#[derive(Debug)]
pub(crate) struct Watch {
    /// When the run began, moved on by the time it waited for the user.
    began: Instant,
    last_sign: Instant,
    /// The last tool call the agent made.
    tool: Option<String>,
    /// That call has not answered yet.
    in_call: bool,
    /// The last sign came from work the hub follows, or the agent is in a call that waits.
    following: bool,
    stalled: bool,
    timed_out: bool,
    /// Since when it waits for the user's approval.
    held: Option<Instant>,
}

impl Default for Watch {
    fn default() -> Self {
        Self::new(Instant::now())
    }
}

impl Watch {
    pub(crate) fn new(now: Instant) -> Self {
        Self { began: now, last_sign: now, tool: None, in_call: false, following: false, stalled: false, timed_out: false, held: None }
    }

    /// An event of the task: a sign of life. `true`: it had been marked as stalled, and is not
    /// any more.
    pub(crate) fn sign(&mut self, event: &AgentEvent, now: Instant) -> bool {
        self.last_sign = now;
        match event {
            AgentEvent::ToolCall { name, .. } => {
                let tool = name.rsplit("__").next().unwrap_or(name);
                self.following = WAITING_TOOLS.contains(&tool);
                self.tool = Some(name.clone());
                self.in_call = true;
            }
            AgentEvent::Progress { .. } => self.following = true,
            AgentEvent::ToolResult { .. } => {
                self.in_call = false;
                self.following = false;
            }
            _ => self.following = false,
        }
        std::mem::take(&mut self.stalled)
    }

    /// The scheduler's look at a task that runs; `waits_for_user`: it waits for an approval.
    pub(crate) fn look(&mut self, waits_for_user: bool, limits: &Limits, now: Instant) -> Look {
        if waits_for_user {
            self.held.get_or_insert(now);
            return Look::default();
        }
        // The user answered: the wait was nobody's silence and no part of the run.
        if let Some(since) = self.held.take() {
            self.began += now.saturating_duration_since(since);
            self.last_sign = now;
        }
        let mut look = Look::default();
        let idle = now.saturating_duration_since(self.last_sign);
        let stall = limits.stall.map(|stall| if self.following { stall.max(limits.job) } else { stall });
        if !self.stalled && stall.is_some_and(|stall| idle >= stall) {
            self.stalled = true;
            look.stalled = Some(idle);
        }
        if !self.timed_out && limits.run.is_some_and(|run| now.saturating_duration_since(self.began) >= run) {
            self.timed_out = true;
            look.over = true;
        }
        look
    }

    /// Its run was stopped for taking too long.
    pub(crate) const fn timed_out(&self) -> bool {
        self.timed_out
    }

    pub(crate) fn activity(&self, now: Instant) -> Activity {
        // While it waits for the user the clock stands.
        let until = self.held.unwrap_or(now);
        Activity { tool: self.tool.clone(), in_call: self.in_call, idle: until.saturating_duration_since(self.last_sign), stalled: self.stalled }
    }
}

/// "21 min"; under a minute, "40 s".
fn span(time: Duration) -> String {
    match time.as_secs() {
        s @ 0..60 => format!("{s} s"),
        s => format!("{} min", s / 60),
    }
}

/// What a stalled task is told as (its event, the log): how long it was silent and what it did
/// last.
pub(crate) fn stalled_text(idle: Duration, tool: Option<&str>) -> String {
    let silent = span(idle);
    let last = tool.map(|t| format!(" Its last tool call: {t}.")).unwrap_or_default();
    format!("Stalled: no sign of life from the agent for {silent}.{last} It is not stopped: it may still be working; cancel it if it hangs.")
}

/// Why a run stopped for taking too long failed, for the user.
pub(crate) fn timed_out_text(id: &str, limit: Duration) -> String {
    format!(
        "The run took longer than {} (`sessions.max_minutes`) and was stopped. What it did so far stays: \"Continue\" (or `craftcrew resume {id}`) \
         goes on in the same conversation. For longer work in one go, raise the limit (`craftcrew config set sessions.max_minutes 0` turns it off).",
        span(limit)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const MIN: Duration = Duration::from_secs(60);
    const LIMITS: Limits = Limits { stall: Some(Duration::from_secs(20 * 60)), job: Duration::from_secs(60 * 60), run: None };

    fn call(name: &str) -> AgentEvent {
        AgentEvent::ToolCall { name: name.into(), input: json!({}) }
    }

    fn result() -> AgentEvent {
        AgentEvent::ToolResult { name: None, ok: true, summary: String::new() }
    }

    fn progress() -> AgentEvent {
        AgentEvent::Progress { text: "FilmCraft: file.exportMedia 42% (job 3, 35 s)".into(), done: Some(42), total: Some(100) }
    }

    #[test]
    fn silence_past_the_limit_marks_it_and_the_next_sign_takes_the_mark_off() {
        let t0 = Instant::now();
        let mut w = Watch::new(t0);
        assert!(!w.sign(&call("Bash"), t0 + MIN));
        assert_eq!(w.look(false, &LIMITS, t0 + 20 * MIN), Look::default(), "19 minutes of silence");
        // Marked once, with how long it was silent; the tool it is in is known.
        assert_eq!(w.look(false, &LIMITS, t0 + 21 * MIN), Look { stalled: Some(20 * MIN), over: false });
        assert_eq!(w.look(false, &LIMITS, t0 + 30 * MIN), Look::default());
        let now = w.activity(t0 + 30 * MIN);
        assert_eq!((now.tool.as_deref(), now.in_call, now.idle, now.stalled), (Some("Bash"), true, 29 * MIN, true));
        // It was only slow: the mark goes, and it can be marked again.
        assert!(w.sign(&result(), t0 + 31 * MIN));
        let now = w.activity(t0 + 32 * MIN);
        assert_eq!((now.tool.as_deref(), now.in_call, now.idle, now.stalled), (Some("Bash"), false, MIN, false));
        assert_eq!(w.look(false, &LIMITS, t0 + 51 * MIN), Look { stalled: Some(20 * MIN), over: false });
        // No limit: nothing is marked.
        let mut free = Watch::new(t0);
        assert_eq!(free.look(false, &Limits { stall: None, ..LIMITS }, t0 + 500 * MIN), Look::default());
    }

    #[test]
    fn a_task_that_reports_progress_is_not_stalled_and_followed_work_may_be_silent_for_longer() {
        let t0 = Instant::now();
        // A job that reports every few minutes: each report is a sign of life.
        let mut w = Watch::new(t0);
        w.sign(&call("mcp__craftcrew__app_call"), t0);
        for n in 1..=12u32 {
            assert!(!w.sign(&progress(), t0 + 5 * n * MIN));
            assert_eq!(w.look(false, &LIMITS, t0 + (5 * n + 4) * MIN), Look::default(), "after {n} reports");
        }
        // Its last word was a progress report: the hub follows the job, for `hub.job_minutes`.
        assert_eq!(w.look(false, &LIMITS, t0 + 119 * MIN), Look::default(), "59 minutes after the last report");
        assert_eq!(w.look(false, &LIMITS, t0 + 120 * MIN), Look { stalled: Some(60 * MIN), over: false });
        // A call that only waits is the same, before any report came.
        let mut waiting = Watch::new(t0);
        waiting.sign(&call("mcp__craftcrew__app_wait"), t0);
        assert_eq!(waiting.look(false, &LIMITS, t0 + 59 * MIN), Look::default());
        assert!(waiting.look(false, &LIMITS, t0 + 60 * MIN).stalled.is_some());
        // The call answered: the agent has the usual limit again. So has any other tool call.
        let mut back = Watch::new(t0);
        back.sign(&call("media_job"), t0);
        back.sign(&progress(), t0 + MIN);
        back.sign(&result(), t0 + 2 * MIN);
        assert_eq!(back.look(false, &LIMITS, t0 + 22 * MIN), Look { stalled: Some(20 * MIN), over: false });
        let mut other = Watch::new(t0);
        other.sign(&call("mcp__craftcrew__app_call"), t0);
        assert!(other.look(false, &LIMITS, t0 + 20 * MIN).stalled.is_some());
        // A job limit below the stall limit does not shorten it.
        let short = Limits { job: MIN, ..LIMITS };
        let mut w = Watch::new(t0);
        w.sign(&progress(), t0);
        assert_eq!(w.look(false, &short, t0 + 19 * MIN), Look::default());
    }

    #[test]
    fn a_run_over_its_limit_is_stopped_once_and_waiting_for_the_user_is_not_counted() {
        let t0 = Instant::now();
        let limits = Limits { run: Some(30 * MIN), ..LIMITS };
        let mut w = Watch::new(t0);
        w.sign(&AgentEvent::Text { text: "Working".into() }, t0 + 29 * MIN);
        assert_eq!(w.look(false, &limits, t0 + 29 * MIN), Look::default());
        assert_eq!(w.look(false, &limits, t0 + 30 * MIN), Look { stalled: None, over: true });
        assert!(w.timed_out());
        assert_eq!(w.look(false, &limits, t0 + 31 * MIN), Look::default(), "told once");

        // An hour of waiting for an approval: neither silence nor a part of the run.
        let mut w = Watch::new(t0);
        w.sign(&call("mcp__craftcrew__app_call"), t0 + 10 * MIN);
        assert_eq!(w.look(true, &limits, t0 + 11 * MIN), Look::default());
        assert_eq!(w.look(true, &limits, t0 + 70 * MIN), Look::default());
        assert_eq!(w.activity(t0 + 70 * MIN).idle, MIN, "the clock stands while it waits");
        assert_eq!(w.look(false, &limits, t0 + 71 * MIN), Look::default());
        assert!(!w.timed_out());
        assert_eq!(w.activity(t0 + 72 * MIN).idle, MIN);
        // 11 minutes ran before the wait: 19 more are left.
        assert_eq!(w.look(false, &limits, t0 + 89 * MIN), Look::default());
        assert_eq!(w.look(false, &limits, t0 + 90 * MIN), Look { stalled: None, over: true });
    }

    #[test]
    fn what_the_user_is_told() {
        assert_eq!(
            stalled_text(21 * MIN, Some("mcp__craftcrew__app_call")),
            "Stalled: no sign of life from the agent for 21 min. Its last tool call: mcp__craftcrew__app_call. It is not stopped: it may still be \
             working; cancel it if it hangs."
        );
        assert!(stalled_text(Duration::from_secs(2), None).starts_with("Stalled: no sign of life from the agent for 2 s. It is not stopped"));
        let text = timed_out_text("abc123", 90 * MIN);
        assert!(text.starts_with("The run took longer than 90 min (`sessions.max_minutes`) and was stopped."), "{text}");
        assert!(text.contains("`craftcrew resume abc123`"), "{text}");
    }
}

//! The window's notices: short messages at the bottom right about what the window asked for.
//! They queue (a second one does not replace the first), each has a tone, the good and the plain
//! ones leave after [`SHOWN_FOR`], an error stays until dismissed and keeps what the daemon said
//! under "Details". An error says what did not work and what to do, never a method's name.

use std::time::{Duration, Instant};

/// How long a notice that is not an error stays.
pub const SHOWN_FOR: Duration = Duration::from_secs(5);
/// The most notices kept; the oldest that is not an error goes first, then the oldest.
pub const MAX: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticeTone {
    /// Something asked for was done ("Tasks stopped: 2.").
    Ok,
    /// Something to know.
    Info,
    /// Something did not work; stays until dismissed.
    Error,
}

impl NoticeTone {
    pub const fn id(self) -> &'static str {
        match self {
            NoticeTone::Ok => "ok",
            NoticeTone::Info => "info",
            NoticeTone::Error => "error",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Notice {
    /// Tells the notices of the queue apart.
    pub id: u64,
    pub tone: NoticeTone,
    /// What happened, in plain words.
    pub text: String,
    /// What the daemon said, as it said it (the method and its error); under "Details".
    pub details: Option<String>,
    /// When it came (again: the same notice twice is one, counted).
    pub at: Instant,
    /// How many times it came.
    pub times: u32,
    /// "Details" is open.
    pub expanded: bool,
}

/// The queue, oldest first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Notices {
    items: Vec<Notice>,
    next: u64,
}

impl Notices {
    pub fn ok(&mut self, text: impl Into<String>) {
        self.push(NoticeTone::Ok, text.into(), None);
    }

    pub fn info(&mut self, text: impl Into<String>) {
        self.push(NoticeTone::Info, text.into(), None);
    }

    /// An error in plain words, with what the daemon said for "Details".
    pub fn error(&mut self, text: impl Into<String>, details: Option<String>) {
        self.push(NoticeTone::Error, text.into(), details);
    }

    /// A request that failed: `method` and the daemon's `error`, turned into plain words.
    pub fn failed(&mut self, method: &str, error: &str) {
        self.error(failure_text(method, error), Some(format!("{method}: {error}")));
    }

    fn push(&mut self, tone: NoticeTone, text: String, details: Option<String>) {
        // The same thing again (a request that keeps failing) is one notice, counted.
        if let Some(same) = self.items.iter_mut().find(|n| n.tone == tone && n.text == text) {
            same.times += 1;
            same.at = Instant::now();
            same.details = details.or(same.details.take());
            return;
        }
        self.next += 1;
        self.items.push(Notice { id: self.next, tone, text, details, at: Instant::now(), times: 1, expanded: false });
        while self.items.len() > MAX {
            let oldest = self.items.iter().position(|n| n.tone != NoticeTone::Error).unwrap_or(0);
            self.items.remove(oldest);
        }
    }

    /// Drops the notices whose time is over at `now` (errors never) and says how long until
    /// the next one goes.
    pub fn expire(&mut self, now: Instant) -> Option<Duration> {
        self.items.retain(|n| n.tone == NoticeTone::Error || now.saturating_duration_since(n.at) < SHOWN_FOR);
        self.items.iter().filter(|n| n.tone != NoticeTone::Error).map(|n| SHOWN_FOR.saturating_sub(now.saturating_duration_since(n.at))).min()
    }

    pub fn dismiss(&mut self, id: u64) {
        self.items.retain(|n| n.id != id);
    }

    pub fn clear(&mut self) {
        self.items.clear();
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn iter(&self) -> impl Iterator<Item = &Notice> {
        self.items.iter()
    }

    pub fn get_mut(&mut self, id: u64) -> Option<&mut Notice> {
        self.items.iter_mut().find(|n| n.id == id)
    }

    /// The newest notice.
    pub fn last(&self) -> Option<&Notice> {
        self.items.last()
    }

    /// The newest notice's text.
    pub fn last_text(&self) -> Option<&str> {
        self.last().map(|n| n.text.as_str())
    }

    /// The texts, oldest first.
    pub fn texts(&self) -> Vec<&str> {
        self.items.iter().map(|n| n.text.as_str()).collect()
    }
}

/// What a failed request means to the person: what did not work, then what to do (or, when the
/// daemon's own words are the best there is, those).
pub fn failure_text(method: &str, error: &str) -> String {
    let what = what_failed(method);
    let lower = error.to_lowercase();
    if lower.contains("not connected") || lower.contains("connection closed") || lower.contains("broken pipe") || lower.contains("connection reset") {
        format!("{what}. The daemon is not connected; CraftCrew reconnects by itself, then try again.")
    } else if lower.contains("timed out") || lower.contains("timeout") || lower.contains("did not answer") {
        format!("{what}. The daemon did not answer in time; try again.")
    } else if lower.contains("unknown method") {
        format!("{what}. The daemon is an older version than this window; restart CraftCrew so both are the same.")
    } else {
        let said = error.trim().trim_end_matches('.');
        if said.is_empty() { format!("{what}.") } else { format!("{what}: {said}.") }
    }
}

/// "Could not load the sessions" for `sessions.list` (no full stop).
pub fn what_failed(method: &str) -> &'static str {
    match method {
        "agents.install" => "Could not install the agent's CLI",
        "agents.limits" => "Could not read the subscription limits",
        "agents.models" => "Could not read the agent's models",
        "agents.sign_in" => "Could not start the sign-in",
        "app.read_commands" => "Could not read the app's commands",
        "app.review" => "Could not check the app",
        "approvals.decide" => "Could not send your decision",
        "approvals.list" => "Could not load what waits for approval",
        "apps.list" => "Could not load the apps",
        "apps.stop_started" => "Could not quit the apps CraftCrew started",
        "audit.list" => "Could not load the audit log",
        "config.all" | "config.get" => "Could not load the settings",
        "config.set" | "config.unset" => "Could not save the setting",
        "doctor" => "Could not check the agents and the apps",
        "recipes.cancel" => "Could not stop the recipe",
        "recipes.get" => "Could not load the recipe's run",
        "recipes.list" => "Could not load the recipes",
        "recipes.pick" => "Could not send your pick",
        "recipes.preview" => "Could not preview the recipe",
        "recipes.resume" => "Could not continue the recipe",
        "recipes.run" => "Could not start the recipe",
        "recipes.runs" => "Could not load the recipes' runs",
        "recipes.save" => "Could not save the recipe",
        "recipes.validate" => "Could not check the recipe",
        "sessions.delete" => "Could not delete the session",
        "sessions.get" => "Could not load the session",
        "sessions.list" => "Could not load the sessions",
        "sessions.rename" => "Could not rename the session",
        "sessions.send" => "Could not send the message",
        "sessions.set_mode" | "sessions.set_narrator" | "sessions.set_skills" => "Could not change the session's settings",
        "skills.list" => "Could not load the skills",
        "templates.list" => "Could not load the templates",
        "tasks.cancel" => "Could not stop the task",
        "tasks.cancel_all" => "Could not stop the tasks",
        "tasks.continue" => "Could not continue the task",
        "tasks.events" | "tasks.get" => "Could not load the task",
        "tasks.history" => "Could not load the tasks",
        "tasks.list" => "Could not load the tasks",
        "tasks.stats" => "Could not load today's numbers",
        "transfer" => "Could not start the transfer",
        "transfer.options" => "Could not ask the app what it has open",
        "updates.list" | "updates.self" => "Could not check for updates",
        "updates.self_apply" => "Could not start CraftCrew's update",
        other if other.starts_with("tts.") => "The narrator did not answer",
        other if other.starts_with("sessions.") => "The session did not take the change",
        other if other.starts_with("recipes.") => "The recipe did not take the change",
        other if other.starts_with("tasks.") => "The task did not take the change",
        other if other.starts_with("apps.") || other.starts_with("app.") => "The app did not take the request",
        _ => "A request to the daemon did not work",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_errors_are_two_notices_and_the_same_one_twice_is_one() {
        let mut n = Notices::default();
        n.failed("sessions.rename", "no session \"abc\"");
        n.failed("tasks.cancel", "the daemon is not connected");
        assert_eq!(
            n.texts(),
            [
                "Could not rename the session: no session \"abc\".",
                "Could not stop the task. The daemon is not connected; CraftCrew reconnects by itself, then try again."
            ]
        );
        assert_eq!(n.last().and_then(|x| x.details.as_deref()), Some("tasks.cancel: the daemon is not connected"));
        n.failed("sessions.rename", "no session \"abc\"");
        assert_eq!(n.len(), 2, "the same failure again is counted, not stacked");
        assert_eq!(n.iter().next().map(|x| x.times), Some(2));
    }

    #[test]
    fn errors_stay_and_the_others_leave() {
        let mut n = Notices::default();
        n.ok("Tasks stopped: 2.");
        n.info("Opening the folder.");
        n.error("Could not open the folder.", None);
        let now = Instant::now();
        let left = n.expire(now);
        assert_eq!(n.len(), 3);
        assert!(left.is_some_and(|d| d <= SHOWN_FOR && d > Duration::from_secs(4)), "the window wakes when the first one is due: {left:?}");
        assert_eq!(n.expire(now + SHOWN_FOR + Duration::from_millis(1)), None);
        assert_eq!(n.texts(), ["Could not open the folder."], "only the error stays");
        let id = n.last().map(|x| x.id).unwrap_or_default();
        n.dismiss(id);
        assert!(n.is_empty());
    }

    #[test]
    fn the_queue_is_bounded_and_keeps_errors_longest() {
        let mut n = Notices::default();
        n.error("first error", None);
        for i in 0..MAX + 3 {
            n.ok(format!("done {i}"));
        }
        assert_eq!(n.len(), MAX);
        assert_eq!(n.texts().first().copied(), Some("first error"));
        assert_eq!(n.last_text(), Some(format!("done {}", MAX + 2).as_str()));
    }

    #[test]
    fn an_error_says_what_failed_and_what_to_do_never_a_method() {
        for method in ["sessions.list", "recipes.list", "tasks.history", "audit.list", "tts.preview", "sessions.fork", "something.new"] {
            for error in ["the daemon is not connected", "request timed out", "unknown method \"x\"", "disk full", ""] {
                let text = failure_text(method, error);
                assert!(!text.contains(method), "{text}");
                assert!(text.ends_with('.') && text.starts_with(char::is_uppercase), "{text}");
            }
        }
        assert_eq!(failure_text("tasks.history", "disk full."), "Could not load the tasks: disk full.");
        assert_eq!(failure_text("recipes.list", "request timed out"), "Could not load the recipes. The daemon did not answer in time; try again.");
    }
}

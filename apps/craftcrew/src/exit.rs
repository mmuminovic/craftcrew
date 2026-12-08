//! How `craftcrew` ends: exit codes a script can rely on, and errors as JSON with `--json`.
//!
//! | code | meaning |
//! |---|---|
//! | 0 | done |
//! | 1 | failed (anything not named below) |
//! | 2 | wrong usage: an unknown command or option, a missing or invalid argument |
//! | 3 | the daemon is not available: it does not run and cannot be started, does not answer, went away, or is another version |
//! | 4 | not found: no task, session, recipe, recipe run, template, skill or approval with that name |
//! | 5 | the work the command followed failed or was cancelled (a task, a recipe run, a message, work in phases) |
//! | 6 | the work the command followed stopped for you: a plan or a phase waits for a decision, or the agent asked questions (or "shall I start?") instead of working |
//! | 130 | left with a second Ctrl+C |
//!
//! Most errors are plain text made far from `main_from`. One made where its kind is known is
//! marked there ([`with`]); the rest are told apart by how the message starts ([`classify`]): the
//! connection errors of `craftcrew-ipc` and the daemon's "no task …" answers have fixed texts,
//! which the tests here hold in place.

use std::sync::{Mutex, PoisonError};

/// How a command ended, when not well.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exit {
    Failure = 1,
    Usage = 2,
    NoDaemon = 3,
    NotFound = 4,
    TaskFailed = 5,
    Waits = 6,
}

impl Exit {
    pub const fn code(self) -> u8 {
        self as u8
    }

    /// The name in `--json` errors (`kind`).
    pub const fn kind(self) -> &'static str {
        match self {
            Self::Failure => "failed",
            Self::Usage => "usage",
            Self::NoDaemon => "daemon_unavailable",
            Self::NotFound => "not_found",
            Self::TaskFailed => "task_failed",
            Self::Waits => "waits_for_user",
        }
    }
}

/// The codes, for `craftcrew --help`.
pub const HELP: &str = "Exit codes: 0 done · 1 failed · 2 wrong usage · 3 the daemon is not available · 4 not found (task, session,\n\
                        recipe, template, …) · 5 the task (or recipe, or message) failed or was cancelled · 6 the work stopped for you\n\
                        (a plan or a phase waits for your decision, or the agent asks before it starts) · 130 left with Ctrl+C.\n\
                        With --json an error is one JSON object on stdout: {\"error\": \"…\", \"kind\": \"not_found\", \"exit_code\": 4}.";

/// The last error marked with its kind, with its message: a mark counts only for that message,
/// so one whose error was handled on the way does not colour a later, different error.
static MARKED: Mutex<Option<(Exit, String)>> = Mutex::new(None);

/// `message`, marked to end the command with `exit`: `Err(exit::with(Exit::TaskFailed, …))`.
pub fn with(exit: Exit, message: impl Into<String>) -> String {
    let message = message.into();
    *MARKED.lock().unwrap_or_else(PoisonError::into_inner) = Some((exit, message.clone()));
    message
}

/// The error of a command whose work stopped for the user: nothing more to say (the command has
/// printed where the work stands), only the exit code.
pub fn waits() -> String {
    said(Exit::Waits)
}

/// The error of a command that has printed its answer and still did not end well (a check whose
/// rows say what is wrong, with `--json`): nothing more is printed, only the exit code is `exit`,
/// so stdout holds one JSON document.
pub fn said(exit: Exit) -> String {
    with(exit, String::new())
}

/// How a command that failed with `message` ends.
pub fn of(message: &str) -> Exit {
    match MARKED.lock().unwrap_or_else(PoisonError::into_inner).as_ref() {
        Some((exit, marked)) if marked == message => *exit,
        _ => classify(message),
    }
}

/// How the connection errors of `craftcrew_ipc::IpcError` start (and the CLI's own for a lost
/// connection).
const NO_DAEMON: [&str; 9] = [
    "connection to the daemon:",
    "cannot connect to ",
    "the daemon closed the connection",
    "the daemon did not answer within ",
    "the running daemon speaks protocol ",
    "the socket path is too long",
    "the connection to the daemon was lost",
    "the connection to the CraftCrew daemon was lost",
    "cannot start the daemon",
];

/// What the daemon has no such one of, in its answers `no <thing> "<id>"`.
const THINGS: [&str; 8] = ["task", "session", "project", "recipe run", "recipe", "template", "skill", "approval"];

/// The kind of an unmarked error, by how its message starts.
pub fn classify(message: &str) -> Exit {
    // `craftcrew_proto::ParseError`: an argument that is not one of an enum's names.
    if message.starts_with("unknown value \"") && message.contains("; allowed values: ") {
        return Exit::Usage;
    }
    if NO_DAEMON.iter().any(|start| message.starts_with(start)) {
        return Exit::NoDaemon;
    }
    let not_found = message.strip_prefix("no ").is_some_and(|rest| {
        THINGS.iter().any(|thing| rest.strip_prefix(thing).is_some_and(|after| after.starts_with(" \"") || after.starts_with(" #")))
    });
    if not_found { Exit::NotFound } else { Exit::Failure }
}

/// The error as `--json` prints it.
pub fn json(message: &str, exit: Exit) -> serde_json::Value {
    serde_json::json!({"error": message, "kind": exit.kind(), "exit_code": exit.code()})
}

#[cfg(test)]
mod tests {
    use craftcrew_ipc::IpcError;

    use super::*;

    /// Every way the connection to the daemon fails is "the daemon is not available"; an answer
    /// of the daemon is not.
    #[test]
    fn connection_errors_are_the_daemon_not_available() {
        let io = || std::io::Error::from(std::io::ErrorKind::BrokenPipe);
        for e in [
            IpcError::Io(io()),
            IpcError::Connect { path: "/tmp/x.sock".into(), source: io() },
            IpcError::PathTooLong { path: "/tmp/x.sock".into(), len: 200 },
            IpcError::Closed,
            IpcError::Timeout(30),
            IpcError::Protocol { daemon: 2, client: 1 },
        ] {
            assert_eq!(classify(&e.to_string()), Exit::NoDaemon, "{e}");
        }
        assert_eq!(classify(&IpcError::Remote("task ab12 is still running".into()).to_string()), Exit::Failure);
        assert_eq!(classify(&IpcError::TooLong.to_string()), Exit::Failure);
    }

    #[test]
    fn the_daemons_no_such_answers_are_not_found() {
        for message in [
            "no task \"ab12\"",
            "no session \"s1\"",
            "no recipe run \"r9\"",
            "no recipe \"poster\" (there are: better-of-two); a path to a .toml file works too",
            "no template \"x\" (`craftcrew templates list` lists them)",
            "no skill \"x\"; there are: brand-kit",
            "no approval #7",
            &craftcrew_core::db::DbError::TaskNotFound("ab".into()).to_string(),
            &craftcrew_core::db::DbError::SessionNotFound("s".into()).to_string(),
        ] {
            assert_eq!(classify(message), Exit::NotFound, "{message}");
        }
        for message in ["no ArtCraft app is installed (`craftcrew install <app>`)", "no answer within 30 s", "nothing to do", "no tasks"] {
            assert_eq!(classify(message), Exit::Failure, "{message}");
        }
    }

    #[test]
    fn a_value_that_is_not_one_of_the_names_is_wrong_usage() {
        let e = "bogus".parse::<craftcrew_proto::TaskState>().unwrap_err();
        assert_eq!(classify(&e.to_string()), Exit::Usage, "{e}");
        assert_eq!(classify(&IpcError::Remote(e.to_string()).to_string()), Exit::Usage, "the daemon's check of a parameter");
        assert_eq!(classify("unknown setting \"x\"; there are: a, b"), Exit::Failure);
    }

    #[test]
    fn a_mark_counts_only_for_its_own_message() {
        let marked = with(Exit::TaskFailed, "1 of 2 tasks failed");
        assert_eq!(of(&marked), Exit::TaskFailed);
        assert_eq!(of("no task \"zz\""), Exit::NotFound, "another error is told by its text");
        assert_eq!(of("something else"), Exit::Failure);
        assert_eq!(json("no task \"zz\"", Exit::NotFound), serde_json::json!({"error": "no task \"zz\"", "kind": "not_found", "exit_code": 4}));
    }
}

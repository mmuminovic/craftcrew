//! `cargo xtask ci`: every check, each one timed, none hidden by a failure before it.
//!
//! The order is the cheapest first: `cargo fmt --check`, `layers`, `no-api`, `cargo clippy -D
//! warnings`, `cargo test --no-fail-fast`. A failed step does not stop the ones after it; the end
//! repeats what each step took and every failed test with where it failed and how to run it
//! again. `-p <crate>` (more than once) checks only those crates with clippy and the tests, for
//! the work of one task. A whole run takes a lock on the machine ([`lock_path`]), so two of them
//! started at the same time run one after the other: the tests start real processes and wait on
//! each other's.

use std::fs::{File, OpenOptions, TryLockError};
use std::io::{BufRead as _, BufReader, Write as _};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, Instant};

/// The file a whole run locks, when [`LOCK_ENV`] does not name another.
const LOCK_FILE: &str = "craftcrew-ci.lock";
/// Another lock file (the tests of this module; a second set of worktrees on one machine).
pub const LOCK_ENV: &str = "CRAFTCREW_CI_LOCK";
/// How many compiler or cargo errors of a step the end repeats.
const ERRORS_KEPT: usize = 8;
/// How many lines of what a failed test said the end repeats, and how long a line may be.
const SAID_LINES: usize = 4;
const SAID_WIDTH: usize = 300;

/// What `cargo xtask ci` was asked to check.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Options {
    /// Only these crates with clippy and the tests; empty: the whole workspace.
    pub packages: Vec<String>,
    /// Crates left out of a whole run (one that does not build on this system).
    pub exclude: Vec<String>,
}

/// `[-p <crate>]… [--exclude <crate>]…`
pub fn parse(args: &[String]) -> Result<Options, String> {
    let mut options = Options::default();
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        let (flag, inline) = match arg.split_once('=') {
            Some((flag, value)) => (flag, Some(value.to_owned())),
            None => (arg.as_str(), None),
        };
        let list = match flag {
            "-p" | "--package" => &mut options.packages,
            "--exclude" => &mut options.exclude,
            other => return Err(format!("ci: unknown argument `{other}` (ci [-p <crate>]… [--exclude <crate>]…)")),
        };
        let value = inline.or_else(|| rest.next().cloned()).filter(|v| !v.is_empty()).ok_or_else(|| format!("ci: `{flag}` needs a crate"))?;
        list.push(value);
    }
    if !options.packages.is_empty() && !options.exclude.is_empty() {
        return Err("ci: `--exclude` leaves a crate out of the whole workspace; with `-p` name only the crates you want".into());
    }
    Ok(options)
}

impl Options {
    /// `--workspace [--exclude …]`, or `-p …` for each crate asked for.
    fn selection(&self) -> Vec<String> {
        if self.packages.is_empty() {
            let mut args = vec!["--workspace".to_owned()];
            args.extend(self.exclude.iter().flat_map(|c| ["--exclude".to_owned(), c.clone()]));
            args
        } else {
            self.packages.iter().flat_map(|c| ["-p".to_owned(), c.clone()]).collect()
        }
    }

    fn clippy(&self) -> Vec<String> {
        let mut args = vec!["clippy".to_owned()];
        args.extend(self.selection());
        args.extend(["--all-targets", "--locked", "--", "-D", "warnings"].map(str::to_owned));
        args
    }

    fn test(&self) -> Vec<String> {
        let mut args = vec!["test".to_owned()];
        args.extend(self.selection());
        args.extend(["--locked", "--no-fail-fast"].map(str::to_owned));
        args
    }
}

/// A failed test.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    /// What cargo was running: `tests/phases.rs (target/debug/deps/phases-…)`.
    pub target: String,
    pub test: String,
    /// `file:line:column` of its panic, when the output had one.
    pub at: Option<String>,
    /// The arguments cargo names to run its test binary again (`-p craftcrew --test phases`).
    pub rerun: Option<String>,
    /// What it said: the first lines of its panic's message (an assertion's values, the error of
    /// a program that did not start), so a failure that does not come back can still be read.
    pub said: Vec<String>,
}

/// What `cargo test` (or another cargo command) printed, as far as the end of the run repeats it.
#[derive(Debug, Default)]
pub struct Log {
    target: String,
    pub passed: u64,
    pub failed: u64,
    pub ignored: u64,
    pub failures: Vec<Failure>,
    /// The first [`ERRORS_KEPT`] `error…` lines that are not about a failed test.
    pub errors: Vec<String>,
    /// The target and the test whose panic message the next lines are.
    telling: Option<(String, String)>,
}

impl Log {
    /// Take in one line of the output.
    pub fn line(&mut self, line: &str) {
        if let Some((target, test)) = &self.telling {
            if ends_message(line) {
                self.telling = None;
            } else {
                if let Some(failure) = self.failures.iter_mut().rev().find(|f| &f.target == target && &f.test == test)
                    && failure.said.len() < SAID_LINES
                {
                    failure.said.push(line.trim_end().chars().take(SAID_WIDTH).collect());
                }
                return;
            }
        }
        let trimmed = line.trim_start();
        if let Some(target) = trimmed.strip_prefix("Running ").or_else(|| trimmed.strip_prefix("Doc-tests ")) {
            target.trim().clone_into(&mut self.target);
        } else if let Some(test) = line.strip_prefix("test ").and_then(|l| l.strip_suffix(" ... FAILED")) {
            self.failures.push(Failure { target: self.target.clone(), test: test.to_owned(), at: None, rerun: None, said: Vec::new() });
        } else if let Some((test, at)) = panic_place(line) {
            if let Some(failure) = self.failures.iter_mut().rev().find(|f| f.target == self.target && f.test == test && f.at.is_none()) {
                failure.at = Some(at);
            } else {
                // The panic is printed with the failures, after the lines `test … FAILED`; one
                // seen before its test's line (`--nocapture`) is kept for it.
                self.failures.push(Failure { target: self.target.clone(), test: test.clone(), at: Some(at), rerun: None, said: Vec::new() });
            }
            self.telling = Some((self.target.clone(), test));
        } else if let Some(counts) = line.strip_prefix("test result: ") {
            let count =
                |what: &str| counts.split([';', '.']).find_map(|part| part.trim().strip_suffix(what)?.trim().parse::<u64>().ok()).unwrap_or(0);
            self.passed += count(" passed");
            self.failed += count(" failed");
            self.ignored += count(" ignored");
        } else if let Some(rerun) = line.strip_prefix("error: test failed, to rerun pass `").and_then(|l| l.strip_suffix('`')) {
            for failure in self.failures.iter_mut().filter(|f| f.target == self.target && f.rerun.is_none()) {
                failure.rerun = Some(rerun.to_owned());
            }
        } else if line.starts_with("error") && !is_test_failure_note(line) && self.errors.len() < ERRORS_KEPT {
            self.errors.push(line.to_owned());
        }
        self.merge_early_panics();
    }

    /// A panic seen before its test's `FAILED` line made an entry of its own: one test, one entry.
    fn merge_early_panics(&mut self) {
        let Some(last) = self.failures.last() else { return };
        if last.at.is_some() {
            return;
        }
        let (target, test) = (last.target.clone(), last.test.clone());
        let Some(early) = self.failures.iter().position(|f| f.target == target && f.test == test && f.at.is_some()) else { return };
        if early + 1 < self.failures.len() {
            let early = self.failures.remove(early);
            if let Some(last) = self.failures.last_mut() {
                last.at = early.at;
                last.said = early.said;
            }
        }
    }
}

/// Cargo's own lines about failed tests (`error: test failed, to rerun pass …`, `error: 1 target
/// failed:`): the failed tests are listed by themselves.
fn is_test_failure_note(line: &str) -> bool {
    line.starts_with("error: test failed")
        || (line.starts_with("error: ") && (line.ends_with(" target failed:") || line.ends_with(" targets failed:")))
}

/// Whether `line` is no longer part of a panic's message: the empty line or the note after it, a
/// backtrace, the next test's line or the next panic.
fn ends_message(line: &str) -> bool {
    let test_line = line.starts_with("test ") && [" ... ok", " ... FAILED", " ... ignored"].iter().any(|end| line.ends_with(end));
    line.trim().is_empty()
        || test_line
        || ["note: ", "stack backtrace:", "thread '", "---- ", "test result: ", "failures:"].iter().any(|start| line.starts_with(start))
}

/// `thread '<test>' (123) panicked at <file:line:column>:` → the test and the place.
fn panic_place(line: &str) -> Option<(String, String)> {
    let rest = line.strip_prefix("thread '")?;
    let (test, rest) = rest.split_once('\'')?;
    let (_, at) = rest.split_once(" panicked at ")?;
    Some((test.to_owned(), at.trim_end_matches(':').to_owned()))
}

/// One step of the run, as the end tells it.
#[derive(Debug)]
struct Step {
    name: &'static str,
    ok: bool,
    took: Duration,
    note: String,
    log: Log,
}

/// The lock file of whole runs: `CRAFTCREW_CI_LOCK`, else `/tmp/craftcrew-ci.lock` (the system's
/// temporary folder on Windows). Not `$TMPDIR`: every agent's shell may have its own.
pub fn lock_path() -> PathBuf {
    match std::env::var_os(LOCK_ENV).filter(|v| !v.is_empty()) {
        Some(path) => PathBuf::from(path),
        None if cfg!(unix) => Path::new("/tmp").join(LOCK_FILE),
        None => std::env::temp_dir().join(LOCK_FILE),
    }
}

/// The machine's lock of whole runs, held until it is dropped.
#[derive(Debug)]
pub struct RunLock {
    _file: File,
    /// How long another run was waited for.
    pub waited: Duration,
}

/// Take the lock at `path`, waiting for the run that holds it (`waiting` is told once, before the
/// wait). The file stays where it is: only the lock on it comes and goes.
pub fn lock_whole_run(path: &Path, waiting: impl FnOnce()) -> std::io::Result<RunLock> {
    // Made by another user, the file can still be opened for reading, and locked.
    let file = OpenOptions::new().read(true).write(true).create(true).truncate(false).open(path).or_else(|_| File::open(path))?;
    let started = Instant::now();
    match file.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => {
            waiting();
            file.lock()?;
        }
        Err(TryLockError::Error(e)) => return Err(e),
    }
    Ok(RunLock { _file: file, waited: started.elapsed() })
}

/// Print `line` (a closed stdout is not an error of the checks).
fn say(line: &str) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{line}");
    let _ = out.flush();
}

/// Run `cargo <args>`, printing what it prints (stdout and stderr as one stream, in order) and
/// taking each line into a [`Log`]. Whether it succeeded.
fn cargo_step(args: &[String]) -> Result<(bool, Log), String> {
    let what = format!("cargo {}", args.join(" "));
    say(&format!("$ {what}"));
    let (reader, writer) = std::io::pipe().map_err(|e| format!("{what}: no pipe: {e}"))?;
    let mut child = {
        let mut cmd = crate::cargo()?;
        let stderr = writer.try_clone().map_err(|e| format!("{what}: no pipe: {e}"))?;
        cmd.args(args).stdin(Stdio::null()).stdout(writer).stderr(stderr);
        cmd.spawn().map_err(|e| format!("{what}: cannot start: {e}"))?
        // `cmd` goes here, and with it this process's ends of the pipe.
    };
    let (tx, rx) = mpsc::channel::<String>();
    let reading = std::thread::Builder::new().name("ci-output".into()).spawn(move || {
        for line in BufReader::new(reader).split(b'\n') {
            let Ok(line) = line else { break };
            if tx.send(String::from_utf8_lossy(&line).trim_end_matches('\r').to_owned()).is_err() {
                break;
            }
        }
    });
    if let Err(e) = reading {
        let _ = child.kill();
        let _ = child.wait();
        return Err(format!("{what}: cannot start the thread that reads its output: {e}"));
    }
    let mut log = Log::default();
    let mut take = |line: String| {
        say(&line);
        log.line(&line);
    };
    let status = loop {
        match rx.recv_timeout(Duration::from_millis(200)) {
            Ok(line) => take(line),
            Err(RecvTimeoutError::Disconnected) => break child.wait(),
            // A process a test left behind may keep the pipe open after cargo has ended: the
            // output is read until it is quiet, not until the pipe closes.
            Err(RecvTimeoutError::Timeout) => match child.try_wait() {
                Ok(None) => {}
                Ok(Some(status)) => {
                    while let Ok(line) = rx.recv_timeout(Duration::from_millis(500)) {
                        take(line);
                    }
                    break Ok(status);
                }
                Err(e) => break Err(e),
            },
        }
    };
    let status = status.map_err(|e| format!("{what}: {e}"))?;
    Ok((status.success(), log))
}

fn timed(name: &'static str, run: impl FnOnce() -> Result<(bool, Log), String>) -> Step {
    let started = Instant::now();
    let (ok, note, log) = match run() {
        Ok((ok, log)) => (ok, String::new(), log),
        Err(e) => (false, e, Log::default()),
    };
    let step = Step { name, ok, took: started.elapsed(), note, log };
    say(&format!("ci: {} {} in {}\n", step.name, if step.ok { "ok" } else { "FAILED" }, seconds(step.took)));
    step
}

fn seconds(d: Duration) -> String {
    format!("{:.1} s", d.as_secs_f64())
}

/// The lines the run ends with: each step with its result and time, the failed tests, the total.
fn summary(steps: &[Step], total: Duration) -> Vec<String> {
    let mut lines = vec!["ci: summary".to_owned()];
    for step in steps {
        let mut line = format!("  {:<8} {:<7} {:>9}", step.name, if step.ok { "ok" } else { "FAILED" }, seconds(step.took));
        if step.log.passed + step.log.failed + step.log.ignored > 0 {
            line.push_str(&format!("   {} passed, {} failed, {} ignored", step.log.passed, step.log.failed, step.log.ignored));
        }
        if !step.note.is_empty() {
            line.push_str(&format!("   {}", step.note));
        }
        lines.push(line);
    }
    lines.push(format!("  {:<8} {:<7} {:>9}", "total", "", seconds(total)));
    for step in steps.iter().filter(|s| !s.ok) {
        for error in &step.log.errors {
            lines.push(format!("ci: {}: {error}", step.name));
        }
    }
    let failures: Vec<&Failure> = steps.iter().flat_map(|s| &s.log.failures).collect();
    if !failures.is_empty() {
        lines.push(format!("ci: failed tests ({})", failures.len()));
        for f in failures {
            lines.push(format!("  {}{}", f.test, f.at.as_ref().map(|at| format!("   at {at}")).unwrap_or_default()));
            for (i, said) in f.said.iter().enumerate() {
                lines.push(format!("      {} {said}", if i == 0 { "said:" } else { "     " }));
            }
            match &f.rerun {
                Some(rerun) => lines.push(format!("      again: cargo test {rerun} -- {}", f.test.split(" - ").next().unwrap_or(&f.test))),
                None => lines.push(format!("      in: {}", f.target)),
            }
        }
    }
    let failed: Vec<&str> = steps.iter().filter(|s| !s.ok).map(|s| s.name).collect();
    lines.push(if failed.is_empty() { "ci: all checks passed".to_owned() } else { format!("ci: FAILED: {}", failed.join(", ")) });
    lines
}

/// `cargo xtask ci`.
pub fn cmd(options: &Options) -> Result<(), String> {
    let started = Instant::now();
    // Only a whole run waits for another: narrow ones are short and run side by side.
    let _lock = if options.packages.is_empty() {
        let path = lock_path();
        match lock_whole_run(&path, || say(&format!("ci: another whole run holds {}; waiting for it to end", path.display()))) {
            Ok(lock) => {
                if lock.waited >= Duration::from_secs(1) {
                    say(&format!("ci: waited {} for the other run", seconds(lock.waited)));
                }
                Some(lock)
            }
            Err(e) => {
                say(&format!("ci: no lock on {} ({e}); running without it", path.display()));
                None
            }
        }
    } else {
        say(&format!("ci: only {} (clippy and tests); fmt, layers and no-api are for the whole workspace", options.packages.join(", ")));
        None
    };
    let own = |name: &'static str, check: fn() -> Result<(), String>| {
        timed(name, || {
            say(&format!("$ cargo xtask {name}"));
            Ok(match check() {
                Ok(()) => (true, Log::default()),
                Err(e) => (false, Log { errors: vec![format!("error: {e}")], ..Log::default() }),
            })
        })
    };
    let steps = [
        timed("fmt", || cargo_step(&["fmt", "--all", "--check"].map(str::to_owned))),
        own("layers", crate::cmd_layers),
        own("no-api", crate::cmd_no_api),
        timed("clippy", || cargo_step(&options.clippy())),
        timed("test", || cargo_step(&options.test())),
    ];
    for line in summary(&steps, started.elapsed()) {
        say(&line);
    }
    let failed: Vec<&str> = steps.iter().filter(|s| !s.ok).map(|s| s.name).collect();
    if failed.is_empty() { Ok(()) } else { Err(format!("ci: {} failed", failed.join(", "))) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(args: &[&str]) -> Vec<String> {
        args.iter().map(|a| (*a).to_owned()).collect()
    }

    #[test]
    fn the_whole_workspace_or_only_some_crates() {
        let whole = parse(&[]).unwrap();
        assert_eq!(whole.clippy(), strings(&["clippy", "--workspace", "--all-targets", "--locked", "--", "-D", "warnings"]));
        assert_eq!(whole.test(), strings(&["test", "--workspace", "--locked", "--no-fail-fast"]));
        let narrow = parse(&strings(&["-p", "craftcrew-core", "--package=craftcrew-ipc"])).unwrap();
        assert_eq!(narrow.packages, ["craftcrew-core", "craftcrew-ipc"]);
        assert_eq!(narrow.test(), strings(&["test", "-p", "craftcrew-core", "-p", "craftcrew-ipc", "--locked", "--no-fail-fast"]));
        assert_eq!(
            narrow.clippy(),
            strings(&["clippy", "-p", "craftcrew-core", "-p", "craftcrew-ipc", "--all-targets", "--locked", "--", "-D", "warnings"])
        );
        let linux = parse(&strings(&["--exclude", "craftcrew-app"])).unwrap();
        assert_eq!(linux.test(), strings(&["test", "--workspace", "--exclude", "craftcrew-app", "--locked", "--no-fail-fast"]));
        assert!(parse(&strings(&["-p"])).unwrap_err().contains("needs a crate"));
        assert!(parse(&strings(&["--fast"])).unwrap_err().contains("unknown argument `--fast`"));
        assert!(parse(&strings(&["-p", "a", "--exclude", "b"])).unwrap_err().contains("with `-p` name only the crates you want"));
    }

    /// What `cargo test --no-fail-fast` prints for one failing test between passing ones.
    const OUTPUT: &str = "\
   Compiling craftcrew-ui-egui v0.9.0 (/w/crates/ui-egui)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 16.42s
     Running unittests src/lib.rs (target/debug/deps/craftcrew_ui_egui-0a1b2c3d4e5f6a7b)

running 2 tests
test link::tests::a ... ok
test link::tests::b ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.11s

     Running tests/settings_screen.rs (target/debug/deps/settings_screen-00cf6a4ef0788c2c)

running 3 tests
test saves_of_one_key_reach_the_daemon_in_order ... ok
test each_agent_s_default_model_and_effort ... FAILED
test every_setting_is_saved_through_the_daemon ... ok

failures:

---- each_agent_s_default_model_and_effort stdout ----

thread 'each_agent_s_default_model_and_effort' (11643283) panicked at crates/ui-egui/tests/settings_screen.rs:41:9:
luna: {\"agents.codex.effort\": (true, \"Saved: \")}
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    each_agent_s_default_model_and_effort

test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.83s

error: test failed, to rerun pass `-p craftcrew-ui-egui --test settings_screen`
     Running tests/window.rs (target/debug/deps/window-1122334455667788)

running 1 test
test the_window ... ok

test result: ok. 1 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.50s

   Doc-tests craftcrew_ui_egui

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: 1 target failed:
    `-p craftcrew-ui-egui --test settings_screen`
";

    fn read(output: &str) -> Log {
        let mut log = Log::default();
        for line in output.lines() {
            log.line(line);
        }
        log
    }

    #[test]
    fn a_failed_test_with_its_place_and_how_to_run_it_again() {
        let log = read(OUTPUT);
        assert_eq!((log.passed, log.failed, log.ignored), (5, 1, 1));
        assert_eq!(
            log.failures,
            [Failure {
                target: "tests/settings_screen.rs (target/debug/deps/settings_screen-00cf6a4ef0788c2c)".into(),
                test: "each_agent_s_default_model_and_effort".into(),
                at: Some("crates/ui-egui/tests/settings_screen.rs:41:9".into()),
                rerun: Some("-p craftcrew-ui-egui --test settings_screen".into()),
                said: vec!["luna: {\"agents.codex.effort\": (true, \"Saved: \")}".into()],
            }]
        );
        assert!(log.errors.is_empty(), "cargo's notes about the failed test are not repeated as errors: {:?}", log.errors);
    }

    #[test]
    fn a_panic_printed_before_its_test_line_is_one_failure() {
        // `--nocapture`: the panic comes first, then the line of the test.
        let log = read(
            "     Running tests/a.rs (target/debug/deps/a-1)\n\nthread 'one' (7) panicked at tests/a.rs:3:5:\nno\ntest one ... FAILED\ntest two ... FAILED\n",
        );
        let got: Vec<(&str, Option<&str>)> = log.failures.iter().map(|f| (f.test.as_str(), f.at.as_deref())).collect();
        assert_eq!(got, [("one", Some("tests/a.rs:3:5")), ("two", None)]);
        let said: Vec<&[String]> = log.failures.iter().map(|f| f.said.as_slice()).collect();
        assert_eq!(said, [&["no".to_owned()][..], &[]], "the words stay with their test");
    }

    #[test]
    fn what_a_failed_test_said_is_kept_in_a_few_lines() {
        // An assertion's values and an error with a line break in it; the note and the backtrace
        // are not the test's words, and a long message is cut.
        let mut output = String::from(
            "     Running tests/a.rs (target/debug/deps/a-1)\ntest one ... FAILED\ntest two ... FAILED\n\nfailures:\n\n---- one stdout ----\n\n\
             thread 'one' (7) panicked at tests/a.rs:3:5:\nassertion `left == right` failed: steps\n  left: 0\n right: 2\n\
             note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n\n---- two stdout ----\n\n\
             thread 'two' (8) panicked at tests/common/mod.rs:146:9:\ncalled `Result::unwrap()` on an `Err` value: Os { code: 35, kind: WouldBlock }\n",
        );
        for n in 0..10 {
            output.push_str(&format!("line {n} {}\n", "x".repeat(400)));
        }
        output.push_str("stack backtrace:\n   0: rust_begin_unwind\n");
        let log = read(&output);
        assert_eq!(log.failures[0].said, ["assertion `left == right` failed: steps", "  left: 0", " right: 2"]);
        let two = &log.failures[1];
        assert_eq!(two.at.as_deref(), Some("tests/common/mod.rs:146:9"));
        assert_eq!(two.said.len(), SAID_LINES);
        assert_eq!(two.said[0], "called `Result::unwrap()` on an `Err` value: Os { code: 35, kind: WouldBlock }");
        assert!(two.said.iter().all(|line| line.chars().count() <= SAID_WIDTH) && !two.said.iter().any(|l| l.contains("rust_begin_unwind")));
    }

    #[test]
    fn compiler_errors_are_kept_for_the_end() {
        let log = read(
            "error[E0425]: cannot find value `x` in this scope\n --> src/lib.rs:1:1\nerror: could not compile `a` (lib) due to 1 previous error\n",
        );
        assert_eq!(log.errors, ["error[E0425]: cannot find value `x` in this scope", "error: could not compile `a` (lib) due to 1 previous error"]);
        assert!(log.failures.is_empty());
    }

    #[test]
    fn the_end_names_each_step_its_time_and_the_failed_test() {
        let step = |name, ok, ms, log| Step { name, ok, took: Duration::from_millis(ms), note: String::new(), log };
        let steps = [
            step("fmt", true, 1200, Log::default()),
            step("layers", true, 400, Log::default()),
            step("no-api", true, 900, Log::default()),
            step("clippy", true, 23_700, Log::default()),
            step("test", false, 326_200, read(OUTPUT)),
        ];
        let lines = summary(&steps, Duration::from_millis(352_400));
        assert_eq!(
            lines,
            [
                "ci: summary",
                "  fmt      ok          1.2 s",
                "  layers   ok          0.4 s",
                "  no-api   ok          0.9 s",
                "  clippy   ok         23.7 s",
                "  test     FAILED    326.2 s   5 passed, 1 failed, 1 ignored",
                "  total              352.4 s",
                "ci: failed tests (1)",
                "  each_agent_s_default_model_and_effort   at crates/ui-egui/tests/settings_screen.rs:41:9",
                "      said: luna: {\"agents.codex.effort\": (true, \"Saved: \")}",
                "      again: cargo test -p craftcrew-ui-egui --test settings_screen -- each_agent_s_default_model_and_effort",
                "ci: FAILED: test",
            ]
        );
        let fine = [step("fmt", true, 1000, Log::default())];
        assert_eq!(summary(&fine, Duration::from_secs(1)).last().map(String::as_str), Some("ci: all checks passed"));
    }

    #[test]
    fn a_second_whole_run_waits_for_the_first() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("ci.lock");
        let first = lock_whole_run(&path, || panic!("nobody holds it yet")).unwrap();
        assert!(first.waited < Duration::from_secs(1));
        let (tx, rx) = mpsc::channel();
        let second = {
            let path = path.clone();
            std::thread::spawn(move || {
                let told = tx.clone();
                let lock = lock_whole_run(&path, move || told.send("waiting").unwrap()).unwrap();
                tx.send("running").unwrap();
                lock.waited
            })
        };
        assert_eq!(rx.recv_timeout(Duration::from_secs(10)), Ok("waiting"), "it says that it waits");
        assert_eq!(rx.recv_timeout(Duration::from_millis(300)), Err(RecvTimeoutError::Timeout), "and does not run beside the first");
        drop(first);
        assert_eq!(rx.recv_timeout(Duration::from_secs(10)), Ok("running"));
        assert!(second.join().unwrap() >= Duration::from_millis(300));
        // The file stays; the next run takes the lock at once.
        assert!(path.is_file());
        lock_whole_run(&path, || panic!("free again")).unwrap();
    }

    #[test]
    fn the_lock_is_one_file_for_the_machine() {
        // Not under `$TMPDIR`, which differs from shell to shell.
        if std::env::var_os(LOCK_ENV).is_none() && cfg!(unix) {
            assert_eq!(lock_path(), Path::new("/tmp/craftcrew-ci.lock"));
        }
    }
}

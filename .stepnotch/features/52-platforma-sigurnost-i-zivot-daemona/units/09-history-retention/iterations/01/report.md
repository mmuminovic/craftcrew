---
schema_version: 1
iteration: 1
intent: initial
summary: "History no longer grows for good once the user says how long to keep it: [history] keep_events_days and keep_days (both 0 by default: keep everything), a daily cleanup in the daemon, craftcrew history prune --older-than DAYS with --dry-run, a database that gives its space back, daemon.log put aside at 10 MB, and tasks.list and approvals --all as one query each. Commit f38acc8."
created_at: 2026-12-08T02:25:33Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "No migration was needed: number 023 stays unused."
  - "A database made by this version has auto_vacuum = INCREMENTAL (Db::open sets it before the first table); an existing one is left alone until a cleanup removes something, and is then rebuilt once with VACUUM. For the user's 131 MB database that first run holds the daemon's one connection for some seconds and needs the same space again on disk while it runs."
  - "Of work in phases only the session's newest task counts as its last message (the rule of sessions::message_key); the phase reports are kept in their own tables and are not touched."
  - "Other areas: TaskFilter has two new fields (app, batch_prefix), Config has history, the daemon has the method history.prune and the test list of methods in crates/daemon/tests/daemon.rs names it."
---
## What was done

- Settings `[history] keep_events_days` and `keep_days` (0 to 36500; 0 keeps for good, the default), in the default settings file with comments, in the known keys and in the guide's table.
- `craftcrew_core::retention::prune`: removes events older than the first number, and older than the second the `app_command` tasks (their events and approvals go with them), the files `prompts/<id>.*` of tasks that ended or are gone, and stored command lists beyond the newest five of an app (the installed version's always stays). Never removed: the audit, a task's own row, the events of a task that has not ended (queued, running, waiting_approval, limited) and of each session's last message (the session's newest task, or every task of the crew that did it). Rows go in steps of 20 000 events and 500 tasks so the one connection is free in between.
- The space goes back to the disk: `PRAGMA incremental_vacuum` on a database made by this version, one `VACUUM` (which also turns that on) on an older one, then a WAL checkpoint.
- Daemon: `history.prune {older_than_days, dry_run}` answers `PruneReport` (new module `craftcrew_proto::history`); the scheduler's loop calls `history::tick`, which looks at the settings when the daemon starts and every ten minutes and cleans up on a thread of its own when a day has passed since `cache/history-pruned`. With the default settings it never removes anything.
- CLI: `craftcrew history prune --older-than <DAYS> [--dry-run] [--json]` (new file `history_cmd.rs`); the dry run prints each kind with its count and size, what is kept, and the database's size; the real run prints what went and the size before and after. A missing or zero number of days is a usage error (exit 2).
- `daemon.log` is put aside as `daemon.log.1` at 10 MB: when the daemon or the CLI that starts it opens the log, and between two records while the daemon runs.
- `tasks.list` puts `state`, `app`, the batch prefix, `parent` and the limit (default 100, at most 10 000) in one query; `approvals.list {all}` is one join instead of one query per task.
- Docs: `docs/ARCHITECTURE.md` (Folders: what is kept and for how long, the log, the two lists), `docs/GUIDE.md` (settings table, section 11 with the commands).

## Decisions

- One number in `history prune --older-than` applies to both settings.
- Five command lists per app are kept whatever their age.
- A `limited` task counts as not ended, so its events stay.
- The daily cleanup notes its time before it runs, so one that fails is tried again the next day and not every ten minutes.
- The user's real database was not opened or changed: every run used a temporary CRAFTCREW_HOME.

## Files

- `crates/proto/src/history.rs` (new), `crates/proto/src/lib.rs`
- `crates/core/src/retention.rs` (new), `crates/core/src/lib.rs`, `crates/core/src/config.rs`, `crates/core/src/db.rs`, `crates/core/src/repo/{tasks,events,capabilities,approvals,mod}.rs`
- `crates/daemon/src/history.rs` (new), `crates/daemon/src/{lib,methods,approvals,runner}.rs`, `crates/daemon/tests/daemon.rs`
- `apps/craftcrew/src/history_cmd.rs` (new), `apps/craftcrew/src/{lib,daemon_client}.rs`, `apps/craftcrew/tests/history.rs` (new)
- `docs/ARCHITECTURE.md`, `docs/GUIDE.md`

## How it was verified

- `cargo fmt --all -- --check`: clean. `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test -p craftcrew-proto -p craftcrew-core -p craftcrew-daemon -p craftcrew --no-fail-fast`: 67 test binaries, 609 passed, 2 failed; both were mine (an expected time in a new unit test, and the daemon test's list of methods without `history.prune`). After fixing them `cargo test -p craftcrew-daemon --test daemon` (11 passed) and `cargo test -p craftcrew --lib` (23 passed) pass. The whole set was not run a second time after those two fixes.
- Criterion 1: `retention::tests::old_rows_go_and_the_last_messages_and_the_audit_stay` (core) and `a_dry_run_says_what_would_go_and_prune_removes_it` (CLI, against a daemon in a temporary home): the database file is smaller afterwards, the audit rows are the same, the last messages of two sessions (one done by a crew) keep their events; `a_database_made_before_is_rebuilt_once` covers a database without auto-vacuum.
- Criterion 2: `repo::tasks::tests::a_list_is_one_query_with_its_filters_and_its_limit` checks the query text (one SELECT, every filter a condition, the limit its last argument) and that the newest three of an app are found under 300 newer tasks of another; `the_task_list_is_filtered_in_the_daemon_and_approvals_are_one_list` asks the daemon.
- Criterion 3: the CLI test reads the dry run's lines and checks nothing was removed; `history_cmd::tests` checks the full text.
- The daily cleanup: `the_daemon_cleans_up_by_itself_only_when_the_settings_say_so` (nothing by default, runs at start with a number of days, not again within a day, again a day later).
- Log: `log_tests::a_full_log_is_put_aside_and_a_new_one_started`.
- `cargo xtask layers`: OK. `cargo xtask no-api`: OK.

## Not done

- Not run on a database of the real size: the tests use a few hundred to a few thousand rows, so the time a 131 MB database takes is an estimate.
- What the daemon process prints to stderr itself (a panic) still goes to the file it was started with after the log is put aside.
- The window has no control for the two settings or the cleanup (the UI was not in this unit's files).
- `cargo xtask check-windows` and the full `cargo xtask ci` were not run.

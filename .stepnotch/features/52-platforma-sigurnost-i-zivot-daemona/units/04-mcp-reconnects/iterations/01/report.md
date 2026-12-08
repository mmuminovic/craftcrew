---
schema_version: 1
iteration: 1
intent: initial
summary: craftcrew mcp connects again by itself after the daemon restarts (starting it when none runs) and answers normally; a request is repeated only when the daemon cannot have carried it out; a task's bridge says plainly that its daemon is gone
created_at: 2026-12-08T02:50:00Z
criteria_met: [1, 2]
follow_ups: ["The task bridge (`craftcrew mcp --task`) deliberately does not connect again; if unit 10 makes the hub refuse calls for tasks that are not running, a reconnect there becomes safe and can be added.", "Unit 07 (MCP server for long work) will call tools from several threads; `Link` is already safe for that (one reconnect at a time)."]
---

# `craftcrew mcp` connects again by itself

Commit `8f7e002` on `crew/platform`.

## What was done

- **`daemon_client::Link`** (new, `apps/craftcrew/src/daemon_client.rs`): the connection `craftcrew mcp` uses.
  When the daemon went away since the last request (stopped, replaced by another build, crashed), the next request
  connects again through `connect_or_start` (so it starts the daemon when none runs and says `hello`) and is sent
  once more. `craftcrew_ipc::Client::is_closed()` (new) lets it see a dead connection before sending.
- **When a request is repeated.** Always when the daemon cannot have carried it out: the connection was already
  gone, or writing the request failed. When the daemon goes away while it answers (sent, no answer), a request that
  only reads (`*.list`, `*.get`, `status`, …; `only_reads`) is asked again; any other returns an error that says so
  ("whether the request was carried out is not known: look at the state first …"), because repeating
  `tasks.enqueue` or `recipes.run` could start the work twice. This is narrower than the brief's "repeat once" for
  that one case, on purpose.
- **`craftcrew mcp`** (`mcp_control.rs`) holds a `Link` instead of a `Client`; every tool goes through it.
- **`craftcrew mcp --task <id>`** (`mcp_bridge.rs`) does not connect again: its task ended with the daemon, and an
  agent left over from it must not go on working in the apps through a new daemon under a task the user sees as
  failed (the hub does not check the task's state today). Instead of "the daemon closed the connection" the agent
  now reads, as a tool result: "the CraftCrew daemon stopped, and task <id> ended with it (interrupted) … stop
  working and say so. The user can go on with `craftcrew resume <id>`."
- **Fix to unit 02's build script** (`crates/daemon/build.rs`): it named paths that do not exist
  (`build.rs` of crates without one) in `cargo:rerun-if-changed`, which makes cargo run the script and rebuild the
  daemon on every build. Only existing paths are watched now; checked that a change to the CLI or the window no
  longer rebuilds the daemon and a change to `craftcrew-core` does.
- A flaky assertion in unit 02's new daemon test (the lock read as held for an instant while another test thread
  starts a child) now waits like its neighbour test does.

## Files

- `apps/craftcrew/src/daemon_client.rs` (`Link`, `only_reads`, a unit test), `apps/craftcrew/src/mcp_control.rs`, `apps/craftcrew/src/mcp_bridge.rs`, `apps/craftcrew/src/lib.rs` (one line: `mcp` opens a `Link`).
- `crates/ipc/src/client.rs` (`Client::is_closed`).
- `crates/daemon/build.rs`, `crates/daemon/tests/daemon.rs` (the two fixes above).
- Tests: `apps/craftcrew/tests/mcp_control.rs`, `apps/craftcrew/tests/hub.rs`.

## How it was verified

`export CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`, in the worktree:

- `cargo fmt --all -- --check` — clean.
- `cargo clippy -p craftcrew-ipc -p craftcrew-daemon -p craftcrew -p craftcrew-app -p craftcrew-ui-egui --all-targets -- -D warnings` — clean.
- `cargo test -p craftcrew-ipc -p craftcrew-daemon -p craftcrew`: the CLI's 40 test binaries passed. In that run
  `craftcrew-daemon --test daemon` failed once at the lock assertion described above; after the fix
  `cargo test -p craftcrew-daemon` passed three times in a row (34 + 11), and `cargo test -p craftcrew-ipc` (17) and
  `cargo test -p craftcrew --test mcp_control --test hub --test daemon_life` (4 + 5 + 3) passed.
- `cargo xtask layers` — OK; `cargo xtask no-api` — OK.

Tests by criterion:

1. `apps/craftcrew/tests/mcp_control.rs::the_server_connects_again_after_the_daemon_restarts`, over stdio against the
   real `craftcrew mcp`: `apps_status`; `daemon --stop`, `daemon`; `apps_status` answers normally with the same
   content. Then `daemon --stop` without a start: `list_tasks` answers and the daemon runs again (started by the
   server). Then stop and start once more: `run_task` starts exactly one task, which ends `done`.
   `apps/craftcrew/tests/hub.rs::the_bridge_says_when_the_daemon_stopped` for the bridge's message;
   `daemon_client::tests::only_requests_that_read_are_asked_twice`.

## Not done

- The case "the daemon goes away while it answers" has no end-to-end test (it needs a daemon killed in the middle of
  a request); the rule is covered by the unit test of `only_reads` and by reading the code.
- No reconnect in the task bridge (explained above).

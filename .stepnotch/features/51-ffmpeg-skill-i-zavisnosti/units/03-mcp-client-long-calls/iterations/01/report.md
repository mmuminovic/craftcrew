---
schema_version: 1
iteration: 1
intent: initial
summary: "The MCP client starts each server in its own process group and stops the group; a call can have its own timeout, be given up when its task is cancelled (the server is told with notifications/cancelled) and report progress; ServerSpec has a working folder. Official server calls use all of it. Progress is not a task event yet. Commit 39aaa02 on crew/ffmpeg-deps."
created_at: 2026-12-08T00:00:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Progress of a call reaches the daemon (official::report_progress) but is only logged: AgentEvent::Progress (apps-core, wave 1) is not in this branch. After the merge, replace the log line there with record_event(d, task_id, AgentEvent::Progress {..}); the place is marked with a comment."
  - "official::call now takes the task id: official::call(d, task_id, app, tool, arguments). One line changed in crates/daemon/src/hub.rs (official_call); runner::cancelled is pub(crate). Another area that calls official::call must pass the task id."
  - "ServerSpec has a new field cwd: Option<PathBuf>; every literal of it needs cwd (None keeps the old behaviour)."
  - "The Windows path (CREATE_NEW_PROCESS_GROUP, taskkill /T /F) only compiles here (clippy for x86_64-pc-windows-gnu); it was never run on Windows."
  - "A task that waits for a shared official server while another task's call runs is not interrupted by its own cancel: only the call that holds the server is watched."
  - "The hub bridge (craftcrew mcp --task) still gives up after its own 11 minutes; a media call longer than that needs the background jobs of unit 06."
---

## What was done

- `crates/mcp/src/client.rs`
  - Every server is started in a process group of its own (Unix `process_group(0)`; Windows
    `CREATE_NEW_PROCESS_GROUP` without a console window). Stopping a server stops the group
    (`rustix::process::kill_process_group` with KILL; Windows `taskkill /T /F /PID`), also after a
    server ended by itself, because what it started may outlive it.
  - `CallOptions {timeout, cancelled, progress}` with `StdioClient::request_with`,
    `StdioClient::call_tool_with` and `McpProcess::call_tool_with`. `call_tool` and `request`
    keep their meaning (the server's usual timeout, nothing else).
  - The timeout is now one deadline for the whole call. Before, it was restarted by every line
    the server wrote, so a server that kept writing notifications never timed out.
  - `cancelled` is asked every 100 ms while the call runs; `true` ends the call with the new
    `McpError::Cancelled`.
  - A call that is given up (cancelled or out of time) is told to the server with
    `notifications/cancelled {requestId, reason}`, followed by a `ping`. A server that answers
    within 3 s is kept; one that does not is marked stuck, stopped with its group at once, and
    `McpProcess` starts a new one on the next call.
  - With `progress` set, the call carries `_meta.progressToken`, and the server's
    `notifications/progress` for that token reach the callback as `Progress {progress, total,
    message}`.
  - `ServerSpec.cwd` and `StdioClient::start_in(.., cwd, ..)`; `StdioClient::pid`, `kill`,
    `is_stuck`; `McpProcess::kill`.
- `crates/daemon/src/official.rs`: `watched_call` (used by `call` and `headless_call`, and meant
  for the media engine of unit 04) gives a call up when its task is cancelled (the runner's flag,
  or the stored state for a task whose agent does not run here) and passes progress on, at most
  every 2 s. `call` takes the task id.
- `crates/testkit/src/fake_craft/mcp.rs`: the headless server reads its input on a thread and has
  three test tools: `test_wait {ms}` (honours a cancel), `test_spawn {seconds, pid_file}` (starts
  `/bin/sleep` and waits for it, deaf to everything) and `test_progress {steps}`. They are in
  `tools/list` only with `FAKE_CRAFT_TEST_TOOLS` set, so the existing tool lists are unchanged.
- `docs/ARCHITECTURE.md`: one paragraph after "The official MCP".

## Files

- crates/mcp/src/client.rs, crates/mcp/src/lib.rs, crates/mcp/Cargo.toml (rustix on Unix;
  dev: craftcrew-testkit, tempfile), Cargo.lock
- crates/mcp/tests/long_calls.rs (new, 6 tests)
- crates/daemon/src/official.rs
- crates/daemon/src/hub.rs (one line), crates/daemon/src/runner.rs (`cancelled` is pub(crate))
- crates/testkit/src/fake_craft/mcp.rs
- apps/craftcrew/tests/official_long_calls.rs (new, 1 test)
- docs/ARCHITECTURE.md
- crates/mcp/src/server.rs was not touched.

## How it was verified

All in the worktree, with CARGO_BUILD_JOBS=3 and CRAFTCREW_STOP_TIMEOUT_MS=1500, in the foreground.

- `cargo fmt --all -- --check`: clean.
- `cargo clippy -p craftcrew-mcp -p craftcrew-daemon -p craftcrew-testkit -p craftcrew --all-targets -- -D warnings`: clean.
- `cargo clippy -p craftcrew-mcp -p craftcrew-daemon --target x86_64-pc-windows-gnu -- -D warnings`: clean (compiled only).
- `cargo test -p craftcrew-mcp`: 5 unit tests and 6 in tests/long_calls.rs passed:
  - a_server_stuck_in_a_call_is_stopped_with_its_child_at_the_timeout: the server and its
    `/bin/sleep 300` are both gone after a 2 s timeout; the next call starts a second server.
  - a_cancelled_call_stops_a_stuck_server_with_its_child: the same on a cancel.
  - a_call_with_a_longer_timeout_outlives_the_usual_one: a 1.5 s call fails at the usual 400 ms
    and succeeds with its own 20 s timeout, on the same server process.
  - a_server_that_honours_the_cancel_is_kept, progress_of_a_call_reaches_its_caller,
    a_server_starts_in_the_folder_it_is_given_and_ends_with_its_client.
- `cargo test -p craftcrew --test official_long_calls`: passed. Through the daemon and the hub:
  `craftcrew cancel <task>` ends a `pdfcraft__test_spawn` call with "cancelled", and
  `pdfcraft-cli` and its child are gone.
- `cargo test -p craftcrew --test official_mcp --test headless_app`: 4 and 1 passed, files unchanged.
- `cargo test -p craftcrew-testkit`: passed. `cargo test -p craftcrew-daemon`: 42 and 8 passed.
- The whole CLI suite (`cargo test -p craftcrew`, in five parts): 207 passed, 0 failed.
- `cargo xtask layers`: no violations (craftcrew-testkit is a dev-dependency of craftcrew-mcp).
  `cargo xtask no-api`: no API dependencies.

## Not done

- Progress is not turned into task events: the event type does not exist in this branch (see
  follow_ups). The token, the notifications and the path to the daemon are in place and tested up
  to the callback.
- Nothing was run on Windows.
- Changed behaviour worth knowing: an official server that does not answer a `ping` within 3 s
  after a call timed out is now stopped and started again; before, it was left running with the
  call still in it. Servers no longer share the daemon's process group, so a Ctrl-C in the
  daemon's terminal does not reach them directly; they end when their input closes.

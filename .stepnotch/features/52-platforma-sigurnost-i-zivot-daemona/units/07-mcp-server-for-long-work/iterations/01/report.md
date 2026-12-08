---
schema_version: 1
iteration: 1
intent: initial
summary: "The MCP server runs every tools/call on its own thread: ping is answered while a tool waits, a cancelled request ends its wait at once, requests with a progress token get notifications/progress, an unknown tool is -32602, revision 2025-11-25 is accepted and a line is limited to 32 MiB"
created_at: 2026-12-08T07:10:00Z
criteria_met: [1, 2, 3, 4]
follow_ups: ["The task bridge (craftcrew mcp --task) answers ping and reports progress while a hub call waits, but a cancelled hub call still ends only when the daemon answers: the daemon has no way to cancel one hub.call. Its calls also stay one at a time.", "The MCP client in crates/mcp/src/client.rs (changed by ffmpeg-deps, not merged into this branch yet) is untouched; crates/mcp/src/lib.rs has one changed pub use line that may conflict in the merge (keep both sides)."]
---

# The MCP server for long work

Commit `4657306` on `crew/platform`.

## What was done

- **`crates/mcp/src/server.rs`**: `Server::serve` reads the input on the calling thread and runs every well-formed
  `tools/call` on a thread of its own (scoped threads; no new dependency). Everything else (`initialize`, `ping`,
  `tools/list`, notifications, batches, malformed messages) is answered in line as before.
  - **`ping`** and other tools are answered while a tool waits.
  - **`notifications/cancelled {requestId}`** ends the wait of that request at once and the request gets no response,
    as the specification says. The id is matched as JSON text, so `1` and `"1"` are different requests; an id used
    again after a cancellation is a new call.
  - **`notifications/progress`**: a request that carries `_meta.progressToken` is told every 5 s
    (`PROGRESS_EVERY`) with a growing `progress` number and the tool's last message. A notification never follows
    the request's response (the call leaves the list before its answer is written).
  - When the input closes, calls that still wait are told to end and their answers are written before `serve`
    returns, so the process exits promptly when its client goes away.
  - **Corrections**: a tool that does not exist is `-32602` (new `CallError::UnknownTool`; `CallError::Failed` stays
    `-32603`); `2025-11-25` is in `SUPPORTED_VERSIONS` and answered with itself.
  - **Line limit**: `read_line` never holds more than `MAX_LINE` (32 MiB) of a line; a longer one is skipped to its
    end and answered with an error (`-32600`, id null, since the id was not read).
- **The `Tools` trait changed** (two implementers, both updated): methods take `&self`, the trait needs `Sync`, and
  `call(&self, name, arguments, call: &Call) -> Result<ToolResult, CallError>`. `Call` gives a tool `is_cancelled()`,
  `sleep(duration) -> bool` (returns early and `false` when cancelled) and `progress(message)`.
- **`apps/craftcrew/src/mcp_control.rs`**: every wait (`task_status`, `run_task`, `continue_task`, `run_recipe`,
  `recipe_status`, `session_send`, `session_message`, `session_phases`, `decide_phase`) waits with `Call::sleep`
  and says what it waits for ("task ab12cd: running, 40 s", "recipe X: running, 1 of 3 steps done, 12 s", "session
  s1: phase 2 of 4, 30 s"). A cancelled wait answers with the state as it stands; the task itself goes on (only
  `cancel_task` stops work). `CRAFTCREW_MCP_PROGRESS_MS` shortens the progress interval for tests.
- **`apps/craftcrew/src/mcp_bridge.rs`**: the same server, so a task's agent gets `ping` answers and progress while
  a hub call waits. Decision: the bridge keeps sending its calls to the daemon one at a time (a lock), because the
  daemon serves one connection's requests in order and a queued call would otherwise spend its own time limit
  waiting behind another. An unknown hub tool is `-32602` here too.
- `docs/ARCHITECTURE.md` § CraftCrew as an MCP server.

## Files

- `crates/mcp/src/server.rs`, `crates/mcp/src/lib.rs` (exports `Call`, `CallError`, `MAX_LINE`, `PROGRESS_EVERY`).
- `apps/craftcrew/src/mcp_control.rs`, `apps/craftcrew/src/mcp_bridge.rs`.
- `apps/craftcrew/tests/mcp_control.rs` (a raw two-pipe client and one new test).
- `docs/ARCHITECTURE.md`.

## How it was verified

`export CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`, in the worktree:

- `cargo fmt --all -- --check` — clean.
- `cargo clippy -p craftcrew-mcp -p craftcrew-core -p craftcrew-daemon -p craftcrew -p craftcrew-app --all-targets -- -D warnings` — clean.
- `cargo test -p craftcrew-mcp -p craftcrew --no-fail-fast` — 50 test binaries, 256 passed, 0 failed (the whole CLI
  suite, since every hub test goes through the bridge).
- `cargo xtask layers` — OK; `cargo xtask no-api` — OK.

Tests by criterion:

1. `apps/craftcrew/tests/mcp_control.rs::the_server_answers_while_a_tool_waits`, against the real `craftcrew mcp`
   with a task held `running` (`FAKE_WAIT_FILE`): during `task_status` with `wait_seconds: 600`, `ping` and
   `list_tasks` are answered and no response to the wait has come. Unit test
   `server::tests::ping_is_answered_while_a_tool_waits`.
2. The same CLI test: the waiting request carries the token `follow-1` and gets `notifications/progress` with that
   token, a growing number and "task <id>: running, N s"; after `notifications/cancelled` the request gets no
   response and `task_status` says the task still runs; a wait without a token gets no notifications. Unit tests
   `a_cancelled_call_ends_at_once_without_a_response`, `progress_carries_the_token_of_the_request`.
3. `-32602` for an unknown tool: `server::tests::lifecycle_and_tools` and the CLI test (`no_such_tool`).
   `2025-11-25`: `lifecycle_and_tools` (every supported revision is answered with itself) and the CLI test's
   `initialize`. The line limit: `a_line_longer_than_the_limit_is_skipped` (the reader in pieces, and the server with
   a real line over 32 MiB followed by a `ping`).

## Not done

- A hub call of a task (the bridge) cannot be cut short by a cancellation: see follow_ups.
- No test sends two long hub calls at once through the bridge; the lock is covered by reading the code only.

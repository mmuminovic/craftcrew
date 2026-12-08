---
schema_version: 1
iteration: 1
intent: initial
summary: "No method is answered before hello and the connection keeps the client's name; approvals and changed permission settings are audited with who did it; a task's own agent decides and sets nothing unless the task is Dangerous; the audit's rows are chained (migration 024) and craftcrew audit --verify names where it breaks."
created_at: 2026-12-08T03:10:59Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "The task guard rests on what the client says of itself (CRAFTCREW_TASK in hello): an agent that removes the variable or writes to the socket by hand is not stopped. A check of the connecting process (peer pid and its ancestors) would close that; not done."
  - "CRAFTCREW_TASK was checked with fake-agent only: that real claude / codex / agy pass it on to the commands they run was not tried (no prompt may be sent)."
  - "The window's demo data still says by: desktop; the real name is craftcrew-app."
  - "After ffmpeg-deps wave 2 (Approval.subject) is merged, crates/daemon/src/approvals.rs decide() builds its audit details from approval.app: keep the signed details (origin::sign) when resolving."
---

## What was done

1. **Nothing before `hello`.** `crates/ipc/src/server.rs` answers every method but `hello` with `NO_HELLO` until the handler has accepted a `hello` that names the client (also `status`, `shutdown`, `subscribe`). The server itself keeps the first word of `client` and the `task` for the connection (`Ctx::client`, `Ctx::task`), so no handler has to (the 24 fake daemons of the window's tests work unchanged). The daemon refuses a `hello` without a name.
2. **Every client says who it is.** CLI: `craftcrew`; `craftcrew mcp`: `craftcrew-mcp`; `craftcrew mcp --task <id>`: `hub:<id>` (`daemon_client::set_client`); the window already says `craftcrew-app`. A program built on `craftcrew_ipc::Client` that sends a request without `hello` is introduced by the library with its file name, so tests and other areas' code that connect directly keep working. testkit has no IPC client.
3. **Who decided.** `approvals.decide` writes `by: <client name>` (and `always_command: true`) instead of `by: "user"`; `app.review` too. `config.set` / `config.unset` of `default_permission`, `apps.<app>.default_permission`, `confirm_dangerous` (and `apps_lifecycle.ask_before_restart_in_dangerous`, the next unit's setting) write the audit row `permission_setting {key, from, to, by}`; nothing when the value does not change. `craftcrew audit` and the window's Audit screen show both in words.
4. **`CRAFTCREW_TASK`.** The runner starts every agent of a task with `CRAFTCREW_TASK=<id>` (`craftcrew_agents::spawn::TASK_VAR`; a value inherited from wherever CraftCrew was started is dropped, and the CLI starts the daemon without it). `craftcrew_ipc::Client` sends it in `hello` as `task`. For such a connection, unless the task is Dangerous, the daemon refuses `approvals.decide`, `app.review`, `config.set`, `config.unset`, `permissions.resolve` and any method but `hub.*` that asks for Dangerous mode, with a sentence saying who does it instead. A Dangerous task is not held back; its rows carry `by_task`.
5. **The audit chain.** Migration `024_audit_chain.sql`: English trigger messages, columns `prev_hash` / `hash`, table `audit_head`. `insert_audit` writes the hash of the row before and its own (SHA-256, `sha2` was already a workspace dependency) in one transaction. `repo::verify_audit`, IPC `audit.verify`, `craftcrew audit --verify [--json]` (exit code 1 and the row when it breaks). Rows from before the migration are read as before and covered together by the first new row.

## Decisions (nobody was asked)

- **Enforcement is in the daemon, not in the CLI commands.** The brief names `approve`, `config set` and `permissions` in `apps/craftcrew/src/lib.rs`; the daemon refuses their methods for a task's connection instead, so the MCP server started by an agent is covered too and there is one place. The three commands end with the daemon's sentence and exit code 1.
- **Also refused: asking for Dangerous mode** (`--dangerously-skip-permissions` on `run`, `session`, `transfer`, `recipe run` by a Standard task's agent), and `app.review`. Not in the brief; it is the same hole (an agent giving itself or its child task the mode that asks nothing).
- **`craftcrew permissions` is refused whole** under a non-Dangerous task, as the brief says, though it only reads.
- **`Hello` got an optional field `task`** and `TASK_VAR` lives in `crates/proto/src/ipc.rs` (a shared file): both the agents crate and the ipc client need it. Old clients and daemons read each other as before (optional, skipped when empty): no protocol bump.
- **Migration number 024, with 021 to 023 missing in this branch.** The gap test now allows the reserved 21..=25 to be missing (the same text ffmpeg-deps wrote, so the merge has no conflict), and `Db::migrate` runs every migration a database has not run rather than only those past its newest: a database that ran 024 before 021 or 022 were merged would otherwise skip them for good.
- **The chain has no secret.** It shows a row changed or removed by someone who drops the triggers; whoever rewrites every hash and `audit_head` afterwards is not caught. Said in ARCHITECTURE.

## Files

- `crates/proto/src/ipc.rs` (`Hello.task`, `TASK_VAR`, `task_of_env`), `crates/proto/src/audit.rs` (new), `crates/proto/src/lib.rs`
- `crates/ipc/src/server.rs`, `crates/ipc/src/client.rs`
- `crates/agents/src/spawn.rs`, `crates/daemon/src/runner.rs`
- `crates/daemon/src/origin.rs` (new), `crates/daemon/src/{lib,methods,approvals}.rs`, `crates/daemon/tests/daemon.rs`
- `crates/core/src/migrations/024_audit_chain.sql` (new), `crates/core/src/repo/{audit,mod}.rs`, `crates/core/src/db.rs`, `crates/core/Cargo.toml`
- `apps/craftcrew/src/{lib,daemon_client}.rs`, `apps/craftcrew/tests/{audit_chain (new),approvals,mcp_control,run}.rs`
- `crates/ui-egui/src/audit_screen.rs`, `crates/testkit/src/fake_agent_run.rs`
- `docs/ARCHITECTURE.md`, `docs/GUIDE.md`

## How it was verified

- `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test -p craftcrew --no-fail-fast` on the committed tree: 280 passed, 0 failed (55 test programs).
- `cargo test -p craftcrew-ipc -p craftcrew-daemon` and `-p craftcrew-ui-egui -p craftcrew-app -p craftcrew-recipes` on the committed tree: 0 failed. `craftcrew-proto`, `craftcrew-agents`, `craftcrew-core`, `craftcrew-testkit` (705 passed with ipc, daemon and recipes) were run before the last change to `crates/ipc/src/server.rs` and the daemon's `hello` handler and not again after it; they do not use the server.
- `cargo xtask layers`, `cargo xtask no-api`: OK.
- Acceptance 1: `crates/daemon/tests/daemon.rs` `nothing_before_hello_and_a_permission_setting_is_audited_with_who_changed_it` (a raw connection gets "say `hello` first" for `config.set` and the setting is unchanged), and `crates/ipc` `nothing_but_hello_before_hello`.
- Acceptance 2: `apps/craftcrew/tests/mcp_control.rs` (`by: craftcrew-mcp` after `decide_approval`), `apps/craftcrew/tests/audit_chain.rs` (the changed settings in `craftcrew audit`).
- Acceptance 3: `apps/craftcrew/tests/audit_chain.rs` (trigger dropped, row 3 deleted: `--verify` ends with 1 and "row #4 does not follow row #2"; the old row without a hash is still listed), and six unit tests in `repo/audit.rs`.
- The task guard: `crates/daemon/tests/daemon.rs` `a_task_s_own_client_gives_itself_nothing_unless_the_task_is_dangerous`, `apps/craftcrew/tests/approvals.rs` `an_agent_does_not_answer_its_own_request`; `run.rs` checks the fake agent got `CRAFTCREW_TASK` of its task.

## Not done

- A first full run of the window's tests failed (43 tests) because their fake daemons did not set the client's name; the server now keeps it itself and the rerun passed. No test file of the window was changed.
- No check with the real agent CLIs, no run of the real app, `cargo xtask check-windows` not run.

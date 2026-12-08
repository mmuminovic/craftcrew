---
schema_version: 1
iteration: 1
intent: initial
summary: The CLI no longer panics on a closed stdout, ends with one of seven documented exit codes, prints errors as JSON on stdout with --json, names all three agents in --help, and the daemon reads CRAFTCREW_LOG
created_at: 2026-12-08T04:10:00Z
criteria_met: [1, 2, 3, 4]
follow_ups: ["Commands that follow work in phases or a session message now end with 6 when the work stops for the user (it was 0): tests in other areas that run `session send --plan-first`, `session decide … --wait` or `session next --wait` through `Sandbox::ok` must use the new `Sandbox::waits`.", "Wave 2: bring the commands other agents add (`deps`, `agents capabilities`) in line: `outln!`, `--json` errors, not-found texts that start with `no <thing> \"…\"`.", "`apps/craftcrew/tests/mcp_control.rs::a_task_handed_over_and_followed` failed once in seven runs under load: `task_status` right after `decide_approval deny` can still read `waiting_approval`. Not from this unit; the wait in `mcp_control.rs` (unit 07) should not return on an approval that is already decided.", "The Settings screen still says \"The key stays on this Mac\" (`crates/ui-egui/src/settings_screen.rs:485`, the UI area).", "`--json` for `run`, `attach` and `session send` (one line per event) stays out of scope, as the brief says; with `--json` their errors are JSON all the same."]
---

# A CLI scripts can trust

Commit `8035e74` on `crew/platform`.

## What was done

- **No panic on a closed stdout.** The 102 `println!` / `print!` calls left in `session_cmd.rs`, `tasks_cmd.rs`,
  `tts_cmd.rs`, `approval_prompt.rs` and `run.rs` are `outln!` / `out!` (which drop what no one reads). The crate
  has `#![deny(clippy::print_stdout)]` in `lib.rs`: `Cargo.toml` takes its lints from the workspace
  (`[lints] workspace = true`), where a per-crate lint cannot be added, so the attribute is the crate's way. Checked
  that it fires: a `println!` added by hand fails clippy with "use of `println!`".
- **Exit codes** (`apps/craftcrew/src/exit.rs`, new): 0 done, 1 failed, 2 wrong usage, 3 the daemon is not available,
  4 not found, 5 the followed work failed or was cancelled, 6 the followed work stopped for the user, 130 Ctrl+C (as
  before). Commands still return `Result<(), String>`. An error whose kind is known where it is made is marked there
  (`exit::with(Exit::TaskFailed, …)`: `run`/`continue`/`resume`/`attach` "N of M tasks failed", `session send` "the
  message did not finish", a failed recipe run, failed or cancelled work in phases, the daemon that cannot be reached
  or started). The rest is told by how the message starts (`exit::classify`): the connection errors of
  `craftcrew_ipc::IpcError` are 3, the daemon's `no task|session|project|recipe run|recipe|template|skill "…"` and
  `no approval #…` are 4, `craftcrew_proto::ParseError` ("unknown value … allowed values") is 2. Unit tests build the
  real error values and hold those texts in place.
- **6, "waits for the user"**: `session send --plan-first`, `session decide … --wait` and `session next --wait` end
  with 6 when the plan or a phase waits for a decision or the plan asks; `run` and `session send` end with 6 when the
  agent answered with questions or "shall I start?" instead of working. What waits is printed as before, and nothing
  is printed as an error. Without `--wait`, `decide` and `next` end with 0 (they did what was asked).
- **`--json` errors**: with `--json` anywhere before `--`, an error is one JSON object on stdout and nothing on
  stderr: `{"error": "no task \"zz\"", "kind": "not_found", "exit_code": 4}`. This includes errors of the command
  line itself (`Cli::try_parse_from`; help and version print as before).
- **`--help`** names Claude Code, Codex and Gemini (the Antigravity CLI, `agy`) and lists the exit codes and the
  JSON error; the crate's description names the three agents.
- **`CRAFTCREW_LOG`** sets the daemon's log level; `ORK_LOG` still works when only it is set
  (`crates/daemon/src/lib.rs`, `log_variable`).
- **"on this Mac"**: "… is not installed on this computer." (`crates/core/src/hub.rs`, the one line the brief names)
  and the description of the MCP tool `apps_status`.
- `docs/GUIDE.md`: "From a script" (the table of exit codes, the JSON error, an example), and `CRAFTCREW_LOG` under
  Troubleshooting.

## Files

- `apps/craftcrew/src/exit.rs` (new), `apps/craftcrew/src/lib.rs` (the lint, `main_from`, `daemon()`, `parse_app`,
  `daemon_status`/`daemon_stop`, the help), `run.rs`, `session_cmd.rs`, `recipe_cmd.rs`, `tasks_cmd.rs`, `tts_cmd.rs`,
  `approval_prompt.rs`, `daemon_client.rs`, `mcp_control.rs` (one description), `apps/craftcrew/Cargo.toml`.
- `crates/daemon/src/lib.rs` (the log variable only), `crates/core/src/hub.rs` (one message).
- Tests: `apps/craftcrew/tests/exit_codes.rs` (new), `apps/craftcrew/tests/phases_cli.rs` and
  `apps/craftcrew/tests/common/mod.rs` (`Sandbox::waits`).
- `docs/GUIDE.md`.

## How it was verified

`export CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`, in the worktree:

- `cargo fmt --all -- --check` — clean.
- `cargo clippy -p craftcrew-core -p craftcrew-daemon -p craftcrew -p craftcrew-app --all-targets -- -D warnings` — clean.
- `cargo test -p craftcrew --no-fail-fast` — 40 test binaries, 211 passed, 1 failed:
  `mcp_control::a_task_handed_over_and_followed` (the race described in follow_ups); `cargo test -p craftcrew --test
  mcp_control` then passed six times in a row. An earlier run stopped at the known flaky
  `phases::improve_decline_and_a_failed_phase_in_an_app_lane`, which passed in this one.
- After the last edits (the help's wording of code 6, the log variable, one more test):
  `cargo test -p craftcrew --lib --test exit_codes --test phases_cli --test run --test sessions --test recipes`
  (18 + 4 + 2 + 11 + 7 + 7 passed), `cargo test -p craftcrew --test exit_codes` three times, `cargo test -p
  craftcrew-daemon` (35 + 11), `cargo test -p craftcrew-core hub` (13).
- `cargo xtask layers` — OK; `cargo xtask no-api` — OK.

Tests by criterion (`apps/craftcrew/tests/exit_codes.rs`):

1. `a_closed_stdout_is_not_a_crash`: `bash -c 'set -o pipefail; craftcrew tasks --json | true'` exits 0, and eleven
   commands of every kind of output run with a closed stdout end with 0 and no panic; an error still ends with its code.
2. `every_way_of_ending_has_its_exit_code`: 0 (a setting, a run that ends well), 2 (unknown command, invalid value,
   missing `--stop`, unknown app), 4 (task, session, template, recipe, recipe run), 1 (an invalid setting value),
   5 (a run whose task fails), 6 (a plan that waits; an agent that asks), 3 (`daemon --status` with no daemon; a
   socket path that is too long). Unit tests in `exit.rs` for the classifier.
3. `with_json_an_error_is_a_json_object_on_stdout`: the daemon's answer, a wrong command line and a daemon that is
   not there, each parsed as JSON from stdout with empty stderr; without `--json` nothing changed.

`help_names_the_agents_and_the_exit_codes` for the help text.

## Not done

- 130 (Ctrl+C) has no new test; that path was not changed.
- Exit code 5 is tested for a failed task; the paths for a failed recipe run, a message that did not finish and
  failed work in phases set the same mark and were not each run to a failure.
- "on this Mac" in code comments and in the Settings screen is not changed (other areas' files).

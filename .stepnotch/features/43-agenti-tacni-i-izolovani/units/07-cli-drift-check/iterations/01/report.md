---
schema_version: 1
iteration: 1
intent: initial
summary: "doctor holds each agent CLI against the versions CraftCrew was tested with (the range, and an empty-prompt start with a task's arguments in every permission mode) and warns when it is outside the range or refuses an argument; the help parser takes an option only at the options' own indent; and each CLI now waits for the hub a little longer than the hub can take."
created_at: 2026-12-08T13:00:00Z
criteria_met: [1, 2, 3]
follow_ups:
  - "agy 1.5.25 says for this account: '--mode auto is not available for this account; continuing in the default mode.' A Gemini task in the Auto mode therefore runs in agy's default mode, where a headless run denies what it would ask about. doctor and Settings now show the line; what the Auto mode should mean for agy on such an account is not decided."
  - "The empty-prompt check tells whether the arguments are taken, not whether the CLI's output still has the shape the parsers read; a version newer than the range stays a warning for that reason."
  - "AGENTS.md does not list `cargo xtask cli-versions [--probe]` yet (I do not change the project instructions)."
  - "Claude Code moves an MCP call that runs past two minutes to a background task (its docs); how a headless `claude -p` behaves with a followed export of an hour was not tried, since that needs a real prompt."
  - "agy's `timeoutSeconds` in a workspace `.agents/mcp_config.json` is from its documentation and its binary's strings; `agy mcp list` does not show workspace servers, so it could not be confirmed without a prompt."
---

## What was done

**The CLI check (the unit).**
- `craftcrew_agents::drift`: `tested(agent)` holds the oldest and newest version each adapter was checked with (Claude Code 2.1.296-2.1.339, Codex 0.162.1-0.171.0, agy 1.4.3-1.5.25); `standing` compares by the numbers of a version; `probe` starts the CLI with exactly what `build_command` gives a task (hub, instructions, turn limit, material, the secrets' deny rules), once per permission mode, with nothing on stdin, and judges the answer against what a tested version says ("Input must be provided", "No prompt provided via stdin.", agy's `init` event). A refused argument is named in the CLI's own words; what a CLI warns about is passed on.
- agy is asked only when it is signed in (otherwise it would open its OAuth flow). It opens an empty conversation for each start; the probe deletes exactly those again with `agy conversations clean --yes <id>...`, by the ids of its `init` events.
- `doctor`: `DoctorReport.cli_checks` (new module `craftcrew_proto::drift`: `CliCheck`, `CliStanding`, `CliProbe`, `ProbeState`, `warnings()`). The check is kept per CLI, version and sign-in in `~/.craftcrew/cache/agents/<agent>-cli-check.json` (a week; a failed one an hour; a skipped one not at all). `craftcrew doctor` prints the range and the state under each agent and a warning line for each finding; Settings shows the warnings under the agent's row.
- `fake-agent` answers an empty prompt as the real CLIs do (and is no run then); `FAKE_EMPTY_PROMPT` makes it refuse an argument or warn like agy; `FAKE_AGENT_VERSION_<AGENT>`; its default versions moved into the tested ranges (2.1.300, 0.163.0, 1.4.3).
- Help parser (`models::help_options`): an option is a line at the options' own indent (or four columns in for a long-only option, as clap sets them); a deeper line that starts with a dash is a wrapped description. `claude --help` of 2.1.339 has 17 such lines ("--resume <session-id>, continues that"), which were read as options before.
- `cargo xtask cli-versions [--probe]`: the installed CLIs against the ranges, failing outside them; not part of ci.

**Deadlines for the hub's answers (the manager's extra item).**
- `adapter::tool_deadline(longest)` = longest + 5 minutes; `AgentRunOptions::mcp_tool_deadline` (65 minutes by default). The runner sets it from the larger of `[hub] job_minutes` and `approval_timeout_s`.
- Codex: `-c mcp_servers.craftcrew.tool_timeout_sec=<s>` (its default is 60 s). Claude Code: `"timeout": <ms>` in the hub's entry of the MCP configuration, and `MCP_TOOL_TIMEOUT` and `CLAUDE_CODE_MCP_TOOL_IDLE_TIMEOUT` in its environment (it gives up on a silent stdio server after 30 minutes otherwise). agy: `"timeoutSeconds": <s>` in `.agents/mcp_config.json` (its default is 3 minutes per call).
- `claude::mcp_config`, `claude::write_mcp_config`, `gemini::mcp_config` and `gemini::write_workspace_files` take the deadline as a new last argument.

Decisions:
- A version newer than the range is a warning even when the arguments are taken (the output's shape is not checked); a tested version that was not asked (agy not signed in) is no warning.
- The check runs once per CLI version, not on each `doctor`, because it starts each CLI four times.
- The approval timeout counts for the deadline too: with Codex's 60 s default a question waiting for the user was given up on after a minute.
- Claude Code's environment limits are set over a value of the user's own.

## Files

- `crates/agents/src/drift.rs` (new), `models.rs`, `auth.rs` (`ask_with`), `adapter.rs`, `codex.rs`, `claude.rs`, `gemini.rs`, `env.rs`, `run.rs`, `lib.rs`
- `crates/proto/src/drift.rs` (new), `ipc.rs`, `lib.rs`
- `crates/daemon/src/doctor.rs`, `runner.rs`
- `apps/craftcrew/src/lib.rs` (`describe_doctor`)
- `crates/ui-egui/src/state.rs`, `settings_screen.rs`, `demo.rs`
- `crates/testkit/src/fake_agent.rs`, `fake_agent_run.rs`, `fixtures/README.md`
- `xtask/src/cli_versions.rs` (new), `main.rs`
- Tests: `crates/agents/tests/drift.rs` (new), `gemini.rs`, `claude.rs`, `codex.rs`; `crates/testkit/tests/fake_agent.rs`; `apps/craftcrew/tests/cli_drift.rs` (new), `tool_deadlines.rs` (new), `doctor.rs`; `crates/ui-egui/tests/settings_screen.rs`, `window.rs`
- `docs/ARCHITECTURE.md` (new section "CLI versions"; "The agent's CLI waits that long too" under the followed jobs)

## How it was verified

- Acceptance 1: `apps/craftcrew/tests/cli_drift.rs` — a fake Codex 0.180.0 and a fake agy 1.2.4 give the warnings in `craftcrew doctor` and in `doctor --json`; a fake Codex that refuses `--skip-git-repo-check` is named; each CLI is started four times for the first `doctor` only; no start is recorded as a run. `crates/agents/tests/drift.rs` the same at the adapter's level; a test holds the table in ARCHITECTURE equal to `tested`.
- Acceptance 2: `crates/agents/tests/gemini.rs` `the_installed_agy_takes_a_tasks_arguments` — skipped without `agy` and when it is not signed in. On this machine (agy 1.5.25, signed in) it passed and reported the note about the Auto mode; `agy conversations list` said "No saved conversations found." afterwards.
- Installed CLIs, no prompt sent: `the_installed_claude_and_codex_take_a_tasks_arguments` (Claude Code 2.1.339, codex-cli 0.171.0: ok in all four modes); `the_installed_codex_reads_the_hubs_tool_timeout` (`codex <the -c settings> mcp get craftcrew --json` shows `"tool_timeout_sec": 3900.0`); `the_installed_claude_knows_the_hubs_timeout` (`claude mcp add-json` in a configuration folder of the test's takes the hub's entry with `timeout` and refuses a `timeout` that is no number, by name). `cargo xtask cli-versions --probe`: all three tested, exit 0.
- Deadlines: `apps/craftcrew/tests/tool_deadlines.rs` (3900 as installed; 5700 with `hub.job_minutes = 90`; 600 and 2100 when the approval timeout is the longer one; for all three agents), `the_deadline_for_the_hubs_answers_reaches_the_process` (the fake records `tool_env`), unit tests in `adapter.rs`, `env.rs`, `codex.rs`, `claude.rs`, `gemini.rs`.
- Help parser: `a_wrapped_line_that_mentions_an_option_is_not_an_option` (commander's and clap's layouts).
- UI: `settings_screen.rs` finds the warning under Codex's row and none for a tested Claude Code; looked at in the demo (`--demo`, temporary home and workspace, `--control 7943`): the agy note shows under its version in the warning colour.
- After merging media-studio (decccd9): `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; tests of `craftcrew-proto`, `craftcrew-testkit`, `craftcrew-agents`, `craftcrew-daemon`, `craftcrew-ui-egui`, `xtask` and `craftcrew` (all 53 test files, in three foreground parts): all passed, neither flaky test failed; `cargo xtask layers`; `cargo xtask no-api`.

## Not done

- Nothing was run through a real CLI with a prompt, so neither a followed export of an hour nor agy's `timeoutSeconds` was seen to hold in a real task.
- While finding out what agy answers to an empty prompt I started it five times by hand; the five empty conversations this left in `~/.gemini/antigravity-cli/conversations/` (the only ones there) I deleted again by their ids with `agy conversations clean --yes`. `cache/last_conversations.json` there still names the scratch folder of that try.

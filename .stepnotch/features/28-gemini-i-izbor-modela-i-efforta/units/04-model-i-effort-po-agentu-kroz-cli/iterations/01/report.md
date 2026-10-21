---
schema_version: 1
iteration: 1
intent: initial
summary: Model and effort per agent — adapters' flags, tasks.effort (migration 14), [agents.<agent>] defaults, checking against the catalog, CLI/IPC/MCP flags, per-agent values for --agent both, session inheritance
created_at: 2026-10-21T04:10:00+02:00
criteria_met: [1, 2, 3, 4, 5, 6, 7, 8, 9]
follow_ups:
  - "`tasks.enqueue` now answers `{tasks, warnings}` (`Enqueued`) rather than a bare list, so its warnings have somewhere to go. Every caller in the repo was updated (CLI run, MCP run_task, the runner test); a client built from older code would no longer read it."
  - "`TaskSummary` was not given `model` / `effort`; the task details (`TaskInfo`) carry `effort` beside `model`, which is where `craftcrew show` and the app's Retry read them. Unit 05 can add them to the summary if the task list should show them."
  - "Validation uses the kept catalog (`~/.craftcrew/cache/agents/<agent>-models.json`) of any age and never asks the CLI. Before the first `craftcrew agents models` (or `agents.models` call) nothing is checked, with a `log::info!`. A session message without its own model is checked against the agent's efforts (or `[agents.<agent>]`), not the inherited model's."
  - "The coordinator's `sessions.coordinator_effort` is in the config, wired into the coordinator task and covered by the config test. No end-to-end crew test sends an effort through a coordinator."
  - "Recipes: no `effort` field in agent `[[steps]]` (out of scope); recipe and transfer tasks take `[agents.<agent>]`."
  - "The full `cargo xtask ci` and `cargo xtask check-windows` were not run here (the stepnotch check runs ci). Passing: fmt, clippy -D warnings (workspace, all targets), and 56 of 56 test binaries — craftcrew-agents, -core, -daemon, -proto, -testkit, -ui-egui (all), and the craftcrew bin plus its run, runner, both, sessions, crew, mcp_control, cli, config, gemini, agents_models, transfer and recipes tests."
---

## What was done

**Adapters**: `AgentRunOptions.effort`.
- Claude: `--effort <e>`.
- Codex: `-c model_reasoning_effort="<e>"` (TOML-quoted) for `exec` and `exec resume`. The key is
  in the codex-cli 0.163.0 binary; codex has no flag for it.
- Gemini: `--effort <e>`, except when the model's slug names its effort (`effort_in_name`:
  `-low|-medium|-high`).
- No effort, no flag. Module doc comments and command tests were updated
  (`adapter::tests::the_effort_as_each_cli_takes_it`).

**Database**: `014_task_effort.sql` adds `tasks.effort`. `Task.effort`, `COLUMNS`,
`set_task_options(model, effort, max_turns)`, `TaskInfo.effort` (serde default). `continue_task`
copies the parent's model and effort, unless the continuation gives others.

**Config**: `[agents.claude|codex|gemini]` with `model = ""` and `effort = ""`, and the comment
from the brief (`AgentDefaults`, `Agents::of`). `sessions.coordinator_effort` sits beside
`coordinator_model`. All the keys are `config set` text keys. An unknown effort still loads; it is
checked when a task is sent.

**Choosing**: `craftcrew_core::runner::agent_choice(task, config)` gives the task's own value,
then `[agents.<agent>]`, else `None` (no flag). It is called when the task starts
(`daemon/runner.rs`), so a change to the config holds for queued tasks.

**Checking**: `craftcrew_agents::models::check(catalog, model, effort)` and the daemon's
`agent_models::check_choice` (with the `[agents.<agent>]` defaults filled in, against the kept
catalog) run in `tasks.enqueue`, `sessions.send` and `tasks.continue`:
- an effort the model doesn't take is an error ("gpt-5.6-luna does not support effort ultra;
  choose one of: low, medium, high, xhigh, max"); with no model, it is checked against the agent's
  efforts;
- a Codex or Gemini model the list doesn't name is a warning; any full Claude model name is fine;
- an effort given with a Gemini slug that names its effort is a warning (it isn't sent).

**CLI / IPC / MCP**:
- `craftcrew run --model/--effort`, repeatable, each either one value or `<agent>=<value>`
  (`run::parse_choice`; it refuses mixing the two, duplicates and empty values);
- `craftcrew session send --model --effort`, and `craftcrew continue --model --effort`;
- help text points to `craftcrew agents models`; `craftcrew show` prints the effort;
- IPC: `tasks.enqueue` `model` / `effort` are an `AgentValue` (a string or `{agent: value}`) and
  the answer is `Enqueued {tasks, warnings}`; `sessions.send` has `effort` and
  `SessionSent.warnings`; `tasks.continue` takes `model` / `effort`;
- MCP `run_task` takes `effort`, plus `models` / `efforts` objects for agent both;
  `continue_task` takes `model` / `effort`;
- the app's Retry (`retry_request`) keeps the effort.

**`--agent both`**: `TaskSpec.model` / `effort` are `Option<AgentValue>`. `enqueue` gives each of
the two tasks its own value. One bare value for both is refused with: "with --agent both, give
each agent its own: --model claude=… --model codex=… (e.g. --model claude=opus --model
codex=gpt-6-sol), or set [agents.<agent>] model". Outside "Both", the `<agent>=` form must name the
task's agent. With nothing chosen, each agent takes its own `[agents.<agent>]` when it starts.

**Sessions**: `effort` follows the same path as `model`. A message inherits only from the last
message of the conversation it continues, which `to_resume` already limits to the same agent and
lane. A message to another agent takes nothing; the existing model code already behaved that way
and the test confirms it. The coordinator uses `coordinator_effort` (empty: the message's effort),
and the crew's `Brief` carries the message's effort to the steps; the answer uses the
coordinator's effort.

**Docs**: in ARCHITECTURE.md, Models and effort now covers the order of choice, the flags per CLI,
checking and where the choice is given. I also updated Working modes › Both, Sessions (inheritance
and the coordinator) and Key types (`TaskInfo`, `AgentValue`, `AgentModels`). GUIDE.md has rows
for `agents.<agent>.model/effort` and `sessions.coordinator_effort`.

## Tests
- Adapter command tests for each agent, including Codex resume, the Gemini slug case and the
  no-flag case.
- Core: `enqueue` with per-agent values, a bare value for both, `<agent>=` naming another agent;
  `agent_choice` order; the db migration and columns tests updated.
- Config: template contents, `set agents.codex.effort high`, reading, an unknown effort,
  `coordinator_effort`.
- `models::check` against the catalog fixtures; `run::parse_choice`.
- `apps/craftcrew/tests/both.rs`: a bare `--model` / `--effort` refused; per-agent values reach
  each CLI (`FAKE_AGENT_LOG`); each agent's `[agents.<agent>]` when nothing is chosen; an
  unsupported effort refused before anything is queued.
- `apps/craftcrew/tests/sessions.rs`: effort and model inherited by the same agent, not by
  another; the refused effort; the warning for an unlisted Codex model; a full Claude name;
  `continue` keeping the model and effort, or overriding the effort.

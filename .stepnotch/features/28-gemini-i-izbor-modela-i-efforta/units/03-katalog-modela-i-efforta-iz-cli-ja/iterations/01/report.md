---
schema_version: 1
iteration: 1
intent: initial
summary: Model and effort catalog read from each CLI (codex debug models, claude --help, agy models/--help), kept by the daemon (agents.models) and shown by craftcrew agents models
created_at: 2026-10-21T02:40:00+02:00
criteria_met: [1, 2, 3, 4, 5, 6, 7, 8]
follow_ups:
  - "Claude Code's default effort isn't in its `--help`, so Claude's `default_effort` is `None` (the brief's example shows `high*`). Unit 04 can add it if the default turns out to matter, e.g. as a built-in value with a note."
  - "agy 1.4.3 prints `agy models` as `<slug>\\t<name>` and `--help` on stderr. Both are handled, and `agy-models.txt` is the real output from this machine, not built from the docs. `agy --help` lists efforts `low|medium|high|xhigh|max`, so the agent-level Gemini efforts have five values; the built-in fallback stays `low, medium, high` (the docs)."
  - "Built-in Codex efforts, used only when `codex debug models` fails, are `low … xhigh` (a guess at what every recent model takes)."
  - "`agents.models` asks `<cli> --version` on every call to check that the kept catalog is still current (well under a second). A kept catalog is reused only if that version matches."
  - "The full `cargo xtask ci` and `cargo xtask check-windows` were not run here (the stepnotch check runs ci). Passing: fmt, clippy -D warnings (workspace, all targets), and tests for craftcrew-agents (all), craftcrew-testkit (all), craftcrew-proto, craftcrew-daemon (its method list now includes `agents.models`), and the craftcrew bin unit tests plus the cli, agents_models and doctor tests."
---

## What was done

**proto** (`ipc.rs`): `CatalogSource {Cli, Builtin}` (serialized as "cli"/"builtin"),
`AgentModel {id, name, efforts, default_effort}` and `AgentModels {agent, models, efforts,
default_effort, source, cli_version, error}`, with a serde round-trip test.

**`crates/agents/src/models.rs`** (new): pure parsers plus one I/O function.
- **Codex** (`codex_catalog`): keeps only `visibility == "list"` models, sorted by `priority`
  (stable). `id = slug`, `name = display_name`, the model's efforts from
  `supported_reasoning_levels`, and its `default_reasoning_level`. The agent-level efforts are the
  union, the default is the first model's.
- **Claude** (`claude_catalog`): `help_options` joins wrapped help lines. The aliases are the quoted
  words in `--model` (the apostrophe in "model's" is filtered out), plus `haiku`. Efforts come
  from the parentheses in `--effort`. Text it doesn't recognize gives the built-in `fable, opus,
  sonnet, haiku` / `low … max` with `source: builtin`.
- **Gemini** (`gemini_catalog`, `agy_model_list`): `<slug>\t<name>` lines, two-space columns, bare
  slugs or JSON; headers and stray lines are skipped. Efforts come from the `--effort` description
  in `agy --help` (`low|medium|high|xhigh|max`), else the built-in `low, medium, high`. A slug
  ending in `-low|-medium|-high` gets empty efforts.
- **Reading** (`read`, `read_at`): through `auth::ask` (cleaned env, 20 s), with the version from
  `--version`. A missing CLI gives `"<bin> is not installed"`; a failure gives "`<bin> <args>`
  failed: …". Either way the catalog has built-in efforts, `source: builtin`, and no panic.
  `agy --help` is read from stdout and stderr, because the real one prints on stderr. Found by
  running it.
- Efforts are sorted none < minimal < low < medium < high < xhigh < max < ultra, unknown ones
  after.

**Daemon** (`crates/daemon/src/agent_models.rs`, `methods.rs`): `agents.models {agent?, refresh?}`
returns `Vec<AgentModels>` (one agent, or all three in `AgentKind::ALL` order, read in parallel).
Each catalog is kept in `~/.craftcrew/cache/agents/<agent>-models.json` as `{fetched_at,
catalog}`. It is reused when younger than a day and the CLI's current `--version` equals its
`cli_version`; `refresh` reads again. Catalogs with an `error` are not kept. No lock is held, and
the IPC server already gives each connection its own thread.

**CLI**: `craftcrew agents models [claude|codex|gemini] [--refresh] [--json]` (new top-level
`agents`, usage in the module doc comment, `override_usage` and help text). Each agent gets a
header ("Codex (codex 0.163.0, from the CLI)", or "Gemini (agy is not installed)"), then a line per
model with its efforts, the default marked `*`. Claude's aliases go on one line with "(or a full
model name)"; a model whose effort is in its name shows "(effort in its name)". Checked against the
real CLIs in a temporary CRAFTCREW_HOME: Claude 2.1.305 (4 aliases, low…max), Codex 0.163.0 (7
listed models with their own efforts and defaults), and agy 1.4.3 (6 models; 4 with the effort in
the slug). The second call took 0.05 s from the cache.

**testkit**: fixtures in `fixtures/models/`:
- `codex-debug-models.json`: real, cut down, with 2 hidden models and the order shuffled to test
  the sort;
- `claude-help.txt`: real wrapped lines;
- `agy-models.txt` and `agy-help.txt`: real agy 1.4.3 output.

`fake-agent` answers `codex [-c …] debug models`, `claude --help`, `agy models` ("Fetching
available models..." on stderr) and `agy --help` (on stderr). `FAKE_MODELS` / `FAKE_MODELS_<AGENT>`
replace a list or make it `fail`. Documented in the fixtures README.

**Docs**: ARCHITECTURE.md has a new "Models and effort" section covering the sources per agent (a
table), built-in fallbacks and errors, the cache and `agents.models`, and the CLI command.
ARCHITECTURE.md has no list of IPC methods to update.

## Tests
- `models.rs` unit tests: effort order; Codex fixture (hidden models out, priority order, efforts
  and defaults, union, bad JSON); Claude fixture and the built-in case; joining wrapped help
  lines; Gemini fixture, the effort in the slug, other formats; a missing CLI for each agent.
- proto serde test; `fake_agent` catalog replies; `agents_cmd` table formatting.
- `apps/craftcrew/tests/agents_models.rs`, with the daemon and fake agents:
  - all three catalogs from their CLIs, cache files written, and the table with `*`;
  - the cache: kept (no second list call), `--refresh`, another CLI version, older than a day;
  - a missing `agy` and a failing `codex debug models`: errors and built-in efforts, not kept.

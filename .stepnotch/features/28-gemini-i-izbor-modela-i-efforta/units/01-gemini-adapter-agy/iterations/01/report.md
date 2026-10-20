---
schema_version: 1
iteration: 1
intent: initial
summary: AgentKind::Gemini and the agy (Antigravity CLI) adapter — command, parser, permissions, env, sign-in, limits, fake agy, fixtures and docs; built from the official docs, agy not installed
created_at: 2026-10-21T00:40:00+02:00
criteria_met: [1, 2, 3, 4, 5, 6, 7, 8, 9]
follow_ups:
  - "Check against a real `agy` (not installed here, so nothing has been run against it): the prompt goes in through `--input-format stream-json` with no `-p` (see below); does `--print-timeout 24h` work in that mode, and are `--mode plan|accept-edits`, `--sandbox`, `--add-dir` and `--conversation` all accepted? The docs don't cover `--mode` or `--add-dir` for headless runs. Then add `agy --help` to the flag check in `crates/agents/tests/permissions.rs` (it already runs when `agy` is on PATH)."
  - "Where the task's agy settings go: `gemini::workspace_settings(mode)` returns `{\"permissions\":{\"allow\":[\"mcp(craftcrew/*)\"]}}` (the rule syntax is from https://antigravity.google/docs/permissions/). The docs only describe the user's `~/.gemini/antigravity-cli/settings.json` and a workspace's `.agents/mcp_config.json`, not a workspace settings file. `WORKSPACE_SETTINGS_FILE = \".agents/settings.json\"` is therefore unconfirmed. The runner (next unit) must check that agy reads it, or else find another way to allow the MCP tools; otherwise they are soft-denied in headless runs."
  - "Gemini sign-in is inferred, not asked: agy has no documented status command and keeps its tokens in the system keyring, which is never read. If `~/.gemini/antigravity-cli/` exists, the check says Subscription (\"Google account\"); with no folder it says NotLoggedIn (GEMINI_NOT_LOGGED_IN); `modelProvider: \"gemini\"` or `auth.type` gemini-api-key/agent-platform in its settings.json means ApiKey. With a real agy, check whether that folder appears at sign-in and whether `agy --help` has a status command."
  - "The `auto` mode is `--mode accept-edits` without `--sandbox`: the docs show nothing between accept-edits and `--dangerously-skip-permissions` (maybe the `toolPermission: proceed-in-sandbox` setting). Revisit once real agy can be checked."
  - "The Gemini usage-limit wordings (limits::PATTERNS gemini-*, fixtures gemini/limit and limits/gemini-*) follow the old Gemini CLI, because the agy docs give no quota message. Replace them with real agy text when one is seen."
  - "`cargo xtask record-fixtures` does not record agy yet (xtask/src/record.rs RECORDED = Claude, Codex); gemini/ fixtures are built from the docs. How agy names MCP tools isn't documented: the fixtures use `mcp_craftcrew_<tool>`, and screenshot detection matches by the end of the name."
  - "Issue google-antigravity/antigravity-cli#318 (agy prints nothing or hangs when stdout is not a terminal) is not checked; no pseudo-terminal workaround was built. If it shows up with real agy, the runner needs a pty through rustix."
  - "`context_tokens` is the `input_tokens` of the last agent_response step's `usage`. The docs don't say whether that is the last request's input or a running total."
  - "fake-agent's `FAKE_MCP_CALLS` doesn't work for agy yet: its MCP configuration will be a file in the task folder, written by the next unit."
  - "Side effects of `AgentKind::ALL` including Gemini, kept minimal for the next unit to revisit: `AgentKind::is_extra()` / `AgentStatus::absent_extra()` were added to proto. `craftcrew doctor` lists Gemini but never fails because of it. The top-bar badge shows Gemini only once doctor finds `agy`. Settings › Subscriptions has a Gemini row (status only; the agent choosers are unchanged). `concurrency.gemini` (default 2) was added to config so the scheduler's per-agent limit covers Gemini."
  - "The full `cargo xtask ci` was not run here (the stepnotch check runs it). Passing: fmt, clippy -D warnings (workspace, all targets), `cargo xtask no-api`, `cargo xtask check-windows`, and tests for craftcrew-agents (all), craftcrew-testkit (all), craftcrew-proto, craftcrew-ui-egui (all), craftcrew-daemon --test daemon, craftcrew --test doctor --test tts, craftcrew-core lib (runner/config/journal), and xtask no_api. In the first parallel run, the testkit `fake_agent` test binary hung once. Six later runs (one serial, five parallel) passed in under a second, so the cause wasn't found."
---

## What was done

**proto** — `AgentKind::Gemini = "gemini"` ("Gemini: `agy` (Antigravity CLI), signed in with a
Google AI Pro/Ultra account"), in `ALL`. Plus `AgentKind::is_extra()` (Gemini) and
`AgentStatus::absent_extra()`, so a machine without `agy` behaves as before.

**Every exhaustive match**, fixed with the smallest change: UI display name "Gemini" and a
`TOKENS.gemini` colour (recipe graph, tasks, apps screen, settings login label "Google AI
Pro/Ultra"), core journal ("Gemini"), scheduler limits (`concurrency.gemini`), run.rs / auth.rs
names, CLI `agent_name`, `xtask record` (Gemini not recorded). The prompt bar and the Settings
agent choosers are unchanged.

**Adapter** `crates/agents/src/gemini.rs` (`GeminiAdapter`, registered in `get_adapter`):

```
agy --input-format stream-json --output-format stream-json --print-timeout 24h
    [--conversation <id>] [--model <m>] --add-dir <ws>/exchange [--add-dir extra…] [--add-dir read…]
    <mode flags>
stdin: {"event":"user","message":{"content":"<instructions>\n\n---\n\n<prompt>"}}
```

- **Deviation from the brief, on purpose:** the headless docs say `-p`/`--print`/`--prompt`
  takes the prompt *as its value* (`agy -p "…"`). A bare `-p` would swallow the next argument,
  and anything after it would put the prompt on the command line. So I used the brief's fallback:
  `--input-format stream-json` with a `user` event on stdin, which the docs show without `-p`
  (`printf … | agy --input-format stream-json --output-format stream-json`). The process exits
  once stdin is closed and the turn is over, and the runner already closes stdin. Criterion 2
  ("`agy -p --output-format stream-json …`") is therefore met in intent (stream-json, prompt only
  on stdin) but not in its exact wording.
- agy has no system-prompt file, so CraftCrew's instructions go before the prompt in a new
  conversation, as for Codex.
- Parser: `init` → SessionStarted (conversation_id). An agent_response's `text_delta`s are
  joined, and Text is sent on DONE. For a tool step, ToolCall is sent once per `step_index`
  (ACTIVE may repeat), and DONE → ToolResult (ok = `tool_info.error` null, summary = output or
  `error.message`) plus a Screenshot for `…app_screenshot`. `result` SUCCESS → Usage
  (input/output/num_turns/cache_read; context = last response step's input) and then
  Done{ok:true}. Any other status gives LimitReached (when the text is a limit), then Error
  ("authentication required" → GEMINI_NOT_LOGGED_IN), Usage, Done{ok:false}. Unknown lines go to
  `log::debug!`.
- `max_turns`: finished tool steps are counted, and once there are more than `max_turns` the
  parser emits `Done{ok:false, turns_exceeded}` and returns a `stop_reason`, as for Codex.
- `workspace_settings(mode)` allows `mcp(craftcrew/*)` in every mode (tested). Writing it is
  the next unit's job.

**Permissions** (`permission_args`, tables in the module doc and ARCHITECTURE.md): read →
`--mode plan --sandbox`; standard → `--mode accept-edits --sandbox`; auto → `--mode
accept-edits`; dangerous → `--dangerously-skip-permissions`. Resuming uses the same flags.

**Environment** (`env.rs`): `REMOVED_VARS` now also has GEMINI_API_KEY, GOOGLE_API_KEY,
GOOGLE_APPLICATION_CREDENTIALS, GOOGLE_GENAI_USE_VERTEXAI, GOOGLE_CLOUD_PROJECT and
GOOGLE_CLOUD_LOCATION. A new `GOOGLE_VARS` list has AGY_ADC_AUTH, GOOGLE_CLOUD_QUOTA_PROJECT,
GCLOUD_PROJECT and CLOUDSDK_CORE_PROJECT (from the agy authenticate docs). The pattern
prefixes now include GEMINI_ and GOOGLE_GEMINI_ (so GOOGLE_GEMINI_BASE_URL and every
GEMINI_*KEY|TOKEN|BASE_URL are caught), and GOOGLE_GENAI_USE_ is a provider switch. A by-name
test is in `env.rs`.

**Finding and sign-in** (`auth.rs`): `bin_name` = `agy`, display name "Gemini (Antigravity
CLI)". `locate` already looks in `~/.local/bin`, and on Windows it also looks in
`%LOCALAPPDATA%\agy\bin` (`windows_install_dirs`, tested). The version comes from `agy
--version`. The sign-in comes from agy's folder and settings (see follow-ups); it never spends
the subscription and never reads the keyring. `GEMINI_NOT_LOGGED_IN` says "sign in by running
`agy` once in a terminal"; a run's "authentication required" maps to it in the parser and in
`run::finish` (stderr). `AuthCache` now has one slot per agent.

**Limits**: patterns `gemini-exhausted-quota`, `-exhausted-capacity`, `-quota-will-reset`,
`-quota-exceeded`, `-resource-exhausted`, `-usage-limit`, `-rate-limit`. `reset_time` now also
reads "reset after", "retry in" and "retry after". Five limits fixtures were added to
`cases.json` (three limits, two non-limits).

**testkit**: `fake_bin_dir` links `agy`, which is the `gemini` agent for the `FAKE_*_GEMINI` /
`gemini=` variables. `--version` → `agy 1.2.4` (`FAKE_AGENT_VERSION`). `-p …` or
`--input-format …` replays `FAKE_FIXTURE(_DIR)`, by default `gemini/ok.jsonl`. With no sign-in
(`FAKE_AUTH_GEMINI=none`, `FAKE_AGENT_STATE=gemini=none`, or `gemini=none` in FAKE_AUTH_FILE) it
exits 1 with "Error: authentication required". The fake's reported API variables include the
Google ones. Fixtures `gemini/{ok,mcp-tools,error,limit}.jsonl` follow the headless schema, and
`agent_fixtures` checks each field against the documented field list. The README says they come
from the docs and were not recorded.

**xtask no-api**: forbids `generativelanguage.googleapis.com` and `aiplatform.googleapis.com`,
package names containing `gemini` / `genai` / `generativeai` (none in the current graph), and
creating `Command::new("agy")` outside spawn.

**Docs**: in ARCHITECTURE.md I updated rule 2 (agy, Google variables, how sign-in is checked),
rule 5 (fake agy), the permissions table (Gemini column plus a note on soft-denied tools and
workspace settings), the agents crate line, `AgentKind` in Key types, and the Platforms row for
finding `claude` / `codex` / `agy`.

## Tests added
- `gemini.rs` unit tests: the command (new conversation, continuation with model,
  `--add-dir`, every mode), a one-line stdin event, settings, each fixture through the parser,
  not signed in, unknown lines, max_turns.
- `crates/agents/tests/gemini.rs`: end to end through `run_adapter` with fake agy (success and
  what the process gets: no Google keys, no prompt in the arguments; MCP tools and a screenshot;
  error; limit; not signed in; max_turns stops the process).
- `tests/permissions.rs` (Gemini flags are documented ones; `agy --help` when installed), the
  whole-table test in `permissions.rs`, `tests/auth.rs` (signed in / signed out / API key / not
  installed, only `--version` asked), auth unit tests (Windows folder, `gemini_login`), the
  limits fixtures, testkit `fake_agent.rs` and `agent_fixtures.rs` for agy.
- Updated for Gemini: the CLI doctor tests, the daemon `agents.limits` test, the UI settings
  screen test, the UI badge test.

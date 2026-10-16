---
schema_version: 1
iteration: 1
intent: initial
summary: Usage now carries cache read/write and last-request context size (Claude), kept in usage_json and shown as "context 281K · cache 95%" on Sessions and Tasks
created_at: 2026-10-16T20:29:47Z
criteria_met: [1, 2, 3, 4, 5]
follow_ups:
  - "Tests were NOT run (the user asked to run them at the end): run `cargo xtask ci` to confirm criterion 6. Already checked: `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings` (so every test compiles), `cargo xtask layers`, `cargo xtask no-api`."
  - "Not committed yet; the commit to main follows the review / sn-done flow."
---

## What changed

**Proto** (`crates/proto/src/lib.rs`, `ipc.rs`)
- `AgentEvent::Usage` has three new fields, `cache_read_tokens`, `cache_write_tokens` and
  `context_tokens`, all `Option<u64>` with `#[serde(default)]`. `input_tokens` means what it meant
  before (everything read, cached or not). rustfmt reflowed the whole enum to one field per line
  because the variant now has attributes.
- `TaskUsage` has the same three fields with `#[serde(default, skip_serializing_if = "Option::is_none")]`.
- Tests: an old `Usage` event JSON and an old `TaskUsage` both deserialize, and an old `TaskUsage`
  serializes back with exactly the old keys.

**Claude parser** (`crates/agents/src/claude.rs`)
- The cache numbers come from `result`: `cache_read_input_tokens` → `cache_read_tokens`, and
  `cache_creation_input_tokens` → `cache_write_tokens`.
- `ClaudeParser` remembers the input of the last `assistant` line
  (`input + cache_creation + cache_read` of `message.usage`). It overwrites the value each time
  rather than adding to it, so repeated lines with the same `message.id` count once. Lines with a
  non-null `parent_tool_use_id` (a subagent's requests) are skipped, because they are not the
  agent's own context. I made this call myself; the brief doesn't mention it.
- Tests in `crates/agents/tests/claude.rs`:
  - `usage_of_the_real_output` runs over `fixtures/real/claude.jsonl`. That file has two
    `assistant` lines with the same id. Expected: context = 2 + 15,162 + 10,469 = 25,633,
    cache read 10,469, cache write 15,162.
  - `the_context_is_the_last_request_of_the_agent_itself` checks that the last request wins and
    that subagent lines are ignored.
  - The expected values in the existing fake-agent tests were updated.

**Codex parser** (`crates/agents/src/codex.rs`)
- `cached_input_tokens` → `cache_read_tokens` and `cache_write_input_tokens` → `cache_write_tokens`.
  `context_tokens` is always `None`.
- Test `usage_of_the_real_output` runs over `fixtures/real/codex.jsonl` and expects 14,259 in and
  12,288 cached. The existing tests were updated.
- New testkit helper `real_agent_fixture(agent)` returns the path to `fixtures/real/<agent>.jsonl`.

**Daemon**
- `runner.rs`: a new `usage_json(&AgentEvent)` serializes a `TaskUsage`. The old keys are always
  present, as before; the new ones appear only when the agent reported them. A unit test covers
  Claude (all fields), Codex (cache only) and an agent that reports neither.
- `methods.rs` (`tasks.history`) maps the three new keys into `TaskUsage`.

**UI** (`crates/ui-egui/src/tasks_screen.rs`)
- `short_tokens(n)` formats counts as `950`, `2.4K`, `46K`, `1.2M`. There was no compact helper
  before; `grouped` stays for the existing line.
- `context_text(task)` returns "context 281K · cache 95%". Each part appears only when it was
  reported. Cache = cache_read / input_tokens, rounded, and skipped when input is 0.
- `spent()` shows the existing line unchanged. When there is context/cache data, it adds
  ` · context … · cache …%` as its own label on the same wrapped row, with the tooltip "Context:
  what the agent read in its last step. Cache: the share of all it read that came from the prompt
  cache." Without that data it lays out exactly as before.
- Unit tests: `the_context_and_the_cache` and `token_counts_at_a_glance`.
- Kittests:
  - `tests/sessions_screen.rs`: the done `t1` message shows "context 41K · cache 95%". In the
    two-answer test both messages show "Took …" but only one shows context/cache.
  - `tests/task_screen.rs`: finished `t1` shows "context 281K · cache 95%". `t2`, which only has
    the older numbers, shows its usual line and no context or cache.

**Docs**
- `docs/ARCHITECTURE.md`: the `Usage` type is updated, and a "Usage" paragraph explains each field
  for each agent, the rule against summing duplicates of one `message.id`, and backward
  compatibility.
- `docs/GUIDE.md`: the "What it took" item now describes `context …` and `cache …%`.

No money amounts anywhere. The ArtCraft apps were not touched, and no API crates were added.

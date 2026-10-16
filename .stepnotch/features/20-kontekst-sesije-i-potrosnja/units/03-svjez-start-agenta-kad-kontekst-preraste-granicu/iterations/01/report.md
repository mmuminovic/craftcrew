---
schema_version: 1
iteration: 1
intent: initial
summary: A session message starts a fresh agent conversation (fresh_reason context/user) when the last context grew past sessions.fresh_after_tokens or the user asks; the UI shows the reason, a hint and "Fresh start"
created_at: 2026-10-16T21:14:11Z
criteria_met: [1, 2, 3, 4, 5]
follow_ups:
  - "Tests were NOT run, at the user's request (they test at the end). Run `cargo xtask ci` to confirm criterion 6 and the new tests. Already checked: `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings` (every test compiles), `cargo xtask layers`, `cargo xtask no-api`."
  - "No UI screenshot was taken (`--control 7990` + `ui.screenshot`). The desktop app stops the running daemon when it opens, which would interfere with the user's sessions. The screens are covered by kittests only."
  - "Fixed in passing: the previous unit (crew.md) was committed with one failing assertion in `apps/craftcrew/tests/sessions.rs` (`a_session_goes_on_in_one_folder_and_another_is_independent` expected the old 'The user: Make it red' recap; that message now comes through the journal). The test now checks `## Session journal`, `**Asked:** Make it red` and `**Result:** OK`."
---

## What changed

**Config** (`crates/core/src/config.rs`)
- New `[sessions]` section with `fresh_after_tokens: u64` (default 150000; `0` = never).
- Added to `DEFAULT_TOML` with an explanation, and to `KEYS` as `sessions.fresh_after_tokens`, an integer from 0 up. `craftcrew config set` accepts it, and the test that checks keys against the struct covers it.

**Migration 9** (`009_fresh_start.sql`, registered in `db.rs`)
- Adds `tasks.fresh_reason TEXT`.
- `Task.fresh_reason: Option<String>` is read through `COLUMNS` / `from_row`. New setter `set_task_fresh_reason`.
- Tests:
  - `db::the_columns_of_tasks`: every column the repository reads exists, and `fresh_reason` is the last one. For this, `COLUMNS` is exported as `repo::TASK_COLUMNS`.
  - `repo::tasks::why_a_message_started_afresh`: round trip, plus an unknown task id.

**Daemon** (`sessions::send`)
- `SendParams.fresh` (serde default).
- The decision: with a `previous` conversation to resume, the message starts fresh when `p.fresh` is set (`user`), or when `previous.usage.context_tokens > fresh_after_tokens` and the limit is above 0 (`context`). Otherwise it resumes as before.
- A fresh message gets no `session_id` and gets `fresh_reason`. Model and `max_turns` still come from `previous`.
- Log line as in the brief: `(a fresh claude session: context N tokens)`.
- Constants `FRESH_CONTEXT` and `FRESH_USER`.
- Codex has no `context_tokens`, so only `fresh` affects it.

**Instructions** (`session_context`)
- A new `fresh` argument. When it is set, the agent gets the `FRESH_START` sentence ("You start a fresh conversation in this session to keep the context small; …").
- The journal comes as for any message that doesn't resume: `remembered` is just this task, so every entry is included.

**IPC**: `TaskSummary.fresh_reason` (serde default, skipped when None). `TaskInfo` carries it through its flattened summary, and every struct literal was updated.

**CLI**: `craftcrew session send --fresh` (usage line and help text updated).

**UI**
- `sessions_screen::fresh_line` puts a small line above a message:
  - "New agent conversation — the last one had 281K tokens of context". The number is the `context_tokens` of the last earlier message to the same agent that had a conversation; without that number the line says "the last one had grown too big".
  - "New agent conversation, as you asked".
- `fresh_hint` shows above the prompt bar: "The next message starts a fresh agent conversation (context 281K > 150K)". It uses the chosen agent's last conversation in the open session, and stays hidden when "Fresh start" is already on or the limit is 0.
- "Fresh start" checkbox in the prompt bar, only when a session is open. It sends `fresh: true` and turns off after a successful send.
- The limit lives in `Defaults.fresh_after_tokens`. It is read with the prompt bar's other defaults (`config.get`) and refreshed from `config.all` when Settings loads, so the UI never reads files itself.
- Settings: a new field "Fresh start after (tokens)" (0..=2,000,000) with an explanation.

**Tests**
- New fixture `crates/testkit/fixtures/claude/big-context.jsonl`: `success` with context 241,002. It is added to the fixture field check and to the README.
- Integration test `apps/craftcrew/tests/sessions.rs::a_conversation_grown_too_big_starts_afresh`, with fake-agent and `FAKE_FIXTURE_CLAUDE=big-context`:
  - (a) over 150K: no `--resume`, `fresh_reason=context`. Its system prompt file has the sentence and `## Session journal` with message 1.
  - (d) limit `0`: resumes.
  - (b) under a 500K limit: resumes.
  - (c) `fresh: true` and `craftcrew session send --fresh`: no `--resume`, `fresh_reason=user`.
- Kittest `sessions_screen::a_fresh_start_is_shown_and_can_be_asked_for`:
  - both lines appear, and not above the first message;
  - the hint appears when the context is over the limit, and disappears with "Fresh start" on;
  - the checkbox puts `fresh: true` in the request and turns off after `SessionSent`;
  - with a small context there is no hint and no line.
- Settings kittest: the new field shows the configured value and updates `defaults.fresh_after_tokens`.
- A core unit test for `FRESH_START`.

**Docs**
- `docs/GUIDE.md` 6.7: the "fresh start" item, and the config table gains `sessions.fresh_after_tokens`.
- `docs/ARCHITECTURE.md` Sessions: the decision, `fresh_reason`, the instructions, Codex, and what the UI shows.

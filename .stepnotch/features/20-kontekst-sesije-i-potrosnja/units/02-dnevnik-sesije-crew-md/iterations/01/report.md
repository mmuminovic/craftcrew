---
schema_version: 1
iteration: 1
intent: initial
summary: The daemon appends an entry to the session journal crew.md after every message; an agent that doesn't remember a message gets the newest entries under "## Session journal"
created_at: 2026-10-16T20:44:22Z
criteria_met: [1, 2, 3, 4, 5]
follow_ups:
  - "Tests were NOT run, at the user's request (they test at the end). Run `cargo xtask ci` to confirm criterion 6 and the new tests. Already checked: `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings` (every test compiles), `cargo xtask layers`, `cargo xtask no-api`."
  - "The integration test is in `apps/craftcrew/tests/sessions.rs` (`every_message_is_in_the_session_journal`), not in `crates/daemon/tests/`. The fake-agent session tests already live there (the `Sandbox` with fake `claude`/`codex` on PATH and temporary CRAFTCREW_HOME/WORKSPACE); `crates/daemon/tests` has no fake-agent setup."
  - "A `Limited` task that later goes on and ends again gets a second entry with the same task id (append only). The agent is not affected: `tail` skips the current task's id. Possible future step: replace the older entry for the same id."
  - "The entry time is when the message was sent (`task.created_at`), using the same `local_time` helper as `HistoryRow.when`."
---

## What changed

**`crates/core/src/journal.rs`** is a new module, exported from `lib.rs`:
- Constants: `FILE = "crew.md"`, `TAIL_MAX = 6000`, `FILES_MAX = 30`.
- `entry(n, task, when, files)` builds one entry:
  - It starts with the marker `<!-- craftcrew task <id> -->`.
  - The heading is `## Message n · when · Claude|Codex · apps (display names) · state`.
  - `**Asked:**` is at most 300 characters, joined onto one line.
  - `**Result:**` is `final_text` (at most 1200 characters). On failure it is "did not finish: <error ≤ 300>". With neither, it is "(no answer; …)".
  - `**Files:**` lists at most 30 files, then "… and N more", or `none`.
- `append(folder, entry)` opens the file in append mode. If the file is empty or new, it first writes the header `# Session journal` + "Written by CraftCrew after every message. Agents read it; edit it only to add notes of your own." Nothing already in the file changes.
- `entries(text)` finds entries by a marker on its own line with a non-empty id. An entry ends at its last `**Files:**` line before the next marker. Whatever follows, up to the next marker, is the user's text: it belongs to no entry and stays in the file.
- `tail(text, skip, max_chars)` returns the newest entries not in `skip`, in chronological order, within `max_chars`, with "(N older entries left out)" in front when some are dropped. The note counts toward the limit. If not even the newest entry fits, its beginning is returned with "…". Returns `None` when there is nothing to show.
- `changed_files(folder, since_ms)` lists files with `mtime >= started_at`, as relative paths, sorted. It skips folders starting with a dot, `screenshots/` at the top level and `crew.md`. The walk is bounded (depth 8, 20,000 entries).
- Unit tests:
  - entry format, failure, length cuts, the 30-file limit
  - append: header written once, the user's note stays and belongs to no entry
  - markers
  - tail: skip, the limit with the note, cutting a single entry, `None`
  - `changed_files`: the exclusions, and an old mtime

**`session_context`** (`crates/core/src/runner.rs`):
- It now also takes `journal: Option<&str>` and `remembered: &BTreeSet<String>`.
- When there are entries the agent doesn't remember, it adds `## Session journal` with the required sentence and `tail(...)`. This also happens for a resumed session, e.g. a Claude message after a Codex one.
- The question/answer recap (`SESSION_RECALLED`) only covers earlier messages that have no journal entry. A session without `crew.md` works exactly as before.
- New test `a_session_with_a_journal`; the existing test was updated.

**Daemon:**
- `sessions::context` reads `crew.md` from `s.workdir`. "Remembered" means the current task plus the earlier messages with the same `session_id`.
- New `sessions::journal(d, id, &outcome)` writes the entry. It is called **before** `finish_task` from three places, so the next message already finds the entry:
  - `runner::finish` (done/failed/limited/cancelled of a running task)
  - `runner::cancel` for a task that wasn't running
  - `runner::recover` (interrupted)
- A write error is only `log::warn!`; the task doesn't fail. `methods::local_time` became `pub(crate)`.

**Integration test** (`apps/craftcrew/tests/sessions.rs`), with fake-agent:
- Message 1 (Claude) makes files while it runs: `logo.svg` and `exports/logo.png` go in the entry; `screenshots/` and `.background/` don't. The entry says `· Claude · VectorCraft · done`.
- The user then adds a note to `crew.md`.
- Message 2 (Codex, `FAKE_FIXTURE_CODEX=error`) ends `failed`. Its `~/.craftcrew/prompts/<task>.system.md` contains `## Session journal` and message 1's entry, and not the old "The user: …" recap.
- `crew.md` ends with exactly two entries. The file only grew (it starts with the old text plus the note), and the note is still there.

**Docs:**
- `docs/ARCHITECTURE.md` (Sessions): the format, when it is written, the only writer, append-only, the user's notes, what an agent is given.
- `docs/GUIDE.md` 6.7: what `crew.md` is, and that CraftCrew only adds to the end and your notes stay.

The UI already lists `crew.md` in the session's files (only folders starting with a dot are hidden), so nothing changed there.

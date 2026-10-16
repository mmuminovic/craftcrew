---
schema_version: 1
iteration: 1
intent: initial
summary: Sessions get a mode (single | per_app); in per_app each message names one app and resumes that app's own lane, with only its tools, its role in the instructions and the other lanes from the journal
created_at: 2026-10-16T21:37:49Z
criteria_met: [1, 2, 3, 4, 5]
follow_ups:
  - "Tests were NOT run, at the user's request (they test at the end). Run `cargo xtask ci` to confirm criterion 6 and the new tests. Already checked: `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings` (every test compiles), `cargo xtask layers`, `cargo xtask no-api`."
  - "The integration test uses fake-agent and fake app bundles (`make_fake_app_bundle`), but doesn't start a fake-craft app: none of these checks needs a running app (`hub.list` reads the tools without starting one)."
  - "fake-agent gives every Claude run the same session id, so the test can't show *which* conversation the second VectorCraft message resumed by id alone. It shows it in two ways: the PhotoCraft message in between gets no `--resume` (in `single` mode it would have resumed), and the second VectorCraft message does get one. The lane rule (`to_resume`: same agent, `apps == [app]`) is in one function."
  - "The fresh-start rule per lane is the existing code applied to the lane's `previous`. No separate integration test for it in `per_app` mode."
---

## What changed

**Proto**
- `SessionMode { Single, PerApp }` (`single` / `per_app`, defaults to `Single`) is defined in `lib.rs` with `named_enum!`, the macro the other enums use, which gives it `FromStr`/`Display`/`NAMES`. It is re-exported from `ipc.rs`.
- `SessionSummary.mode` (serde default `Single`) and `SessionSummary.agents: Vec<SessionAgent>` (default, left out when empty).
- `SessionAgent { app, agent, messages, last_task, context_tokens, state }`.
- Test: an old summary without these fields still reads as `single` with no lanes.

**Core**
- Migration `010_session_mode.sql`: `sessions.mode TEXT NOT NULL DEFAULT 'single'`.
- `Session.mode`: an unknown value is read as `single`. New setter `set_session_mode`; the repo test covers default, change and an unknown id.
- `session_context` gets a 7th argument, `lane: Option<CraftApp>`. With it, the agent is told `runner::lane_role(app)`, the sentence from the brief, also with the first message. Journal entries the lane doesn't remember (other lanes, fresh starts) come through the existing `remembered` set, which is the tasks with the same `session_id`.
- Unit test: the PhotoCraft lane's role and the other lane's entries; a single-mode session has no role sentence.

**Daemon** (`sessions.rs`, `methods.rs`)
- `SendParams.mode: Option<SessionMode>`. The effective mode is `p.mode`, else the existing session's, else `single`.
- In `per_app`, a message must name exactly one app (`p.apps.len() == 1`), checked **before** a new session would be created. Otherwise it fails with `ONE_APP_PER_MESSAGE`: "This session has an agent per app: name one app for this message (several apps need the coordinator)".
- A changed mode is stored from this message on. `sessions.set_mode {id, mode}` changes it from the next message; it is registered and added to the method-list test.
- `to_resume(earlier, agent, lane)`: in `per_app`, the last message with the same agent, `apps == [app]` and a `session_id`; otherwise the same as before. The fresh-start rule (`fresh_after_tokens`, `fresh`) applies to it unchanged, so it holds per lane. The task gets `apps = [app]`, so the hub offers only that app's tools.
- Switching from `per_app` back to `single` resumes the last message to the same agent, as before.
- `context` passes the lane (`lane_of`).
- `summary_of` computes `agents` (`lanes`): one lane per (app, agent) for single-app tasks, in the order they first worked, with message count, last task, its `context_tokens` and state.

**CLI** (`apps/craftcrew`)
- `session send --per-app` / `--single` sets the mode. `--app` is an alias for `--apps`, so `session send --per-app --app vectorcraft "…"` works.
- `session mode <SESSION> single|per-app` (accepts `per_app` too).
- `session agents <SESSION> [--json]`: a table of APP, AGENT, MESSAGES, CONTEXT (`41K`), STATE. For a `single` session it says how to switch.
- The help text explains the mode.

**Integration test** (`apps/craftcrew/tests/sessions.rs::an_agent_per_app_has_its_own_conversation`), with fake-agent and `FAKE_ARGS_OUT`:
- A message with two apps is refused, and no session is created for it.
- VectorCraft, then PhotoCraft, then VectorCraft again:
  - the PhotoCraft message has no `--resume`;
  - the second VectorCraft message has `--resume` with the session of the first;
  - the PhotoCraft task has `apps == [PhotoCraft]`;
  - its system prompt has the role sentence and the VectorCraft entry from the journal.
- `hub.list` for the PhotoCraft task: no VectorCraft tools, and every `app` enum is `["photocraft"]`.
- Two apps, or none, are refused in the existing session.
- `SessionSummary.agents`: VectorCraft (2 messages, last task = the second VectorCraft message) and PhotoCraft (1), all done. `session agents` works as a table and with `--json`.
- `session mode … single` → the next message without an app resumes as before. `sessions.set_mode` switches back.
- `session send --per-app --app photocraft` creates a new `per_app` session with one lane. `--per-app` with two apps fails.

**Docs**
- `docs/ARCHITECTURE.md` Sessions: the "An agent per app" item (migration, IPC, the rule, the refusal, the lanes, CLI, and the difference from `run --mode per_app`).
- `docs/GUIDE.md` 6.7: the "An agent per app" item with the CLI commands.
- The `sessions.rs` module doc.

Out of scope and untouched: the coordinator / messages for several apps, the UI for the mode and lanes, skills per app, and `craftcrew run --mode per_app`.

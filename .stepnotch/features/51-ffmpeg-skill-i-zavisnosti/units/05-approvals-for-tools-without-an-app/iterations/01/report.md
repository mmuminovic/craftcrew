---
schema_version: 1
iteration: 1
intent: initial
summary: "Approvals and the policy know a second kind of subject, a hub tool that works without an app: a risky media_run now asks the user in Standard (refused in Auto, done in Dangerous), narrate and fetch_file go through the same gate, and old rows and old clients still read. Commit e37354e on crew/ffmpeg-deps."
created_at: 2026-12-08T12:00:00Z
criteria_met: [1, 2, 3]
follow_ups:
  - "transcribe (video), images_batch (image) and generate_image (ai-generation) are not in this branch: each should call Hub::tool_allowed(backend, \"<tool>\", &effect, &params)? before it writes, in place of Policy::media, so a risky call asks instead of being refused."
  - "render_html and captions_merge still use their own read-only check (not named in the brief); the same one call would move them, and their labels are already in Subject."
  - "The gap test for migration numbers allows missing numbers only inside 21..=25 (reserved for this round); when 021, 023, 024 and 025 are all merged the range can go back to none."
  - "Allow always for this command (always_command) is refused for a tool subject; the approval views still show that button for every request, so the UI agent may want to hide it when the request has no app."
  - "The task detail's filter by app leaves out a tool's ApprovalNeeded event when one app is chosen (event_app returns None for it), as it does for every event without an app."
---
## What was done

- **The subject** (`crates/proto/src/subject.rs`, new): `Subject::App(CraftApp)` or `Subject::Tool(String)`, with `label()` (what people read: "PhotoCraft", "Media tools", "Narrator", "Web references", …), `id()`, `app()`, `tool_name()` and `From<CraftApp>`. On the wire it is one key, `"app": "photocraft"` or `"tool": "media_run"`, flattened into the struct that carries it, so everything written before reads as it did and an old client that reads `app` still reads an app's approval.
- **Carried by** `ApprovalRequest`, `ApprovalInfo` (`crates/proto/src/ipc.rs`), the `AgentEvent::ApprovalNeeded` event (`crates/proto/src/lib.rs`), the hub's `ApprovalAsk` and the repository's `NewApproval` / `Approval`: the field `app: CraftApp` became `subject: Subject` in each.
- **Migration 022** (`crates/core/src/migrations/022_approval_subject.sql`): `approvals` is rebuilt with `app` nullable and a new `tool` column, exactly one of the two set (a CHECK); rows, their ids and the id counter are kept, the two indexes are made again.
- **The policy** (`crates/core/src/policy.rs`): `MediaEffect` is now `ToolEffect` (`Read`, `Look`, `Write`, `Risky {why, risk}`, `Fenced {why}`) and `Policy::tool(mode, what, effect)` decides for any tool without an app; `Policy::media` is that with the media tool's name. Standard + Risky is now `NeedsApproval`.
- **The hub** (`crates/core/src/hub.rs`): one gate, `Hub::tool_allowed(backend, tool, &effect, &params) -> Result<PermissionMode, String>` (and `tool_allowed_as` with the words for people and the action's name). It takes the strictest mode of the task's apps (a task without apps: its own), decides, and when the user must be asked it asks with the tool as the subject and waits; `Ok` means go on, `Err` is what the agent is told. `media_run`, `narrate` and `fetch_file` use it. For `media_run` the approval's action is `<tool>.<risk>` (`cut.overwrite`, `cut.files`), so "always for this task" covers the same tool and the same kind of risk, and the question names the file.
- **An approved output outside the server's folders**: its folder is added to that task's `FFMPEG_SKILL_ROOTS` (`media::roots_for`, kept per task in the daemon so the server is not started again for every later call); the hub still checks every call.
- **The daemon** (`crates/daemon/src/approvals.rs`): the subject is stored, pushed, recorded and audited (`"tool"` in place of `"app"` in the audit details); an earlier "always" is matched by subject and action; `always_command` on a tool is refused with a sentence before anything is decided.
- **Texts** (subject only): the CLI's `approvals`, `approve`, the terminal question and `run`'s event line, and the UI's notification, session, task detail and task list views print `subject.label()`.
- **Docs**: `docs/ARCHITECTURE.md` § Permission modes has "Hub tools without an app", and the media policy table says a risky call in Standard asks.

## Files

- New: `crates/proto/src/subject.rs`, `crates/core/src/migrations/022_approval_subject.sql`.
- Changed: `crates/proto/src/{lib,ipc}.rs`; `crates/core/src/{db,policy,media,hub}.rs`, `crates/core/src/repo/approvals.rs`; `crates/daemon/src/{approvals,media}.rs`; `crates/ui-egui/src/{notify,sessions_screen,task_detail,tasks_screen,demo}.rs`, `crates/ui-egui/tests/safety.rs`; `apps/craftcrew/src/{lib,run,approval_prompt}.rs`; `apps/craftcrew/tests/{media_engine,approvals,transfer,hub}.rs`; `docs/ARCHITECTURE.md`.

## How it was verified

- Criterion 1: `apps/craftcrew/tests/media_engine.rs::writing_over_a_file_waits_for_the_user_in_standard_is_refused_in_auto_and_works_in_dangerous` (a real daemon, the stand-in media server, `overwrite: true` on a file that exists): in Standard the call waits, the request is listed with `tool: media_run`, action `cut.overwrite` and the file in the question, the task is `waiting_approval`, nothing reaches the server before the answer; allowed, denied, "always for this task" (the next call is not asked) and `--always-command` (refused) are each run; Auto is refused without a request, Dangerous runs without one. The same in the hub alone: `craftcrew-core` `hub::tests::a_risky_media_call_waits_for_the_user_in_standard` (also a timed-out answer and the approved folder reaching the server's roots) and `media_run_by_mode`.
- Criterion 2: the existing approval tests pass with only the field's name changed (`apps/craftcrew/tests/approvals.rs`, `reviews.rs`, `official_mcp.rs`, `transfer.rs`, `hub.rs`, `run.rs`); `db::tests::approvals_from_before_the_tool_subject_keep_their_app_and_number` fills a database as version 20 left it (migrations 1 to 20) with approvals, opens it so that migrations 21 and 22 run, and reads them back with their ids, then checks that the next id goes on and that a row with both or neither of `app`/`tool` is refused; `subject::tests` check the wire form and that old JSON with `app` reads.
- Criterion 3: `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings` (clean); `cargo test --workspace --exclude craftcrew --no-fail-fast`: 1014 passed, 0 failed, 2 ignored; the CLI's tests in three parts: 260 passed, 0 failed; `cargo clippy --target x86_64-pc-windows-gnu` for proto, core, daemon, the CLI and the UI crate: clean; `cargo xtask layers` and `cargo xtask no-api`: OK. Commit e37354e.

## Not done

- `transcribe`, `images_batch` and `generate_image` are not in this branch, so they were not moved; `render_html` and `captions_merge` were left as they are (see follow_ups).
- The ignored manual test `real_tool_pack_through_the_hub` was only adapted (a one-second approval wait before its two risky calls); it was not run again in this unit.
- The approval views were not changed beyond the subject's text.

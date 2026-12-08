---
schema_version: 1
iteration: 1
intent: initial
summary: "media_run with background: true starts a media tool on a server of its own and answers at once with a job id; media_job waits for it and gives its progress or result; a job's progress is the task's Progress events and it is stopped with its task and with the daemon. Commit 1ba0b5c on crew/ffmpeg-deps (on top of the merge of apps-core, fab62a8)."
created_at: 2026-12-08T14:00:00Z
criteria_met: [1, 2, 3]
follow_ups:
  - "A background job does not outlive its task (the unit says so): in a session a render must be waited for in the message that started it. Letting a session's job go on between its messages would need the job kept by session, not by task."
  - "CraftCrew sets no MCP tool timeout for the agents' CLIs. If a CLI ends a tool call sooner than media_job's wait (30 s unless said, at most 600 s), the agent only has to call media_job again; whether Codex's own default is that short was not checked here."
  - "Settings does not show `[media] job_minutes` (120); it is set with `craftcrew config set media.job_minutes <n>`."
  - "The ignored manual test real_tool_pack_through_the_hub does not start a background job with the real tool pack; only the stand-in server was run."
---
## What was done

- **Two tools' worth of contract** (`crates/core/src/media.rs`, `crates/core/src/hub.rs`): `media_run` takes `background: true`; the new `media_job {id, wait_seconds?}` is listed after it (also for a task without apps) and named in the hub's instructions. A background call is checked and decided exactly as any call (paths, the policy, the user's approval for a risky one) and only then started; a tool that only reads or looks answers at once either way. The answer is `{job, tool, state: "running", outputs, next}`. `media_job` waits up to `wait_seconds` (30 unless said, never more than 600) and answers `running` with the last progress line, or a line about the job (`state` `done`/`failed`, `elapsed_s`, `files`) followed by what the tool said; a job that got to no answer is an error with the reason. It only reads, so it works in every mode.
- **The backend** (`HubBackend::media_start`, `HubBackend::media_job`, with defaults; `media::Job`, `JobState`, `JobReport`).
- **The daemon** (`crates/daemon/src/media.rs`): a job is one call on a server of its own (so the task's server keeps answering), on a thread that holds the daemon only while it uses it. It may take `[media] job_minutes` (120, new in `crates/core/src/config.rs`; the server's `FFMPEG_SKILL_TIMEOUT` is a minute less). A task has at most two running at once; the third is refused with the ids that run. What the server says about how far it is becomes the task's `AgentEvent::Progress` ("media export (job m1): 42% (encoding)", at most one in two seconds), between "started in the background" and "finished" / "failed: …". When the job ends the daemon itself records the `FileWritten` events and the audit record (`media_run {…, job}`), whether or not the agent asks again.
- **Jobs end with their task**: `media::end` (a task ended or was cancelled) and the new `media::stop_all` (the daemon stops) stop each running job's server at once, with its process group. A cancelled task gets no extra event; a task that ended while its job still ran gets an `Error` event saying the file was not made.
- **A call that runs out of time** now says to use the background ("call media_run with `background: true` and read the result with media_job").
- **For tests**: `CRAFTCREW_MEDIA_CALL_TIMEOUT_MS` (how long one media call may take) and, in the stand-in server, `FAKE_MEDIA_SLOW_MS` (an `export` that takes that long and reports how far it is).
- **Docs**: `docs/ARCHITECTURE.md` § Media tools: the media engine ("Background jobs"), `skills/README.md`, the config template.

## Files

- `crates/core/src/{media,hub,config}.rs`; `crates/daemon/src/{media,hub,lib,official}.rs`; `crates/testkit/src/fake_ffmpeg_skill.rs`; `apps/craftcrew/tests/{media_engine,hub,crew,phases,sessions}.rs`; `docs/ARCHITECTURE.md`; `skills/README.md`.
- In other areas' files, small: `crates/daemon/src/lib.rs` (the daemon keeps a weak handle to itself, `Daemon::shared`, set once it is shared; `media::stop_all` when it stops) and `crates/daemon/src/official.rs` (`progress_event` is `pub(crate)`, so a job's line is worded as every other progress line).
- `crates/proto` was not changed: the job uses apps-core's `AgentEvent::Progress` as it is.

## How it was verified

- Criterion 1: `apps/craftcrew/tests/media_engine.rs::work_longer_than_a_call_runs_in_the_background_and_is_read_as_a_job` (a real daemon, the stand-in server; one call may take 1 s, an export takes 6 s): the call itself is given up with the sentence about the background; with `background: true` the id comes at once, `media_job` says `running` with a progress line while the task's own server still answers a `probe`, and a waiting `media_job` returns `done` with the file and the tool's answer after more than 5 s; the task's events hold "started in the background", counted progress, "finished" and one `FileWritten`; the audit has the run with its job; the job's server had the two-hour limit and is gone afterwards; two jobs at once are taken and the third refused; a changed `media.job_minutes` is used by the next job.
- Criterion 2: `…::a_background_job_is_stopped_with_its_task_and_with_the_daemon`: a ten-minute export is started, the task is cancelled, the job's server is gone within five seconds, no file is written, `media_job` then says the task has ended, and the task has no `Error` event; the same job in a second task is gone when the daemon is stopped.
- The hub alone: `craftcrew-core` `hub::tests::long_work_is_started_in_the_background_and_read_as_a_job` (what the backend is handed, the policy first, the three states' answers, the wait's default and cap, bad arguments).
- Criterion 3: `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings` (clean); `cargo test --workspace --exclude craftcrew --no-fail-fast`: 1055 passed, 0 failed, 2 ignored; the CLI's tests in four parts: 270 passed, 0 failed; `cargo clippy --target x86_64-pc-windows-gnu` for core, daemon and the CLI: clean; `cargo xtask layers`, `cargo xtask no-api`: OK. Before this unit the merge of media-studio (apps-core) was checked the same way (1054 + 268 passed) and committed as fab62a8.

## Not done

- A task that ends normally while its job runs (the `Error` event) has no test of its own: the tests end a task only by cancelling it or by stopping the daemon. The code path is the same stop, with the event chosen by the task's state.
- Nothing was run with the real tool pack in this unit.

---
schema_version: 1
iteration: 1
intent: initial
summary: "Long exports, renders and bounces are started without waiting and followed to their end (FilmCraft jobs, EffectCraft render queue, SoundCraft's file), with progress events and the new hub tool app_wait; verified against fake apps only, the real apps' list shapes are not checked."
created_at: 2026-12-08
criteria_met: [1, 2, 3, 4, 5]
follow_ups:
  - "Smoke check against the installed FilmCraft and EffectCraft: the reply shapes of `jobs.list` and `renderQueue.list` were not seen (the apps' sources are not on this machine); the parser is tolerant, but a state word it does not know counts as still running until the job limit."
  - "Agents area: Codex's own MCP tool deadline (`tool_timeout_sec`, 60 s by default as far as I know) and Claude's `MCP_TOOL_TIMEOUT` are not set by CraftCrew; a hub call that follows a job for minutes may be cut by the agent's CLI. Not checked here (no prompt may be sent); `crates/agents/src/codex.rs` is the place."
  - "UI area: `AgentEvent::Progress` is stored and pushed but not shown in the window (out of scope here); an hour-long job stores about 780 of them per task."
  - "Video area: `APP_NOTES` in `core/src/runner.rs` still says nothing about long jobs (left to the video agent, as the brief says)."
  - "An EffectCraft render is risky by the existing policy (`renderQueue.render`, render outputs are not checked), so in Standard an export from EffectCraft through `transfer` or `app_execute` asks the user first; unchanged here."
---
## What was done

- **Catalog** (`crates/craft/src/catalog.rs`): `Follow::{Jobs, RenderQueue, Reply}`, the table of long commands and `follow(app, command)`, `follows(app)`, `long_jobs(app)`. FilmCraft: `file.exportMedia`, `export.queue.add`, `export.quick`, `media.createProxies`, `clip.sceneEditDetection`, `tts.render` (jobs); EffectCraft: `renderQueue.render` (render queue); SoundCraft: `file.bounce_mix`, `file.bounce_stems`, `track.bounce` (reply). `CatalogEntry::jobs` (PhotoCraft's method-level jobs) is unchanged.
- **Control client** (`crates/craft/src/control.rs`): `call_following(method, params, on)` (`call` delegates), `wait(job, path, limit, on)`, `JobProgress {app, command, job, fraction, elapsed}` with `text()` and `percent()`.
  - FilmCraft: the command is sent with `"wait": false` among its own params, also when the caller wrote `true`; the job is followed through the command `jobs.list`; the answer is the job's result with the `path` the command named. A caller's own `"wait": false` gets the `{job, …}` reply at once.
  - EffectCraft: `renderQueue.render` is sent with `"wait": false` and `renderQueue.list` is followed until nothing renders; the answer is the queue as it ended; a failed item or a stopped render is an error.
  - SoundCraft: the reply is waited for 95 s (a per-request deadline, `SLOW_REPLY_TIMEOUT`); when the app's own deadline answers `timeout` first (or ours passes), the file at `path` is followed until it has not grown for 3 s.
  - A failed or cancelled job is `AppError` with the app's message; a job over the limit is `JobTimeout`, whose text says where its state is and what cancels it; a follower that stops (`on` returns false) gets `JobLeft`. `JobTimeout.job` is now a `String` and has `how`.
  - Following only reads (`call_read`), so no request is sent twice. Poll: 250 ms for 5 s, 1 s to a minute, 2 s to two, then 5 s. The job limit is 1 h for the three apps (`LONG_JOB_TIMEOUT`), 10 min for PhotoCraft as before.
- **Settings** (`crates/core/src/config.rs`): `[hub] job_minutes = 60` (`HubSettings::job_limit()`, key `hub.job_minutes`, 1 to 1440).
- **Daemon** (`crates/daemon/src/app_calls.rs`, `hub.rs`): `task_call` follows every hub call and `app.call` with `call_following`; a long command of the three apps runs on a connection of its own (`apart`), so the app's shared client stays free for other calls and for `jobs.cancel` / `renderQueue.stop`. Each look at a running job is recorded as `AgentEvent::Progress` for the task; a cancelled or ended task stops the following (`runner::cancelled` is now `pub(crate)`). `DaemonHub::wait` implements `app_wait`.
- **Event** (`crates/proto/src/lib.rs`, `text.rs`): `AgentEvent::Progress {text, done?, total?}` (`done` and `total` are left out of the JSON when unknown), `text::progress_line`, and `tool_line` entries for `app_tools`, `app_tool`, `app_wait`; `craftcrew run` prints progress lines (`apps/craftcrew/src/run.rs`).
- **Hub** (`crates/core/src/hub.rs`): tool `app_wait {app, job?, path?, timeout_s?}` after `app_tool` (a read in every mode; a relative `path` is in the task folder), `HubBackend::wait` with a default (a file only), `HubCall::Wait`, and a sentence in the instructions (never pass `"wait": true`; `app_wait` follows work that still runs).
- **Transfer** (`crates/core/src/transfer.rs`): no logic change: the export step's call now returns only when the job is done, so `wait_for_file` after it is a confirmation (comment updated).
- **Adapters** (`crates/craft/src/adapters.rs`): `"wait": true` removed from FilmCraft's `file.exportMedia` and EffectCraft's `renderQueue.render`.
- **CLI** (`apps/craftcrew/src/lib.rs`): `craftcrew mcp --task` and `craftcrew app <app> call` wait for the daemon as long as a job is followed plus two minutes (`job_request_timeout`), instead of 11 minutes.
- **fake-craft** (`crates/testkit/src/fake_craft/long.rs`, new): `FAKE_JOB_MS`, `FAKE_REPLY_DEADLINE_MS`, `FAKE_JOB_FAIL`; FilmCraft jobs with `jobs.list` / `jobs.cancel`, EffectCraft's queue with `renderQueue.add|render|list|stop`, SoundCraft's blocking bounce; the file grows while the work runs and is whole at the end. `FakeCraftConfig::env(name, value)`.
- **Skills**: `wait: true` removed from `promo-video`, `broll-cutaways`, `ai-commercial`, `ugc-video` and `spec-ad/reference.md`; `app_wait` named in `skills/README.md`; test `no_built_in_skill_sends_wait_true`.
- **Docs**: `docs/APPS.md` § Long jobs rewritten (per app, limits, polling, progress, what is read from the lists, what is not verified) and two notes in the EffectCraft section; `docs/ARCHITECTURE.md` bullet "Long work is followed".

## Deviations from the brief

- "Progress at every poll": at most one event a second (the first 5 s poll four times a second), then one per poll.
- The job limit setting applies to FilmCraft, EffectCraft and SoundCraft; PhotoCraft keeps its 10 minutes.
- The long command runs on its own connection in the daemon (not in the brief): otherwise the app's one shared client would be locked for the whole job and a cancel could not get through.

## Files

`crates/craft/src/{catalog,control,adapters}.rs`, `crates/craft/tests/{control,adapters}.rs`, `crates/core/src/{hub,transfer,config,skills}.rs`, `crates/daemon/src/{app_calls,hub,runner}.rs`, `crates/proto/src/{lib,text}.rs`, `crates/testkit/src/fake_craft/{long,mod,server}.rs`, `crates/testkit/src/spawn.rs`, `crates/testkit/tests/fake_craft.rs`, `apps/craftcrew/src/{lib,run}.rs`, `apps/craftcrew/tests/{long_jobs,hub}.rs`, `skills/{promo-video,broll-cutaways,ai-commercial,ugc-video}/SKILL.md`, `skills/spec-ad/reference.md`, `skills/README.md`, `docs/APPS.md`, `docs/ARCHITECTURE.md`. Commit `3724bc3`.

## How it was verified

All in the worktree, with `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`.

- `cargo fmt --all -- --check`: clean. `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test -p craftcrew --test long_jobs` (real time, fake apps with `FAKE_JOB_MS=75000` and a 60 s reply deadline): 4 passed. A 75 s FilmCraft export through `app_execute` (sent once, with `wait: false` although the caller wrote `true`; the whole file; at least 20 progress events with rising percentages before the result) and through `transfer`; a 75 s EffectCraft render through `app_execute` and through `transfer` (in Dangerous mode, because a render asks in Standard); a job started with `wait: false`, `app_wait` with a short timeout (an error that names `jobs.cancel`), cancelled through the hub (an error); a render stopped from a second hub client while it is followed (an error).
- `cargo test -p craftcrew-craft`: all pass (control: 19, with the scaled tests of a followed export, a cancelled and a failed job, `wait`, a render with its stop and failure, a bounce past the reply deadline; adapters: 2).
- `cargo test -p craftcrew-proto` (44), `-p craftcrew-testkit` (35, and 19 in `fake_craft` with `exports_renders_and_bounces_take_their_time`), `-p craftcrew-core` (158 and 6, with `app_wait_follows_a_job_or_a_file_and_changes_nothing`, `no_built_in_skill_sends_wait_true`, `hub_settings`), `-p craftcrew-daemon` (34 and 8): all pass.
- `cargo test -p craftcrew` (every CLI test file): exit 0, 204 tests passed.
- `cargo test -p craftcrew-agents -p craftcrew-ui-egui`: the known flaky `settings_screen::each_agent_s_default_model_and_effort` failed once; `cargo test -p craftcrew-ui-egui` rerun passed (90 tests).
- `cargo xtask layers`: OK. `cargo xtask no-api`: OK.

## Not done

- Nothing was run against the real apps: the shapes of FilmCraft's `jobs.list` and EffectCraft's `renderQueue.list` come from `docs/APPS.md` and the stored command lists, and the fake answers in the shapes the client reads.
- SoundCraft's bounce through `transfer` has no real-time test (the scaled control test covers the client).
- `APP_NOTES` in `core/src/runner.rs` (the video agent writes it) and progress in the window (UI) are out of scope.
- The agent CLIs' own MCP tool deadlines were not checked or changed.

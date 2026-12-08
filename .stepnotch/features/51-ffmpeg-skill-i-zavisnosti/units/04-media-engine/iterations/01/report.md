---
schema_version: 1
iteration: 1
intent: initial
summary: "The hub has media_tools {tool?} and media_run {tool, arguments} for every agent, also for a task without apps: the ffmpeg-skill MCP server runs once per task in the task's folder with a key-free environment, the hub checks every path argument before the server is called, and Policy::media decides by mode (reads and look always; a new file in the task's folders from Standard up; over a file or outside is refused in Standard and Auto until approvals exist; Dangerous is unfenced and audited). A fake-ffmpeg-skill server covers it in tests for fake Claude, Codex and Gemini; the manual check with the real pack passed."
created_at: 2026-12-08T01:50:00Z
criteria_met: [1, 2, 3, 4, 5]
follow_ups:
  - "Progress of a media call is only logged (official::report_progress): AgentEvent::Progress (apps-core, wave 1) is not in this branch. The place in crates/core/src/hub.rs (MediaRun branch) and in crates/daemon/src/official.rs is marked with a comment; after the merge it is one record_event call."
  - "A risky media call in Standard (over an existing file, or an output outside the task's folders) is refused with a message, not asked: Policy::media already answers NeedsApproval, the hub turns it into a refusal because ApprovalAsk needs an app. Unit 05 replaces that branch."
  - "A task without apps (crew coordinator, a talk-only message, the plan of a project in phases) now lists media_tools and media_run. In Read mode only reads and look work. Four expectations outside my area changed: apps/craftcrew/tests/{hub,crew,sessions,phases}.rs."
  - "ServerSpec has a second new field clean_env: bool (the server gets envs and nothing else); every literal needs it (false keeps the old behaviour). StdioClient::start_spec(&ServerSpec) is new."
  - "New HubBackend methods with defaults: task_mode, material, media_tools, media_examples, media_call, audit. HubCall has MediaTools and MediaRun (no app). policy::normalize and policy::resolve are pub(crate). INSTRUCTIONS ends with a sentence about the media tools."
  - "Which argument is a path comes from two tables in craftcrew_core::media (OUTPUT_KEYS, INPUT_KEYS) made from the schemas of ffmpeg-skill 4.40.11: a later pack with a new path argument needs the tables updated. An absolute path in any other argument is treated as read."
  - "Known gap: a side file a tool names after one of its inputs (not after its output) can land next to that input, inside the folders the server may touch (task folders, material, workspace). The server's own fence keeps it inside those; the hub does not see it beforehand."
  - "The fake Gemini agent (testkit fake_agent_run) now reads .agents/mcp_config.json and makes the FAKE_MCP_CALLS hub calls, like the fake Claude and Codex."
  - "A media call is limited to 10 minutes (FFMPEG_SKILL_TIMEOUT 9 minutes); longer work is unit 06 (media_job)."
  - "Windows: mcp, core, daemon and craftcrew pass clippy for x86_64-pc-windows-gnu; nothing was run there. The testkit does not build for Windows (it did not before either)."
---

## What was done

- **Hub tools** (`crates/core/src/media.rs`, new; `crates/core/src/hub.rs`):
  - `media_tools {tool?}`: without `tool`, every tool in one line with its role (`reads`,
    `looks`, `writes`) and `reads_only`; with it, the tool's input schema and examples.
  - `media_run {tool, arguments}`: arguments checked (`media::check`), decided by the policy,
    sent to the server's `tools/call`. A `look` comes back with its PNGs as images (up to 6).
    Every file written is a `FileWritten` event; every call that is not a plain reading (and
    every call in Dangerous) is one audit row `media_run {tool, mode, fenced, role, ok, files}`.
  - Both are listed for a task without apps (`tool_definitions`), placed after `transfer`.
  - The hub resolves every path: a relative path of a listed argument is taken from the task's
    folder and sent absolute; a raw `argv` is refused when fenced; an output outside the task's
    folders or over an existing file (also `overwrite: true`) is `Risky`; an input outside the
    task's folders, the material and the workspace is `Fenced`; a writing tool without `output`
    whose input is not in the task's folders is refused and asks for `output` (the pack would
    write next to the input); a `look` without `output` goes to `<task>/screenshots/NN-look.png`.
- **Policy** (`crates/core/src/policy.rs`): `MediaEffect {Read, Look, Write, Risky, Fenced}` and
  `Policy::media(mode, tool, effect)`. Read: reads and look. Standard: plus a new file in the
  task's folders; risky is `NeedsApproval`, which the hub refuses for now with what to do
  instead. Auto: risky denied. Dangerous: everything, no fence.
- **Engine** (`crates/daemon/src/media.rs`, new; `crates/daemon/src/{hub,runner,lib,deps}.rs`):
  one server per task, started on first use as `<python> -B <pack>/mcp/server.py` in the task's
  (session's) folder, with the agents' key-free environment and nothing else (`clean_env`),
  `PATH` from `deps::media_path`, `FFMPEG_SKILL_ROOTS` (none in Dangerous),
  `FFMPEG_SKILL_TIMEOUT=540`, `FFMPEG_SKILL_MCP_FULL=1`, `PYTHONDONTWRITEBYTECODE=1`, and the
  speech model when the registry has one. Calls go through `official::watched_call` (10 minutes,
  given up on cancel). `media::end` stops it when the task finishes or is cancelled; no server
  is started for a task that has ended. `CRAFTCREW_MEDIA_SERVER` names a stand-in program.
  A missing FFmpeg, Python or pack is a sentence for the agent and one `Error` event per task.
- **MCP client** (`crates/mcp/src/client.rs`): `ServerSpec.clean_env`, `StdioClient::start_spec`.
- **Testkit**: `fake_ffmpeg_skill` module and `fake-ffmpeg-skill` binary (`probe`, `check`,
  `look`, `cut`, `export`; `FAKE_MEDIA_LOG` records each start and call), `fake_ffmpeg_skill_bin()`;
  the fake Gemini agent makes hub calls.
- **Docs**: `docs/ARCHITECTURE.md` new section "Media tools: the media engine" (tools, server,
  environment, path rules, the table of modes, limits) and the Skills paragraph;
  `skills/README.md` (skills carry no scripts; media programs run only through the hub's media
  tools); `skills/NOTICE.md` (ffmpeg-skill by kajisho5, MIT).

Where the brief and the code differ: the brief says "writing inside the session folder is
allowed in Standard". I took "the task's folders" (the working folder, results, assets and
exchange of the task); the rest of the workspace can be read but writing there is risky.
The brief's `FFMPEG_SKILL_ROOTS` list is kept (task folders, material, workspace). The mode of a
task with apps is the strictest of its apps'; of a task without apps, its own.

## Files

- New: `crates/core/src/media.rs`, `crates/daemon/src/media.rs`,
  `crates/testkit/src/fake_ffmpeg_skill.rs`, `crates/testkit/src/bin/fake-ffmpeg-skill.rs`,
  `apps/craftcrew/tests/media_engine.rs`.
- Changed: `crates/core/src/{hub,policy,lib}.rs`, `crates/daemon/src/{hub,runner,lib,deps,official}.rs`,
  `crates/mcp/src/client.rs`, `crates/mcp/tests/long_calls.rs`,
  `crates/testkit/{Cargo.toml,src/lib.rs,src/spawn.rs,src/fake_agent_run.rs}`,
  `apps/craftcrew/tests/{hub,crew,sessions,phases}.rs` (tool lists),
  `docs/ARCHITECTURE.md`, `skills/README.md`, `skills/NOTICE.md`.
- Commit `bbf12b5` on `crew/ffmpeg-deps`.

## How it was verified

All in the worktree, with `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`.

- `cargo fmt --all -- --check`: clean.
- `cargo clippy -p craftcrew-mcp -p craftcrew-core -p craftcrew-recipes -p craftcrew-daemon -p craftcrew-testkit -p craftcrew -p craftcrew-agents --all-targets -- -D warnings`: clean.
  The same for `x86_64-pc-windows-gnu` on mcp, core, daemon and craftcrew: clean (compiled only).
- `cargo test -p craftcrew-core -p craftcrew-mcp -p craftcrew-testkit -p craftcrew-daemon`:
  300 passed, 0 failed (core lib 169, with 12 media and 18 hub tests). `cargo test -p craftcrew-agents`: 122 passed.
- `cargo test -p craftcrew --test media_engine`: 3 passed, 1 ignored (the manual one).
  - `the_same_calls_by_mode_for_every_agent`: fake Claude, Codex and Gemini, each in read,
    standard, auto and dangerous, make the same five calls (list, probe, cut into the task's
    folder, cut outside, look). Allowed: read `[probe, look]`; standard and auto `[probe, cut
    inside, look]`; dangerous all four. A refused call never reaches the server (the stand-in's
    log is counted); the server starts once per task in the task's folder, fenced unless
    dangerous, without the `OPENAI_API_KEY` put in the daemon's environment; its pid is gone
    within 10 s of the task's end; the audit has the expected `media_run` rows.
  - `a_task_without_apps_has_the_media_tools`: `tools/list` is `apps_list, workspace_info,
    media_tools, media_run`; listing starts no server; relative paths are sent absolute; a
    writing tool next to the user's material is refused before the server; `FileWritten`
    events; the look as an image; the server gone after `craftcrew cancel`; a later call is
    refused and starts nothing.
  - `a_missing_dependency_is_a_sentence_for_the_agent_and_a_notice_for_the_user`.
- The whole CLI suite in five parts: 205 passed, 5 failed on the first run: four expectations
  of the hub's tool list (now updated: `hub`, `crew`, `sessions`, `phases`) and the known
  unstable `improve_decline_and_a_failed_phase_in_an_app_lane`. After the update
  `cargo test -p craftcrew --test sessions --test crew --test phases --test hub --test media_engine`:
  7, 10, 14, 4 and 3 passed. After the last small change (no server for an ended task) I ran
  again: fmt, clippy for daemon and craftcrew, the daemon's tests (42 + 8), and the CLI tests
  `media_engine`, `official_mcp`, `official_long_calls`, `hub`, `run`: all passed. The whole CLI
  suite was not run again after that last change.
- `cargo xtask layers`: OK, 14 crates. `cargo xtask no-api`: OK.
- **Manual check with the real pack** (criterion 4): the ignored test
  `real_tool_pack_through_the_hub`, run by hand with the user's copy
  `~/.claude/skills/ffmpeg-skill` (4.40.11, read only: no `__pycache__` before or after),
  `/usr/local/bin/python3` 3.15.2, `/opt/homebrew/opt/ffmpeg-full/bin/ffmpeg` 9.1, a temporary
  `CRAFTCREW_HOME`/`CRAFTCREW_WORKSPACE`, its own daemon, no app, no agent, and a 6 s test clip
  made in the scratchpad. Output (shortened; whole in
  `/private/tmp/claude-501/s/181451958278/scratchpad/ffmpeg-deps/mc/manual-check.txt`):

  ```text
  --- the tools: media_tools {}                     ok in 786 ms, 6851 chars
  {"note":"media_tools {tool} gives a tool's arguments and examples; media_run {tool, arguments} runs it. ...","tools":[{"does":"Audio post: denoise, voice clean-up, EQ, ...
  --- one tool: media_tools {"tool":"look"}         ok in 401 ms, 3502 chars
  --- a reading: media_run probe {"inputs":["clip.mp4"]}   ok in 293 ms
  { "file": ".../workspace/tasks/65bdo1/clip.mp4", "duration": 6.0, "video": {"codec": "h264", "width": 640, "height": 360, "fps": 30.0, ...
  --- a look: media_run look {"input":"clip.mp4","tiles":"2x2"}   ok in 683 ms, 1 image(s)
  .../workspace/tasks/65bdo1/screenshots/01-look.png
  --- a tool that writes: media_run cut {"input":"clip.mp4","start":"1","end":"3","output":"cut.mp4"}   ok in 1278 ms
  { "status": "completed", "wrote": "2.100 s (ASKED 2.000 s: 0.100 s longer), 640x360, 30.0 fps, picture and sound", "output": ".../tasks/65bdo1/cut.mp4", ...
  --- outside the task's folders: media_run cut {... "output":".../outside/cut.mp4"}   ERROR in 2 ms
  This needs the user's approval (media tool `cut`: `output` (.../outside/cut.mp4) is outside this task's folders), and the media tools cannot ask for one yet. It was NOT done. Write a new file in .../tasks/65bdo1 instead, or tell the user what you need.
  --- over a file: media_run cut {... "output":"cut.mp4"}   ERROR in 2 ms
  This needs the user's approval (media tool `cut`: it would write over the existing file .../cut.mp4), and the media tools cannot ask for one yet. It was NOT done. ...
  --- file_written ".../tasks/65bdo1/screenshots/01-look.png"
  --- file_written ".../tasks/65bdo1/cut.mp4"
  --- craftcrew audit
  media_run  65bdo1  {"fenced":true,"files":[".../cut.mp4"],"mode":"standard","ok":true,"role":"writes","tool":"cut"}
  media_run  65bdo1  {"fenced":true,"files":[".../screenshots/01-look.png"],"mode":"standard","ok":true,"role":"looks","tool":"look"}
  ```

  The real server listed all its tools (more than 12; the list is 6851 characters in one line
  per tool, against about 200 KB of raw schemas).

## Not done

- Progress of a call as `AgentEvent::Progress`: the event is not in this branch; progress is
  logged only (follow-up 1).
- Approvals for risky media calls (unit 05) and background jobs (unit 06): out of scope here.
- The manual check ran in Standard only; the other modes are covered by the tests with the
  stand-in server, not with the real pack.
- No UI was changed, so no screenshot was taken.
- Nothing was run on Windows.

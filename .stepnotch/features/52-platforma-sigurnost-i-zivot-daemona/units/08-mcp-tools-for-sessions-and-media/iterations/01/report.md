---
schema_version: 1
iteration: 1
intent: initial
summary: "The MCP server can now show what was made: list_sessions, session_files, get_file (an image made small, a video's poster and data, a text), list_templates, list_skills, narrate, app_screenshot and health; task_status lists files through subfolders, task_result returns the result pictures small, and decide_approval, transfer and run_task got the missing arguments. Commit fdddcf0."
created_at: 2026-12-08T12:00:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "health passes on every part of the doctor report it does not name, so the dependencies (FFmpeg and the like) appear once the daemon's doctor reports them after the ffmpeg-deps merge; this was not run against that code, which is not in this branch yet."
  - "The fake agent's FAKE_WRITE_FILES now reads and writes a file instead of fs::copy (crates/testkit/src/fake_agent_run.rs): on macOS a copy keeps the source's time, so a copied 'generated' file was older than its task and never counted as a result of a session message."
  - "apps/craftcrew now depends on the workspace's image crate (it was used only by craftcrew-ui-egui): the CLI binary grows by the decoders."
---
## What was done

- New tools in `craftcrew mcp`: `list_sessions` (`sessions.list`, latest first), `session_files` (`sessions.results`: per message, grouped by app and version, then by top folder; each file with full path, kind, bytes and role), `get_file`, `list_templates` (`templates.list`, with `search`), `list_skills` (`skills.list`), `narrate` (`tts.say`), `app_screenshot` (`app.screenshot`, made small), `health` (`doctor`: `ok`, `problems` from the settings and the agents, agents, installed apps, and every other part of the report as it is).
- `get_file` reads only inside the workspace (the path is made real first, so a link that points out is refused) and answers by kind: an image as an image block with its longer side at most `max_px` (64 to 2048, default 1024), a JPEG at quality 85 or a PNG when it has transparency, made smaller by a quarter again until it is at most 600 KiB; a video as `media.info` and its `media.poster` frame as such a picture, with `media_error`/`poster_error` when FFmpeg is missing; a sound as `media.info`; a text file of at most 48 KiB with its text; anything else with path, kind and bytes.
- `task_status` lists a task's files as full paths through subfolders (at most 300 and 8 levels; dotfiles, links and the top `screenshots` folder left out). A task of a session works in the session's folder, so its files are the ones its message's results manifest names.
- `task_result` returns the newest four result pictures and the last screenshot, each made small and with a caption naming the file and its real size; `shown` lists them and a hint says when older ones were left out.
- `decide_approval` takes `always_command` (approved with `always_command: true`, as `craftcrew approve --always-command`); `transfer` takes `name`, `agent` and `permission`; `run_task` takes `input`.
- `docs/ARCHITECTURE.md` has a table of every MCP tool with the daemon methods it calls and a paragraph on files and pictures; `docs/GUIDE.md` section 9 lists the new tools. A test fails when a tool is missing from either document.

## Decisions

- Pictures are made small in the CLI's process with the `image` crate, not through FFmpeg in the daemon: it works without FFmpeg installed and the daemon and the hub still never decode a picture.
- `get_file` is limited to the workspace rather than to the material folders too: the tool is for what tasks and sessions made, and the client already has its own file access for the rest.
- No new daemon method and no new proto type were needed: every tool uses methods that exist.
- `health` names no dependency type, so it compiles without ffmpeg-deps and still shows what the daemon's doctor adds.

## Files

- `apps/craftcrew/src/mcp_files.rs` (new), `apps/craftcrew/src/mcp_control.rs`, `apps/craftcrew/src/lib.rs` (module line), `apps/craftcrew/Cargo.toml`, `Cargo.lock`
- `apps/craftcrew/tests/mcp_files.rs` (new)
- `crates/testkit/src/fake_agent_run.rs`
- `docs/ARCHITECTURE.md`, `docs/GUIDE.md`

## How it was verified

- `cargo fmt --all -- --check`: clean.
- `cargo clippy -p craftcrew -p craftcrew-testkit --all-targets -- -D warnings`: clean.
- `cargo test -p craftcrew -p craftcrew-testkit --no-fail-fast`: 58 test binaries, 329 passed, 0 failed.
- `cargo test -p craftcrew --test mcp_files`: 4 passed, run twice. `a_session_s_results_are_listed_and_its_image_comes_small` sends a session message with the fake agent and a fake VectorCraft bundle, the agent writes a 2000 by 1500 PNG of over 4 MB, and `get_file` returns it as a JPEG of at most 600 KiB and at most 1024 px (criterion 1); `a_task_s_files_are_listed_with_their_subfolders` checks `vectorcraft/v1/…` and `assets/…` in `task_status` (criterion 2); `the_documentation_names_every_tool` reads both documents (criterion 3).
- `cargo xtask layers`: OK, 14 crates. `cargo xtask no-api`: OK.

## Not done

- The video branch of `get_file` is checked only for its shape: the test accepts either a poster or `poster_error`, so it does not prove a poster frame is returned on a machine with FFmpeg.
- `health` was not run against a daemon that reports dependencies (not merged into this branch yet).
- `cargo xtask check-windows` and the full `cargo xtask ci` were not run.

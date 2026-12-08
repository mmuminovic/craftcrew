---
schema_version: 1
iteration: 1
intent: initial
summary: "cargo xtask smoke --generate codex|gemini is written and tested with a stand-in CLI, and docs/SMOKE.md says how to run it and which four answers to write down. THE CHECK WAS NOT RUN against a real CLI: the user has to run it once per agent."
created_at: 2026-12-08T01:14:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "FOR THE USER: run `cargo xtask smoke --generate codex` and `cargo xtask smoke --generate gemini` once each (each sends one prompt and asks for one picture on your plan), then write the four answers at the end of the section each run appends to docs/SMOKE.md. Wave 2's generate_image is built on those answers."
  - "If a run shows 'Pictures that appeared: none' while an event names a file, the folder the CLI saved to is one the check does not search ($CODEX_HOME or ~/.codex for Codex, ~/.gemini for agy, plus every absolute path in the events): add it to own_folder in xtask/src/generate.rs."
  - "The agy run uses the adapter's standard flags (--mode accept-edits --sandbox) and writes no workspace settings file, so a refused permission is expected to show there; which rule allows generate_image is then answer 4 and a second run."
  - "AGENTS.md › Commands does not list the new form (shared file, not in this unit's list); one line there would help."
---

## What was done

**Not run.** `cargo xtask smoke --generate codex` and `--generate gemini` were not started, by me or by any test: they send a prompt to the real CLI and spend the user's image allowance. Only `cargo xtask smoke --help` and the refusals (`--generate claude`, `--generate` without a name, an unknown option) were run; none of them starts a CLI.

- `cargo xtask smoke` now reads its arguments (before, anything after `smoke`, also `--help`, started the whole chain): no option is the chain as before, `--help`/`-h` prints the usage and runs nothing, `--generate codex|gemini` (also `--generate=…`, and `agy` for `gemini`) is the new check, anything else is an error.
- `xtask/src/generate.rs`, the check:
  1. finds the CLI and checks its sign-in as for a task (`auth::check`; subscription only). For Codex it asks `codex features list` first: with `image_generation` off or not listed nothing is sent and the message says what to do.
  2. sends one prompt (`generate::PROMPT`: one red circle, with the CLI's own tool, the file stays where the tool saved it, answer with the tool's name, the path and whether anything had to be allowed; "no image tool" otherwise) through `spawn_agent_process` (cleaned environment, Codex forced to the ChatGPT login) with the command CraftCrew's own adapter builds for a standard task, without the hub, in `<temp>/craftcrew-generate-<agent>-<pid>/work`. The prompt goes on stdin.
  3. waits at most 5 minutes; a CLI that does not end is stopped with its whole process group.
  4. keeps `events.jsonl` (stdout), `stderr.txt` and `command.txt` in that folder and looks for picture files newer than the start: in the run's folder, in the CLI's own folder (`$CODEX_HOME` or `~/.codex`; `~/.gemini`) and at every absolute picture path an event names.
  5. appends a section to `docs/SMOKE.md` (home folder written as `~`): CLI path and version, the feature line, the exact command, the variables kept out of the environment, how it ended and after how many seconds, every kind of event with its count (`item.completed/<item type>` for Codex, `step_update/<step type>:<tool>` for agy), the tools agy listed at its start, the events about a picture, the pictures (path, PNG size, bytes, inside or outside the run's folder), the lines about a permission, the agent's answer, and four numbered answers left empty for the user.
- `docs/SMOKE.md` › "How to check an agent's image tool": what the run costs and who starts it, the two commands, what must hold before, what it does and keeps, and how to write each of the four answers (tool offered headless, the event that carries the picture, where the file landed, permission) and what to do when a run stops at the limit.
- `docs/ARCHITECTURE.md` › AI generation: a bullet naming the four unconfirmed facts and this check. The top-level `cargo xtask` usage names the new form.

## Files

- `xtask/src/generate.rs` (new), `xtask/src/main.rs` (`SMOKE_USAGE`, `SmokeArgs`, `smoke_args`, `cmd_smoke`, the usage text, tests)
- `docs/SMOKE.md`, `docs/ARCHITECTURE.md`

## How it was verified

In the worktree, commit `a730009`:

- `cargo xtask smoke --help` prints the usage with `--generate codex|gemini` and exits 0 without starting anything; `--generate claude`, `--generate` and `--dry` each end with an error.
- `cargo fmt --all -- --check`, `cargo clippy -p xtask --all-targets -- -D warnings`: clean. `cargo test -p xtask`: 30 passed. `cargo xtask layers`, `cargo xtask no-api`: OK (no other crate was touched).
- New tests: argument parsing (help anywhere wins, a mistyped option is an error and not the chain); `ci` has no smoke step; the command is the adapter's own with the prompt on stdin and never as an argument; counting events by kind for Codex-shaped and agy-shaped output, the events about a picture, permission lines, a long line cut; new pictures found in the folders and at paths the events name, older ones ignored. On Unix two whole runs of `record` against a stand-in (a shell script named `codex` in a temp folder that reads the prompt, copies a PNG into "its own" folder and prints events): the section's command, events, picture ("outside the run's folder", 1024×1024), permission line and answer; and a stand-in that never ends is stopped at the limit.

The event shapes in those tests are my guess from the CLIs' binaries (`image_generation` item with `saved_path`; `step_update` with `tool_name: generate_image`), not recordings: the check counts whatever kinds really come, so a different shape still gets recorded.

## Not done

- **The real run**, for either agent. Until the user runs it, the four facts stay unconfirmed and `agents.capabilities` keeps `checked: assumed` for agy.
- No option to try a permission rule for agy in the same run, and no cleanup of the temporary folder (it is kept on purpose).
- Not built for Windows here (`cargo xtask check-windows` was not run); the date in the section comes from `/bin/date`, as in the existing smoke, and is empty where that is missing.

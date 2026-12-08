---
schema_version: 1
iteration: 1
intent: initial
summary: "Codex commands, patches and web searches are events; a file an agent writes with its own tool gives FileWritten for all three agents; the tools a permission mode refused are named in one line."
created_at: 2026-12-08T02:04:13Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "None of the new stream shapes comes from a recorded run: Codex command_execution, file_change and web_search follow its exec --json item schema and the field names in the 0.171.0 binary; agy's tool names (write_to_file, TargetFile) and the items of denied_actions follow its binary. Record real runs with cargo xtask record-fixtures (it spends a little of the subscription) and compare."
  - "A file a shell command wrote gives no FileWritten (nothing names it); the session's results still find it by its time, the window's file chips do not."
  - "Codex's image generation is not an event: whether exec --json prints an item for it (the app-server protocol has ImageGenerationItem with saved_path) was not seen."
  - "The window shows the refusal as a red stream line (StreamLine::Error); a quieter look for it would be the ui area's."
---

## What was done

Commit `6d7155c` on `crew/agents`.

- **Codex** (`CodexParser`): `command_execution` gives `ToolCall shell {command}` when it starts and
  `ToolResult` when it ends (`ok` only for `status: "completed"` with exit code 0; the summary is what it
  printed, or "exit code N"); `file_change` gives `ToolCall apply_patch {path, changes}`, `ToolResult` and one
  `FileWritten` for every file added or updated (none for a deleted file or a patch that was not applied);
  `web_search` gives `ToolCall web_search {query}` and `ToolResult`.
- **Claude** (`ClaudeParser`): a finished `Write`, `Edit`, `MultiEdit` or `NotebookEdit` gives `FileWritten`
  with its `file_path` / `notebook_path`.
- **Gemini** (`GeminiParser`): a finished `write_to_file`, `replace_file_content` or
  `multi_replace_file_content` (and the plainer names `write_file`, `create_file`, `edit_file`) gives
  `FileWritten` with its `TargetFile` (or `file_path`, `path`, …).
- **Refused tools**: Claude's `result.permission_denials`, a Codex command with `status: "declined"` and agy's
  `result.denied_actions` give one event before `Usage` and `Done`:
  `Error { "3 tool calls were refused by the permission mode: Bash (2), Write" }`.
- `craftcrew_proto::text::tool_line`: an agent's own tool is one line of at most 120 characters (a shell
  command may be a script), agy's capitalized parameters are read (`TargetFile`, `CommandLine`, …), and a patch
  names its first file and counts the others (`→ apply_patch /w/a.md (+2)`).
- `fake-agent` fills `<cwd>` in a fixture with the folder it runs in, so a fixture names a file of the task's
  folder by its whole path, as the real CLIs do.

Decisions:

- **A refusal is an `AgentEvent::Error`, not a new event variant.** The window and `craftcrew run` already show
  an `Error`, nothing treats it as the run's failure (`Done.ok` stays what the CLI said, as the audit asked), and
  a new variant would have changed the exhaustive matches of three other areas in the middle of wave 2. The
  line names tools and counts only, never a command or a path, so the usage-limit detector that reads every
  `Error` cannot take a file name for a limit.
- **A command that ends with a code other than 0 is `ok: false`**, also when Codex calls it `completed`: the
  stream shows it as a red line with what it printed, as it does for Claude's `Bash`.
- **Names for Codex's work**: `shell`, `apply_patch`, `web_search` (`codex::SHELL_TOOL`, `PATCH_TOOL`,
  `SEARCH_TOOL`).
- **One fixture per item type** (seven files), as the acceptance list says, instead of one long stream.

## Files

- `crates/agents/src/adapter.rs`: `refused_event`, `written_file`.
- `crates/agents/src/codex.rs`, `claude.rs`, `gemini.rs`: the parsers, `WRITE_TOOLS`, the module docs.
- `crates/agents/tests/codex.rs`, `claude.rs`, `gemini.rs`: tests on the new fixtures.
- `crates/proto/src/text.rs`: `tool_line` for an agent's own tools.
- `crates/testkit/fixtures/codex/{command,file-change,web-search}.jsonl`,
  `claude/{write-file,denied}.jsonl`, `gemini/{write-file,denied}.jsonl`, `fixtures/README.md`.
- `crates/testkit/src/fake_agent_run.rs` (`<cwd>`), `crates/testkit/tests/agent_fixtures.rs` (the new names,
  `denied_actions`, the Codex item kinds), `crates/testkit/tests/fake_agent.rs`.
- `apps/craftcrew/tests/outside_the_hub.rs` (new).
- `docs/ARCHITECTURE.md`: a table "What an agent does outside the hub" after `AgentEvent`.

## How it was verified

- `cargo fmt --all -- --check`: clean. `cargo clippy -p <crate> --all-targets -- -D warnings` for
  `craftcrew-agents`, `craftcrew-proto`, `craftcrew-testkit`, `craftcrew`: clean.
- `cargo test -p craftcrew-agents` (100 unit tests and 8 test files), `-p craftcrew-proto` (57),
  `-p craftcrew-testkit`, `-p craftcrew-core`, `-p craftcrew-daemon`, `-p craftcrew-ui-egui`: all pass.
  `cargo test -p craftcrew`: all 46 test files pass (run in two parts, in the foreground).
- `cargo xtask layers`: "OK: 14 crates, no layer violations." `cargo xtask no-api`: "OK: 516 packages and 409
  code files, no API dependencies."
- Criterion 1: seven new fixtures; `agent_fixtures` checks each is JSONL, that the Codex item kinds are
  covered, that Claude's lines use only fields the recorded output has and Gemini's only documented ones.
- Criterion 2: `outside_the_hub::a_file_the_agent_wrote_is_one_of_the_sessions_files`, for Claude, Codex and
  Gemini: the message's events (`sessions.get`) hold `FileWritten` with the whole path in the session folder
  for both files, the files exist, the call is a line of the stream, and `sessions.results` lists them.
- Criterion 3: `outside_the_hub::a_run_with_refused_tools_shows_them`, for the three agents: the `Error` is
  among the message's events, the task is `done`, and `craftcrew run` prints
  "error: 3 tool calls were refused by the permission mode: Bash (2), Write" and ends with 0. For Codex it also
  prints "→ shell /bin/zsh -lc 'ls assets'" and "✗ shell: cat: missing.txt: No such file or directory".

## Not done

- No real run was recorded (it would send a prompt), so the item shapes are not confirmed against the
  installed CLIs: see the first follow-up.
- The window was not opened: the session's file chips read `FileWritten` already
  (`sessions_screen.rs` `result_files`); the test covers the data they read, not the picture.

# Test fixtures

Tests never run the real `claude` / `codex` / `agy` and never use the subscription. `fake-agent`
runs in their place (`crates/testkit/src/fake_agent.rs`, `fake_agent_run.rs`).

## Versions

| CLI | version | recorded |
|---|---|---|
| Claude Code | 2.1.296 | 2026-10-12, `cargo xtask record-fixtures` |
| Codex | codex-cli 0.162.1 | 2026-10-12, `cargo xtask record-fixtures` |
| Gemini (`agy`, Antigravity CLI) | — | a run is not recorded: `gemini/` is written from the docs (below); `models/agy-*.txt` are from agy 1.4.3 |
| Gemini (`agy`, Antigravity CLI) | agy 1.5.25 | 2026-12-08, by hand: only `gemini/signed-out` and `models/agy-usage.json`; the rest of `gemini/` is written from the docs (below) |

When a CLI updates, run `cargo xtask record-fixtures` again (it uses a little of the subscription
and is not part of `ci`). Then run `cargo test -p craftcrew-testkit --test agent_fixtures`: if the
new output lacks a field a hand-written fixture uses, the test says so.

## Folders

`<cwd>` in a fixture is the folder the run happens in: `fake-agent` fills it in when it prints
the fixture, so a fixture can name a file of the task's folder by its whole path, as the real
CLIs do.

- `real/` — the real output for the prompt "Reply only: OK", in a temporary folder, read-only,
  without MCP servers:
  - `claude -p --output-format stream-json --verbose --permission-mode plan --strict-mcp-config --mcp-config '{"mcpServers":{}}'`
  - `codex exec --json --sandbox read-only --skip-git-repo-check -`

  The home folder is replaced with `~`, and the temporary folder with `<cwd>`. In Claude's
  `system/init` the user's lists (`slash_commands`, `skills`, `plugins`, `capabilities`) are
  emptied. The exact commands and exit codes are in `real/versions.txt`.
- `claude/` — `--output-format stream-json`:
  - `success` — `system/init`, `assistant` (text), `rate_limit_event`, `result/success`;
  - `big-context` — `success` whose last request read 241,002 tokens (`context_tokens`), for a
    session's fresh start (`sessions.fresh_after_tokens`);
  - `mcp-tools` — `assistant` with `tool_use` `mcp__craftcrew__app_execute` and `app_screenshot`,
    `user` with `tool_result`, `result/success` (`num_turns` 3);
  - `max-turns` — `tool_result` with `is_error`, `result/error_max_turns` (no `result`, with
    `errors: ["Reached maximum number of turns (2)"]`, as in 2.1.296);
  - `write-file` — `tool_use` `Write` and `Edit` with their `tool_result`s, and a `Write` that
    failed (`is_error`): the agent's own file tools, by hand after Claude Code's tool schema;
  - `denied` — three refused tools (`tool_result` with `is_error` and "Claude requested
    permissions to use Bash, but you haven't granted it yet.") and `result/success` with
    `permission_denials: [{tool_name, tool_use_id, tool_input}]` (the real output has the field,
    empty; its items are written by hand);
  - `limit` — `rate_limit_event` with `status: "rejected"`, a synthetic `assistant` message and
    `result/success` with `is_error: true`, `api_error_status: 429` and the text
    "You've hit your session limit · resets 5pm (Europe/Belgrade)".
- `codex/` — `exec --json`:
  - `success` — the same as the real output: `thread.started`, `turn.started`, `item.completed`
    (`agent_message`), `turn.completed` (`usage`);
  - `mcp-tools` — `reasoning`, `item.started` / `item.completed` for `mcp_tool_call` (`server`,
    `tool`, `arguments`, `result {content, structured_content}`, `error`, `status`), `agent_message`;
  - `error` — a failed `mcp_tool_call` (`status: "failed"`, `error.message`), `error`, `turn.failed`;
  - `command` — `command_execution` items (`command`, `aggregated_output`, `exit_code`, `status`
    `in_progress` / `completed` / `failed` / `declined`): one that worked, one that failed, one
    that was refused;
  - `file-change` — `file_change` items (`changes: [{path, kind: add|update|delete}]`, `status`),
    one applied and one `failed`;
  - `web-search` — a `web_search` item (`query`, `action`), empty when it starts.
    These three are **written by hand** after Codex's `exec --json` item schema and the field
    names in the codex-cli 0.171.0 binary; no real run with them was recorded;
  - `limit` — `error` and `turn.failed` with "You've hit your usage limit. … try again at Oct 14th,
    2026 3:05 PM.".
- `gemini/` — `agy --output-format stream-json` (Antigravity CLI). **Assembled from the
  documentation, not recorded**: `agy` was not installed when they were written, so every line
  follows the event schema of the official headless page
  (`https://antigravity.google/docs/cli/headless/`): `init` (`conversation_id`, `init {cwd, tools,
  permission_mode, model}`), `step_update` (`step_index`, `state` `ACTIVE`/`DONE`, `step_type`
  `user_input`/`agent_response`/`tool`/`checkpoint`, `text_delta`, `tool_name`, `tool_info {name,
  parameters, output, error {type, message}}`, `usage`), `result` (`status`, `response`, `error`,
  `duration_seconds`, `num_turns`, `usage {input_tokens, output_tokens, thinking_tokens,
  cache_read_tokens, total_tokens}`). The docs do not say how `agy` names an MCP tool; these use
  `mcp_craftcrew_<tool>`. `agent_fixtures` checks that no line uses a field the docs do not list.
  - `ok` — `init`, `user_input`, an `agent_response` in two `text_delta`s, `result` `SUCCESS`;
  - `mcp-tools` — `tool` steps for `app_execute` (`ACTIVE` twice, then `DONE`) and
    `app_screenshot` (only `DONE`), an `agent_response`, a `checkpoint`, `result` (`num_turns` 3);
  - `error` — a failed tool step (`tool_info.error`) and `result` `ERROR` ("model gemini-9 is not
    available");
  - `limit` — `result` `ERROR` with "You have exhausted your quota on this model. Your quota will
    reset after 2h30m." — the docs give no quota wording, so it follows the Gemini CLI's.
  - `write-file` — `tool` steps of `write_to_file` and `replace_file_content` (`TargetFile`), one
    failed: the tool and parameter names are the ones in the agy 1.5.25 binary, not from a run;
  - `denied` — `result` with `denied_actions` (named in agy 1.5's changelog: "report them as
    `denied_actions` in the JSON output"); the items `{tool_name, args, reason}` follow the
    binary's `DeniedAction` type, not a real run.
  `agy` has been installed since (the `models/` files below are from agy 1.4.3), but what a run
  prints is still not recorded: `cargo xtask record-fixtures` does not do it yet. When it does,
  compare.
  - `signed-out` — **recorded** (agy 1.5.25, an empty home folder, an empty prompt): the one line a
    run without a sign-in prints on stdout after waiting a minute for one, `result` `ERROR` with
    "authentication failed or timed out" and `finished_reason`. On stderr it printed
    "Authentication required. Please visit the URL to log in: …", "Waiting for authentication
    (timeout 60s)...", "Error: authentication timed out." and exited with 1; `fake-agent` prints
    the same (the address cut down) without waiting.
  Record the real output of a signed-in run too (`cargo xtask record-fixtures` does not do it yet)
  and compare.
- `models/` — what each CLI says it offers (`craftcrew_agents::models`), answered by `fake-agent`:
  - `codex-debug-models.json` — `codex debug models` of codex-cli 0.163.0 on 2026-10-21, cut down:
    five models (two `visibility: "hide"`), only the fields CraftCrew reads plus a few, and
    `gpt-5.6-luna` moved before `gpt-6-sol` so the `priority` sort is tested;
  - `claude-help.txt` — the lines of `claude --help` (2.1.305) around `--effort` and `--model`, as
    wrapped by the CLI;
  - `agy-models.txt` — `agy models` of agy 1.4.3 (stdout; "Fetching available models..." is on
    stderr);
  - `agy-help.txt` — some lines of `agy --help` of agy 1.4.3, among them `--effort`, and the
    subcommands as agy 1.5.25 lists them, among them `usage` (the real one prints on stderr);
  - `agy-usage.json` — `agy usage --json` of a signed-in agy 1.5.25 (stdout, exit 0), the sign-in
    question (`craftcrew_agents::auth`). Signed out it prints nothing there, "Error: Please sign in
    to view account usage. Launch the CLI without arguments to sign in." on stderr, and exits
    with 1.
- `limits/` — texts of limit messages (`craftcrew_agents::limits`); `gemini-*` are made up the same
  way as `gemini/limit`.
- `craft/`, `releases/` — fake ArtCraft apps and releases.
- `tts/elevenlabs/` — what the ElevenLabs API answers, for `FakeElevenLabs`
  (`src/fake_tts.rs`): `voices-page1.json` / `voices-page2.json` (`/v2/voices`, two pages joined by
  `next_page_token`), `models.json` (`/v1/models`, one model that does not speak text),
  `subscription.json` (`/v1/user/subscription`) and `with-timestamps.json` (24 samples of PCM and
  the per-character `alignment` of "Hi there."). Hand-written from the API reference; tests never
  call the real service.
- `tts/edge/` — for `FakeEdge` (`src/fake_tts.rs`, a plain `ws://` server with `tungstenite`):
  `voices.json` (the Edge TTS voice list: `bs-BA-VesnaNeural`, `en-US-AriaNeural`,
  `en-US-GuyNeural`, `hr-HR-GabrijelaNeural`, `sr-RS-SophieNeural` and one entry without a
  `ShortName`) and `hello.mp3` (600 made-up bytes with an MP3 look; tests only compare bytes).
- `media/` — small real media files for tests of media work (`src/media.rs`: `media_fixture`,
  `MediaKind`), 33 KB together: `image.png`, `image.jpg`, `image.webp` (one 96×64 picture),
  `tone.wav` (0.5 s of 440 Hz, mono, 16 kHz, 16-bit) and `clip.mp4` (1 s, five 96×64 frames in
  H.264 with the tone in AAC). `media/probe/<file>.json` is what `ffprobe -v error -print_format
  json -show_format -show_streams <file>` says about each, with `format.filename` replaced by
  `@FILE@` and the fields that describe ffprobe rather than the file removed (`disposition`,
  `tags`, `time_base`, `start_time`, `profile`, `level`, colour and aspect fields, `probe_score`).
  The stand-ins `fake_ffmpeg` and `fake_ffprobe` (`src/bundle.rs`) answer with these files, so no
  test runs a real ffmpeg. Made once, on 2026-12-08, with ffmpeg 9.1; to make them again:

  ```sh
  B="-map_metadata -1 -fflags +bitexact"
  ffmpeg -f lavfi -i testsrc2=size=96x64:rate=1 -frames:v 1 $B image.png
  ffmpeg -i image.png -q:v 4 $B image.jpg
  ffmpeg -i image.png -c:v libwebp -quality 80 $B image.webp
  ffmpeg -f lavfi -i "sine=frequency=440:sample_rate=16000:duration=0.5" -ac 1 -c:a pcm_s16le $B tone.wav
  ffmpeg -f lavfi -i testsrc2=size=96x64:rate=5 -f lavfi -i "sine=frequency=440:sample_rate=16000" \
    -t 1 -c:v libx264 -preset veryslow -crf 30 -pix_fmt yuv420p -c:a aac -b:a 24k \
    -movflags +faststart -flags:v +bitexact -flags:a +bitexact $B clip.mp4
  ```

  Another ffmpeg version gives other bytes; `src/media.rs` has a test that the constants there
  (size, frames, lengths) still match `probe/`.

The shapes the "OK" prompt does not show (`tool_use`/`tool_result`, `error_max_turns`, limit, Codex
`mcp_tool_call`/`reasoning`/`turn.failed`/`error`) are taken from the code of the CLIs themselves,
same version: the schema of the `result` message in `claude` 2.1.296 and the field names of the
`exec --json` events in `codex` 0.162.1. For every kind of line that also exists in `real/`, the
`agent_fixtures` test checks that the hand-written fixture uses no fields the real output lacks.

## `fake-agent`

It is called as `claude`, `codex` or `agy` (a symlink from `fake_bin_dir()`; `agy` is the agent
`gemini` in the variables below); as `fake-agent`, `FAKE_AGENT_AS` picks which. `agy --version`
says `agy 1.2.4`; `agy -p …` or `agy --input-format stream-json …` runs a task (default fixture
`gemini/ok.jsonl`), and without a sign-in exits 1 with "Error: authentication required" on stderr.

| variable | meaning |
|---|---|
| `FAKE_AUTH`, `FAKE_AUTH_CLAUDE`, `FAKE_AUTH_CODEX`, `FAKE_AUTH_GEMINI`, `FAKE_AGENT_STATE`, `FAKE_AUTH_FILE` | `subscription` \| `api` \| `none` for `auth status` / `login status`; for `agy`, `none` makes a run fail with "authentication required". `FAKE_AGENT_STATE` and the file take `agent=<state>` lines (`gemini=none`; in the variable split by commas) |
| `FAKE_FIXTURE` | the JSONL that `-p` / `exec` prints (default `<agent>/success.jsonl`) |
| `FAKE_FIXTURE_DIR` | a folder of `01.jsonl`, `02.jsonl`, …: each run prints the next one no run took (`.taken-NN`), e.g. a coordinator's plan, its steps, its answer; none left: exit 2 |
| `FAKE_DELAY_MS` | a pause before each line |
| `FAKE_WAIT_FILE` | the run prints nothing until this file exists (it looks every 10 ms, for 120 s at most, then exit 3); `{run}` in the path is the two-digit number of the `FAKE_FIXTURE_DIR` fixture the run took (`00` without one), so a test holds and releases each run by itself instead of racing a delay |
| `FAKE_WRITE_FILES` | `{"<path>": "<source>"}`: files the run "generates" before it answers. A path is taken from the folder the run started in (the task's folder) unless it is absolute; folders are made; `{run}` as above. A source is a file of `fixtures/media/` (`image.png`, `clip.mp4`, …), an absolute path to copy, or `text:<content>`. A file that cannot be written: exit 4 |
| `FAKE_EXIT` | the exit code (default 0) |
| `FAKE_STDERR` | text on stderr at the end |
| `FAKE_ARGS_OUT` | appends a JSON line `{agent, argv, cwd, stdin, images, tool_env, api_vars: {NAME: present}}` (`tool_env`: the values of `MCP_TOOL_TIMEOUT`, `CLAUDE_CODE_MCP_TOOL_IDLE_TIMEOUT` and `MCP_TIMEOUT` it was started with); `images` are the pictures it was handed with the prompt: Codex's `--image` files as `{path, media_type, bytes}`, the image blocks of Claude's stream-json message as `{media_type, bytes, label}` (the text block before each), nothing for `agy`, which takes none |
| `FAKE_MCP_CALLS` | `[{"tool", "arguments", "server"?}]`: starts the MCP server from `--mcp-config` (Claude) or `-c mcp_servers.<name>.command/args/env` (Codex), sends `initialize` and `tools/call`, then prints the matching `tool_use`/`tool_result` or `mcp_tool_call` events |
| `FAKE_AGENT_LOG` | every call: `{agent, args, api_vars}` |
| `FAKE_AGENT_VERSION` | the version for `--version` |
| `FAKE_MODELS`, `FAKE_MODELS_CODEX`, … | a file whose text replaces the answer of `codex debug models` / `claude --help` / `agy models` (`fixtures/models/`); `fail`: exit 1 |

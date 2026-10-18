# Test fixtures

Tests never run the real `claude` / `codex` and never use the subscription. `fake-agent` runs in
their place (`crates/testkit/src/fake_agent.rs`, `fake_agent_run.rs`).

## Versions

| CLI | version | recorded |
|---|---|---|
| Claude Code | 2.1.296 | 2026-10-12, `cargo xtask record-fixtures` |
| Codex | codex-cli 0.162.1 | 2026-10-12, `cargo xtask record-fixtures` |

When a CLI updates, run `cargo xtask record-fixtures` again (it uses a little of the subscription
and is not part of `ci`). Then run `cargo test -p craftcrew-testkit --test agent_fixtures`: if the
new output lacks a field a hand-written fixture uses, the test says so.

## Folders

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
  - `limit` — `rate_limit_event` with `status: "rejected"`, a synthetic `assistant` message and
    `result/success` with `is_error: true`, `api_error_status: 429` and the text
    "You've hit your session limit · resets 5pm (Europe/Belgrade)".
- `codex/` — `exec --json`:
  - `success` — the same as the real output: `thread.started`, `turn.started`, `item.completed`
    (`agent_message`), `turn.completed` (`usage`);
  - `mcp-tools` — `reasoning`, `item.started` / `item.completed` for `mcp_tool_call` (`server`,
    `tool`, `arguments`, `result {content, structured_content}`, `error`, `status`), `agent_message`;
  - `error` — a failed `mcp_tool_call` (`status: "failed"`, `error.message`), `error`, `turn.failed`;
  - `limit` — `error` and `turn.failed` with "You've hit your usage limit. … try again at Oct 14th,
    2026 3:05 PM.".
- `limits/` — texts of limit messages (`craftcrew_agents::limits`).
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

The shapes the "OK" prompt does not show (`tool_use`/`tool_result`, `error_max_turns`, limit, Codex
`mcp_tool_call`/`reasoning`/`turn.failed`/`error`) are taken from the code of the CLIs themselves,
same version: the schema of the `result` message in `claude` 2.1.296 and the field names of the
`exec --json` events in `codex` 0.162.1. For every kind of line that also exists in `real/`, the
`agent_fixtures` test checks that the hand-written fixture uses no fields the real output lacks.

## `fake-agent`

It is called as `claude` or `codex` (a symlink from `fake_bin_dir()`); as `fake-agent`,
`FAKE_AGENT_AS` picks which.

| variable | meaning |
|---|---|
| `FAKE_AUTH`, `FAKE_AUTH_CLAUDE`, `FAKE_AUTH_CODEX`, `FAKE_AUTH_FILE` | `subscription` \| `api` \| `none` for `auth status` / `login status` |
| `FAKE_FIXTURE` | the JSONL that `-p` / `exec` prints (default `<agent>/success.jsonl`) |
| `FAKE_FIXTURE_DIR` | a folder of `01.jsonl`, `02.jsonl`, …: each run prints the next one no run took (`.taken-NN`), e.g. a coordinator's plan, its steps, its answer; none left: exit 2 |
| `FAKE_DELAY_MS` | a pause before each line |
| `FAKE_EXIT` | the exit code (default 0) |
| `FAKE_STDERR` | text on stderr at the end |
| `FAKE_ARGS_OUT` | appends a JSON line `{agent, argv, cwd, stdin, api_vars: {NAME: present}}` |
| `FAKE_MCP_CALLS` | `[{"tool", "arguments", "server"?}]`: starts the MCP server from `--mcp-config` (Claude) or `-c mcp_servers.<name>.command/args/env` (Codex), sends `initialize` and `tools/call`, then prints the matching `tool_use`/`tool_result` or `mcp_tool_call` events |
| `FAKE_AGENT_LOG` | every call: `{agent, args, api_vars}` |
| `FAKE_AGENT_VERSION` | the version for `--version` |

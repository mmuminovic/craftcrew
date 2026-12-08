---
schema_version: 1
iteration: 1
intent: initial
summary: Claude and Codex adapters match the installed CLIs; the Gemini (agy) adapter is unproven and its sign-in check is wrong; material folders are writable by Claude in standard mode; cancel does not escalate on Windows.
created_at: 2026-12-07T23:50:58Z
criteria_met: [1, 2, 3, 4, 5]
follow_ups:
  - Record real `agy` output (needs the user's consent, it spends the subscription) and settle how agy gets the hub and its permission rules
  - Confirm on Windows that cancel and the max_turns stop end the process tree
  - Confirm on a real run that Claude's acceptEdits writes into an `--add-dir` folder without a prompt
  - Check `codex debug models` and `agy models` on the installed versions (not run in this audit)
---

# Audit: agent adapters (Claude, Codex, Antigravity)

Installed on this machine: Claude Code 2.1.339, codex-cli 0.171.0, agy 1.5.25 (it was 1.4.4 when the audit
started, see "Side effects of this audit"). Help texts are kept in
`/private/tmp/claude-501/s/181451958278/scratchpad/agents/` (`claude-help.txt`, `codex-exec-help.txt`,
`codex-exec-resume-help.txt`, `agy-help.err` = 1.4.4, `agy-help2.err` = 1.5.25).

## Summary

The Claude and Codex adapters are in good shape: every flag they send is still accepted by the installed
CLIs, the four permission modes map to the CLIs' own flags, dangerous mode is the CLIs' real dangerous flag
with nothing hidden, and the prompt never reaches the command line. The Gemini adapter is a different story:
it was written from the docs, has never run against the real `agy`, and its fixtures are assembled by hand.
Its sign-in check is wrong on this very machine: `agy` is signed out, and CraftCrew would report it as signed
in. A signed-out run then waits 60 s in an interactive OAuth flow and ends with an error CraftCrew does not
recognize. Claude in standard mode can edit the user's material folders without a prompt, although the docs
promise they are read-only. On Windows, cancel and the `max_turns` stop never reach the forced kill. For the
goal of this round (image and video work), the adapters lack three things: images as input, visibility of
what an agent does outside the hub (shell commands, files it writes), and any report of denied tools.
Versions drift quickly (`agy` updates itself on any invocation) and nothing in CraftCrew notices.

## What works well

- One spawn path (`crates/agents/src/spawn.rs:155`): no shell, `env_clear`, own process group, Codex always
  gets `forced_login_method="chatgpt"` (`spawn.rs:215-230`).
- Prompt on stdin for all three (`adapter.rs:204-212` tests it); instructions as a file for Claude, at the
  start of the prompt for Codex and agy, and only for a new session.
- The permission table is one function with a full table test (`permissions.rs:145-196`), and
  `tests/permissions.rs`, `tests/claude.rs:240`, `tests/codex.rs:228` check the installed Claude and Codex
  with empty stdin, which spends nothing.
- The runner is robust: bytes read with `from_utf8_lossy`, a line over 16 MiB is skipped
  (`run.rs:315-328`), stderr tail is bounded, a run without a result becomes `Error` + `Done{ok:false}`
  (`run.rs:394-417`), a broken or unknown line yields no event and no panic.
- Model catalogs come from the CLIs, are cached per CLI version for a day, and a failing CLI gives built-in
  efforts and an `error`, never a panic (`models.rs:296-334`, `daemon/agent_models.rs:48-68`). The help parser
  reads the installed help correctly (simulated: `--model` gives fable, opus, sonnet; `--effort` gives
  low…max for both `claude` and `agy`).
- Limit texts are data (`limits.rs:53-75`) with fixtures per wording. The real agy wording
  "You have exhausted your quota on this model." is in the installed binary and matches a pattern.

## Flags per adapter against the installed CLIs

### Claude Code 2.1.339

| Flag CraftCrew sends | Where | State in 2.1.339 |
|---|---|---|
| `-p --output-format stream-json --verbose` | `claude.rs:64` | OK, in `--help` |
| `--resume <id>` | `claude.rs:70` | OK |
| `--mcp-config <file>`, `--strict-mcp-config` | `claude.rs:74,93` | OK |
| `--append-system-prompt-file <file>` | `claude.rs:77` | Hidden from `--help`, still in the binary (`grep -a` finds it) |
| `--max-turns <n>` | `claude.rs:84` | Hidden from `--help`, still in the binary (`--max-turns <`) |
| `--add-dir <dir>` (exchange, material) | `claude.rs:79-82` | OK; makes the folder a working directory, see AGT-04 |
| `--model`, `--effort` | `claude.rs:86-91` | OK; efforts `low, medium, high, xhigh, max` |
| `--setting-sources project,local` | `claude.rs:96` | OK |
| read: `--permission-mode plan --allowedTools Skill WebSearch WebFetch` | `permissions.rs:107` | OK |
| standard: `--permission-mode acceptEdits --permission-prompts none --disallowedTools Bash --allowedTools …` | `permissions.rs:111` | OK; `--permission-prompts` offers `host`, `none` |
| auto: `--permission-mode auto` | `permissions.rs:108` | OK |
| dangerous: `--dangerously-skip-permissions` | `permissions.rs:109` | OK, complete |

New and useful, not used: `--json-schema` (structured final answer), `--input-format stream-json` (content
blocks, so images as input), `--include-partial-messages` (live text), `--forward-subagent-text`,
`--fallback-model`, `--restricted` and `--tools` (a stricter standard mode by removing tools instead of
denying them), `--no-session-persistence`, `--session-id`. `--permission-mode` now also offers `manual`,
`dontAsk`, `bypassPermissions`. Nothing CraftCrew sends is renamed or removed.

### Codex 0.171.0

| Flag CraftCrew sends | Where | State in 0.171.0 |
|---|---|---|
| `-c forced_login_method="chatgpt"` | `spawn.rs:31` | Key still in the binary |
| `exec --json --skip-git-repo-check -C <dir> --add-dir <dir>` | `codex.rs:73-83` | OK in `exec --help` |
| `exec resume <id> --json --skip-git-repo-check` | `codex.rs:76-78` | OK; `resume` still has no `-C`, `--add-dir`, `--sandbox`, `--approve-for-me`, as the code assumes |
| read / standard: `--sandbox read-only\|workspace-write` | `permissions.rs:80` | OK |
| auto: `--approve-for-me` | `permissions.rs:79` | OK |
| dangerous: `--dangerously-bypass-approvals-and-sandbox` | `permissions.rs:69` | OK on `exec` and `exec resume`, complete |
| resume: `-c sandbox_mode=…`, `-c approvals_reviewer="auto_review"` | `permissions.rs:70-76` | Keys still in the binary |
| `-c web_search="live"` | `codex.rs:88` | Key in the binary; `--search` exists only on the top-level command |
| `-c mcp_servers.craftcrew.{command,args,env_vars}` | `codex.rs:89-95` | Keys in the binary |
| `-m <model>`, `-c model_reasoning_effort=…` | `codex.rs:96-101` | OK |
| `--output-schema <file>` | `codex.rs:102` | OK, but the daemon never sets it |

New and useful, not used: `-i, --image <FILE>...` on `exec` and `exec resume` (images with the prompt),
`--ignore-user-config` ("auth still uses CODEX_HOME": makes `isolate_mcp` possible), `--ignore-rules`,
`--ephemeral`, `-o`, `--strict-config`, `--trust`. The binary also knows item types the parser drops
(`command_execution`, `file_change`, `web_search`, `todo_list`, `image_generation`).

### Antigravity `agy` 1.5.25

| Flag CraftCrew sends | Where | State in 1.5.25 |
|---|---|---|
| `--input-format stream-json --output-format stream-json` | `gemini.rs:90` | OK in `--help` |
| `--print-timeout 24h` | `gemini.rs:90` | OK; default is `0s` = wait (the comment at `gemini.rs:18` says 5 m) |
| `--conversation <id>` | `gemini.rs:96` | OK; `--resume` and `-r` are new aliases. An unknown id now exits non-zero |
| `--model`, `--effort` | `gemini.rs:98-105` | OK; `(low\|medium\|high\|xhigh\|max)` |
| `--add-dir <dir>` | `gemini.rs:106-109` | OK |
| read: `--mode plan --sandbox` | `permissions.rs:96` | In `--help`; never run |
| standard: `--mode accept-edits --sandbox` | `permissions.rs:97` | In `--help`; never run |
| auto: `--mode auto` | `permissions.rs:98` | In `--help`; the binary has "Print mode: --mode %s is unavailable (terminal sandbox unavailable), continuing in the default mode" |
| dangerous: `--dangerously-skip-permissions` | `permissions.rs:99` | Accepted (probe below); deny rules still apply, see AGT-05 |
| files `.agents/mcp_config.json`, `.agents/settings.json` | `gemini.rs:64,69` | Not confirmed, see AGT-03 |

New and useful, not used: `--settings` ("Settings for this session only, never saved: a JSON object of
settings.json keys, inline or as a file path"), `--json-schema`, `agy usage --json` (account quota without a
conversation), `agy conversations`, `--disable-slash-commands`, `--log-file`, result fields
`finished_reason` and `denied_actions`, an `AGY_ERROR: {...}` line on stderr with exit code 3.

## Findings

| ID | Severity | Type | Where | What is wrong | Suggested fix | Size |
|---|---|---|---|---|---|---|
| AGT-01 | high | bug | `agents/src/auth.rs:281-293`, `:324-335` | The Gemini sign-in check says "subscription" whenever `~/.gemini/antigravity-cli/` exists. On this machine the folder exists, `settings.json` holds only `trustedWorkspaces`, and agy's own log says `error getting token source: You are not logged into Antigravity.` (`~/.gemini/antigravity-cli/log/cli-20261208_004224.log`). A probe in an empty temporary home shows one signed-out run creates the folder. So `assert_subscription(Gemini)` passes for a signed-out CLI. | Ask the CLI: `agy usage --json` (new in 1.5) through `auth::ask`; unknown answer gives `Unknown`, never `Subscription`. Keep the settings check for the API key. | M |
| AGT-02 | high | bug | `agents/src/gemini.rs:317-319`, `auth.rs:76-78`, `run.rs:404-413` | A signed-out run is not recognized. Real output of agy 1.5.25: stdout `{"event":"result","result":{"status":"ERROR","error":"authentication failed or timed out",…,"finished_reason":"error"}}`, stderr `Authentication required. Please visit the URL to log in: …`, exit 1, after 60 s in an interactive OAuth flow (log: `Print mode: triggering interactive OAuth`, `auth timed out`). `is_gemini_auth_error` looks only for "authentication required" in the result's `error`, and stderr is read only when no `Done` came. The user sees "authentication failed or timed out" instead of the sign-in guidance. | Match "authentication failed" too, and check stderr for "authentication required" also when a failed result came. With AGT-01 fixed the run does not start at all. | S |
| AGT-03 | high | gap | `agents/src/gemini.rs:10-12,61-69`, `testkit/fixtures/README.md` (gemini: "Assembled from the documentation, not recorded") | The Gemini adapter has never run on the real CLI. Unconfirmed: the stream schema beyond `result`, the name of an MCP tool (`mcp_craftcrew_*` is a guess; `proto/src/text.rs:11` hides only `mcp__craftcrew__`), and whether `<task>/.agents/mcp_config.json` and `.agents/settings.json` are read. The docs embedded in the installed binary name only `~/.gemini/config/mcp_config.json` and plugin configs for MCP, and tie workspace customizations to folder trust (`trustedWorkspaces` here lists one folder, not `~/CraftCrew`). | Record real fixtures, move the permission rules to `--settings`, and decide how the hub is delivered (trusted workspace or the `--settings` `mcpServers` key). | L |
| AGT-04 | high | security | `agents/src/claude.rs:79-82`, `permissions.rs:111`, claim at `adapter.rs:21-22` and `claude.rs:359` | Material folders go to Claude with `--add-dir` together with `--permission-mode acceptEdits`. Claude Code's docs (code.claude.com/docs/en/permission-modes): "auto-approval applies only to paths inside your working directory or `additionalDirectories`". So in standard mode Claude may edit the user's originals without a prompt; the `Edit(//<ws>/**)` allow rule does not narrow that. Codex is safe (no `--add-dir`), agy gets deny rules, Claude gets nothing. Not run (see Not verified). | Add `--disallowedTools Edit(//<dir>/**) Write(//<dir>/**)` for each `read_dirs` entry in read, standard and auto; test the arguments. | S |
| AGT-05 | medium | bug | `agents/src/gemini.rs:138-146` (`let _ = mode;`), `daemon/src/runner.rs:588` | Dangerous mode is not complete for Gemini: the `deny write_file(<material>)` rules are written in every mode, and agy's changelog says under `--dangerously-skip-permissions` "your explicit deny rules still apply". Claude and Codex have no such limit in dangerous mode. | No deny rules when the mode is dangerous. | S |
| AGT-06 | high (Windows) | bug | `agents/src/spawn.rs:131-135`, `run.rs:185-200` | On Windows `group_exists` always returns `false`, so `stop_group` returns right after the first soft `taskkill /T` and never sends `/F`; a failed soft `taskkill` is also read as "the group is gone" (`run.rs:190`). Cancel and the `max_turns` stop of Codex and Gemini (`run.rs:342-346`) depend on it. From the code only; not run on Windows. | On Windows wait on the child with a grace period and then send `/F /T`; make `group_exists` real (`tasklist /FI "PID eq …"`). | S |
| AGT-07 | medium | gap | `agents/src/codex.rs:145-183`; `core/src/hub.rs:488` is the only `FileWritten` source | Only `mcp_tool_call` items become events for Codex. Shell commands, file changes, web searches and image generation are counted as steps but shown nowhere. No adapter emits `FileWritten` for a file the agent writes itself (Claude `Write`/`Edit`, Codex `file_change`, agy `write_file`), so the session's file list (`ui-egui/src/sessions_screen.rs:1314`) misses them. | Map those items to `ToolCall`/`ToolResult` and `FileWritten`. | M |
| AGT-08 | medium | ux | `agents/src/claude.rs:259-289`, `gemini.rs:300-325` | Denied tools are silent. Claude's `result.permission_denials` and agy's `denied_actions` are never read (the only mention in the repo is the fake's empty list, `testkit/src/fake_agent_run.rs:266`). With `--permission-prompts none` a run that was refused its tools ends `Done{ok:true}`. | Emit an `Error` (or a new event) naming the refused tools; keep `ok` as the CLI says. | S |
| AGT-09 | medium | gap | `agents/src/adapter.rs:16-17,44-45`; `output_schema` is never set outside tests | A prompt is text only: no images as input, though Codex has `-i/--image` and Claude and agy take content through `stream-json` input. `output_schema` reaches only Codex and the daemon never sets it; Claude and agy now have `--json-schema`. `extra_dirs` is never set by the daemon either. | Add `images: Vec<PathBuf>` to `AgentRunOptions` and pass it per CLI; wire `output_schema` for all three or remove it. | M |
| AGT-10 | medium | debt | `agents/src/permissions.rs:35`, `codex.rs:14-36`, `testkit/src/fake_agent.rs:39-41` | Version drift is not detected. Code and docs quote Claude 2.1.296/2.1.325, Codex 0.162.1/0.163.0, agy 1.4.3; installed are 2.1.339, 0.171.0, 1.5.25. `fake-agent` accepts any arguments, the real-CLI tests are skipped without the CLI, and none covers agy's full command line. `agy` updates itself on any invocation (log: `auto_updater.go:334] Spawned background update process`). | A `doctor` check (and xtask) that runs the empty-stdin probe for each CLI and warns when the version is outside the tested range. | M |
| AGT-11 | medium | gap | `agents/src/codex.rs:24-27`, `gemini.rs:75-79`, `ui-egui/src/settings_screen.rs:1054-1068` | `isolate_mcp` and `isolate_skills` work only for Claude, but Settings says "Only CraftCrew's hub (without your MCP servers)". Here `~/.codex/config.toml` has 4 `[mcp_servers.*]` tables and `~/.gemini/config/mcp_config.json` exists; both load in every Codex and Gemini task. | Codex: `--ignore-user-config` (0.171) or `-c mcp_servers.<name>.enabled=false` per user server. Gemini: say so in Settings until agy has a switch. | M |
| AGT-12 | medium | bug | `agents/src/limits.rs:71-74,36`, `run.rs:388-389` | Gemini limit patterns are single common words ("rate limit", "usage limit", "quota" + "exceeded") matched over the last 200 stderr lines of any failed run; a false match pauses every Gemini task for 30 minutes. The real CLI prints a structured `AGY_ERROR: {...}` line with a canonical status. | Parse `AGY_ERROR` first; keep only the specific wordings as fallback. | S |
| AGT-13 | low | security | `agents/src/env.rs:62-72`, test at `env.rs:167` | The denylist compares names exactly; Windows variable names are case-insensitive, so `anthropic_api_key` is kept. Names in the installed binaries that no pattern matches: `CLAUDE_CODE_API_BASE_URL`, `CLAUDE_CODE_API_KEY_FILE_DESCRIPTOR`, `ANTHROPIC_UNIX_SOCKET`, `ANTHROPIC_CUSTOM_HEADERS`, `ANTHROPIC_IDENTITY_TOKEN_FILE`, `CODEX_REFRESH_TOKEN_URL_OVERRIDE`, `OPENAI_IDENTITY_TOKEN_FILE`, `ANTIGRAVITY_PROJECT_ID`. Their effect on billing is not verified; the pre-run sign-in check is a backstop for Claude and Codex, not for agy. | Compare in uppercase; add the names; a test that lists them. | S |
| AGT-14 | low | debt | `agents/src/models.rs:165-188` | The help parser takes a wrapped description line that starts with `-` for an option: 17 false options in Claude 2.1.339's help (the first `--resume` is one). Harmless for `--model` and `--effort` today. | Accept an option line only at the options' own indent. | S |
| AGT-15 | low | debt | `agents/src/install.rs:107`, `:29-30` | An installer that times out has only its wrapper killed (`child.kill()`, no process group), so `curl \| bash` may go on. The PATH block marker says "agent CLIs on PATH", which blocks reuse for other tools. | Own process group and group kill; a neutral marker. | S |
| AGT-16 | low | docs | `agents/src/gemini.rs:11,18`, `testkit/src/fake_agent_run.rs:18-19,153-158`, `agents/tests/claude.rs:229` | Stale text: two different defaults for `--print-timeout`; the fake says the runner does not write agy's MCP file (it does, `runner.rs:588`) and so cannot make hub calls as `agy`; a test is still named `the_mcp_config_names_ork_mcp`; the fake prints `agy 1.2.4` where the real CLI prints a bare `1.5.25`. | Fix with AGT-03. | S |
| AGT-17 | low | ux | `agents/src/claude.rs:154-157`, test at `:419` | `rate_limit_event` warnings (`allowed_warning`) are dropped, so nothing says a limit is near; text arrives per message, not live (`--include-partial-messages` unused). | Optional: a "limit near" event; partial text. | M |

## Gaps toward the goal

- **Images as input (image and video editing).** An agent can only be told a path. Codex (`-i`), Claude and
  agy (stream-json input) can receive the picture with the prompt (AGT-09).
- **Media tools need a shell or a hub tool.** Standard mode gives Claude no `Bash` (`permissions.rs:18-22`),
  while Codex runs shell commands inside its sandbox and agy inside its own. An ffmpeg step therefore works
  differently per agent, and for Claude only in auto or dangerous mode. This must be decided with the media
  area: either hub tools for ffmpeg, or an allow rule such as `Bash(ffmpeg *)`.
- **Results outside the hub are invisible.** Files and commands of the agent itself do not reach the
  session (AGT-07), so a video rendered by a shell command would not show up as a result.
- **Antigravity is not usable yet.** Sign-in check, hub delivery and event schema are all unconfirmed
  (AGT-01 to AGT-03). Its own image generation (changelog: a built-in `image-generator` subagent that "saves
  the images to the conversation's artifacts") and Codex's `image_generation` items are not read by any
  parser; that belongs to the AI-creation audit, the adapter work is to surface the files.
- **Long media runs.** Nothing warns that a limit is near (AGT-17) and a false Gemini limit pauses the agent
  (AGT-12).

## Reuse for installing dependencies (ffmpeg and others)

Reusable as is from `crates/agents/src/install.rs`: `run_installer` (program, args, env, log file, timeout;
`:87-119`), `tail` (`:122`), `shell_path` / `parse_shell_path` / `path_has` (`:174-215`),
`ensure_on_shell_path` with `with_path_block` (`:149-232`) and `ensure_on_windows_path` (`:250-262`). From
`crates/daemon/src/agent_install.rs`: the flow "already found: do nothing; else run, write an audit row, keep
the log, look again, fix PATH" (`:28-64`) and `open_terminal` per platform (`:88-122`). What must change for
reuse: the agent-specific pieces (`installer_url`, `installer_command`, `auth::locate`, the block marker
text, the `agent_install` audit action) need a small "tool" description (name, how to find it, how to install
per platform). ffmpeg has no single maker's script, so it needs per-platform commands (Homebrew, winget,
apt/dnf) or a download, plus the group kill from AGT-15. Rule 4 holds here too: the install asks first.

## fake-agent fidelity

Faithful: sign-in answers and exit codes for Claude and Codex, `--version`, the model questions, where each
CLI prints (agy help on stderr), real MCP calls for Claude and Codex with Codex's reduced environment.
Not faithful: it accepts any arguments (a removed flag passes), applies no permission mode or sandbox, never
refuses a tool, has no image content in any fixture (`grep '"image"'` finds none), no Codex items other than
`mcp_tool_call`, `reasoning`, `agent_message`, no failed resume, no MCP calls as `agy`, and old versions
(2.1.0, 0.162.0, 1.2.4).

## Proposed tasks

1. **Gemini sign-in check that asks the CLI** (AGT-01, AGT-02). Why: CraftCrew reports a signed-out agy as
   signed in, then the task hangs 60 s. What: check through `agy usage --json`, recognize both real error
   texts, never start a run when signed out. Files: `crates/agents/src/auth.rs`, `gemini.rs`, `run.rs`,
   `crates/testkit/src/fake_agent.rs`, `crates/agents/tests/auth.rs`, `tests/gemini.rs`. Acceptance: a home
   with the folder but no sign-in gives `NotLoggedIn`; the recorded signed-out output gives
   `GEMINI_NOT_LOGGED_IN`; the fake answers `agy usage`. Size M. Depends on: nothing. Parallel with 2, 3, 4.
2. **Material folders read-only for Claude** (AGT-04) **and dangerous complete for Gemini** (AGT-05). What:
   deny rules for `read_dirs` in Claude's read, standard and auto modes; no deny rules for agy in dangerous
   mode. Files: `crates/agents/src/claude.rs`, `permissions.rs`, `gemini.rs`, `crates/daemon/src/runner.rs`,
   `docs/ARCHITECTURE.md` (Material folders). Acceptance: argument tests for both; the table test still
   passes; docs say what each agent gets. Size S. Parallel with all.
3. **Cancel that ends the process tree on Windows** (AGT-06). Files: `crates/agents/src/spawn.rs`, `run.rs`.
   Acceptance: `cargo xtask check-windows` passes; a unit test of the escalation order with an injected
   "signal" function proves the forced kill is reached when the soft one fails or the process stays. Size S.
   Parallel with all.
4. **Show what the agent does outside the hub** (AGT-07, AGT-08). What: Codex `command_execution`,
   `file_change`, `web_search` become events; file-writing tools of all three give `FileWritten`; denied
   tools are reported. Files: `crates/agents/src/codex.rs`, `claude.rs`, `gemini.rs`,
   `crates/testkit/fixtures/{claude,codex,gemini}/`, `crates/agents/tests/*.rs`, `crates/proto/src/text.rs`.
   Acceptance: new fixtures per item type; a file written by the agent appears in the session's files;
   a run with denials shows them. Size M. Parallel with 1 to 3; touches the same parsers as 5.
5. **Images with the prompt** (AGT-09). What: `AgentRunOptions.images`; Codex `-i`, Claude and agy through
   stream-json input; IPC and CLI option to attach. Files: `crates/agents/src/adapter.rs`, the three
   adapters, `crates/daemon/src/runner.rs`, `crates/proto`. Acceptance: argument and stdin tests per agent;
   the fake logs the images it got. Size M. Depends on: a decision from the image-editing area on where
   attachments come from. After 4 (same files).
6. **Real Gemini: fixtures, `--settings`, hub delivery** (AGT-03, AGT-12, AGT-16). What: record real `agy`
   streams (success, hub tool call, denied tool, limit), read `AGY_ERROR`, `finished_reason`,
   `denied_actions`, pass permission rules with `--settings`, confirm how the hub is loaded, let the fake
   make hub calls as `agy`. Files: `crates/agents/src/gemini.rs`, `limits.rs`, `xtask/src/record.rs`,
   `crates/testkit/src/fake_agent_run.rs`, `crates/testkit/fixtures/gemini/`. Acceptance: fixtures marked
   as recorded with their version; a Gemini task reaches a hub tool in `cargo xtask smoke`. Size L. Depends
   on: task 1, and the user signing in to agy and agreeing to spend a little of the subscription.
7. **CLI drift check** (AGT-10, AGT-14). What: `doctor` lists each CLI's version against the tested range
   and runs the empty-stdin probe; add the agy probe test; fix the help parser. Files:
   `crates/daemon/src/doctor.rs`, `crates/agents/src/models.rs`, `crates/agents/tests/gemini.rs`, `xtask`.
   Acceptance: a fake with a version outside the range gives a warning; the agy probe test exists and is
   skipped without `agy`. Note: the probe must not start agy's OAuth flow (run it only when signed in).
   Size M. Parallel with all.
8. **Isolation that is true for Codex and honest for Gemini** (AGT-11). Files: `crates/agents/src/codex.rs`,
   `crates/ui-egui/src/settings_screen.rs`, `docs/ARCHITECTURE.md`. Acceptance: with `isolate_mcp` a Codex
   command carries `--ignore-user-config` (or per-server disables) and still signs in; Settings names what
   holds per agent. Size M. Parallel with all.
9. **Environment denylist hardening** (AGT-13). Files: `crates/agents/src/env.rs`. Acceptance: names compare
   case-insensitively; the listed names are removed; tests updated. Size S. Parallel with all.
10. **Generic tool installer from the agent installer** (AGT-15, reuse section). Files:
    `crates/agents/src/install.rs` (split the generic part out), `crates/daemon/src/agent_install.rs`.
    Acceptance: agent installs behave as before; a second tool can be described without copying code; a
    timed-out installer leaves no child. Size M. Depends on: the dependencies area choosing where it lives.

## Not verified

- **Any real agent run.** No prompt was sent, so stream formats of Claude 2.1.339 and Codex 0.171.0 were not
  compared with the fixtures (recorded on 2.1.296 and 0.162.1).
- **AGT-04 at runtime.** The docs state the acceptEdits scope; I did not watch Claude write into an
  `--add-dir` folder.
- **AGT-06 on Windows.** Read from the code; nothing ran on Windows.
- **Read mode for Claude and the hub.** `mcp__craftcrew` is in `--allowedTools` only in standard mode
  (`permissions.rs:107-108`). Whether plan and auto mode let hub tools through in 2.1.339 was not run; the
  smoke has a read-only step (`xtask/src/smoke.rs:301`) that I did not execute.
- **`codex debug models` and `agy models`** on the installed versions: not run (only help and version were
  allowed). The log line "Auth mode is unspecified, skipping fetchAvailableModels and returning empty
  response" suggests `agy models` is empty when signed out.
- **agy flags `--mode … --sandbox` in a run.** My probe passed them as one word (a shell mistake), so only
  `--dangerously-skip-permissions` was really parsed; the others are confirmed by `--help` only.
- **Whether agy reads `.agents/mcp_config.json` and `.agents/settings.json`** in an untrusted task folder,
  and how it names MCP tools.
- **Codex with a user `model_provider`** in `~/.codex/config.toml`: whether `forced_login_method="chatgpt"`
  stops a third-party provider with its own key.
- **Billing effect of the variables in AGT-13**: names found in the binaries, meaning not checked.
- **Claude's `--add-dir` for material in auto mode**: left to the classifier, not checked.

## Side effects of this audit

- `agy` updated itself from 1.4.4 to 1.5.25 at 00:42 local time, when `agy --version` and `agy --help` were
  called (its log shows a background update process started by that invocation). `tests/permissions.rs` in
  the baseline CI calls the real `agy --help` too. I did not ask for the update and could not prevent it.
- One probe, `agy --input-format stream-json --output-format stream-json --print-timeout 24h --add-dir <tmp>
  --dangerously-skip-permissions` with empty stdin and `HOME` set to a temporary folder, started agy's
  interactive OAuth flow for 60 s. It may have opened a Google sign-in page in the browser. No prompt was
  sent and nothing was signed in. I ran no further agy probes after seeing this.
- I read file names in `~/.gemini/`, the `trustedWorkspaces` key of agy's `settings.json`, and agy's own log
  lines about sign-in and updates. Nothing there was changed by me.
- Nothing in the repo was changed except this report and the unit's status.

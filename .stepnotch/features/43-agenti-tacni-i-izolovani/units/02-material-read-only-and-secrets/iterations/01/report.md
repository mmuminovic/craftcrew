---
schema_version: 1
iteration: 1
intent: initial
summary: "Claude gets deny rules for the material (Edit/Write) and for CraftCrew's tokens and config (Read/Edit/Write) in read, standard and auto; Gemini gets the same in its workspace settings; no agent gets a deny rule in dangerous mode; the environment denylist ignores case and knows eight more names."
created_at: 2026-12-08T13:30:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Codex can still read ~/.craftcrew/tokens in read/standard/auto: its sandbox has no path rule in the flags CraftCrew sends. codex-cli 0.171 has permission profiles with `filesystem.deny_read` (seen in the binary); they are a different permission system from `--sandbox` and need a design of their own (`codex sandbox macos` could verify one without a prompt)."
  - "Whether Claude Code validates a path rule with parentheses or other special characters in a folder name was not tested; the workspace allow rules had the same form before."
  - "That agy loads permission rules from a workspace's `.agents/settings.json` is still unconfirmed (AGT-03): the new read_file/write_file rules for the secrets ride on the same assumption as the existing material rule."
  - "In auto mode Claude may run shell commands its classifier allows; path rules do not cover a shell (documented)."
---
## What was done
1. **Material read-only for Claude (AGT-04).** `permission_args` now takes what a run protects (`Protected { read_only, secret_dirs, secret_files }` inside `PermissionArgsOpts`, built with `PermissionArgsOpts::of(opts, is_resume)`). In read, standard and auto Claude gets `--disallowedTools … Edit(//<dir>/**) Write(//<dir>/**)` for every material folder (standard: after `Bash`). `--allowedTools` stays last. A material folder that holds the agent's own folder or the exchange folder gets no rule (`write_denied`, with a log warning): a deny cannot be narrowed by an allow, so the rule would refuse the task's own files.
2. **Tokens and config out of reach (PLT-05).** New `AgentRunOptions::secret_dirs` / `secret_files`; the daemon runner sets them to `~/.craftcrew/tokens` and `~/.craftcrew/config.toml` (each also as its real path when a link leads to it). Claude: `Read`, `Edit`, `Write` rules for `//…/tokens/**` and `//…/config.toml` in every mode but dangerous. Gemini: `read_file(<path>)` and `write_file(<path>)` under `deny` in `.agents/settings.json` (both rule forms are in agy's embedded docs). Codex: nothing (no path rule in its flags; documented, see follow-ups).
3. **Dangerous is complete (AGT-05).** `workspace_settings_for` no longer ignores the mode: in dangerous it writes no `deny` at all; Claude and Codex get only their own dangerous flag.
4. **`env.rs` (AGT-13).** Names are compared in upper case (`anthropic_api_key` is removed too); new list `OTHER_VARS`: `CLAUDE_CODE_API_BASE_URL`, `CLAUDE_CODE_API_KEY_FILE_DESCRIPTOR`, `ANTHROPIC_UNIX_SOCKET`, `ANTHROPIC_CUSTOM_HEADERS`, `ANTHROPIC_IDENTITY_TOKEN_FILE`, `CODEX_REFRESH_TOKEN_URL_OVERRIDE`, `OPENAI_IDENTITY_TOKEN_FILE`, `ANTIGRAVITY_PROJECT_ID`. `doctor` warns about them as well (it uses `is_billing`).
5. **Docs.** `docs/ARCHITECTURE.md`: hard rule 2 (the new names, case), Permission modes (the mode table shows `<deny>`; a new table says what each agent gets for the material and the secrets, per mode, including that Codex can read the tokens and that dangerous has no rule), Material folders.

Changed public API of `craftcrew-agents` (other areas): `PermissionArgsOpts` has two new fields (`cwd`, `protected`) and constructors `new` / `of`; `gemini::workspace_settings_for(mode, dir, &Protected)` and `gemini::write_workspace_files(dir, craftcrew, task_id, mode, &Protected)` take a `Protected` instead of a slice of folders; `AgentRunOptions` has `secret_dirs` and `secret_files` (empty by default).

## Files
- crates/agents/src/permissions.rs, adapter.rs, claude.rs, codex.rs (one line), gemini.rs, env.rs
- crates/agents/tests/claude.rs, tests/permissions.rs
- crates/daemon/src/runner.rs
- apps/craftcrew/tests/folders.rs, apps/craftcrew/tests/gemini.rs (end-to-end expectations; outside the listed files)
- docs/ARCHITECTURE.md

## How it was verified
- `cargo fmt --all -- --check`: clean. `cargo clippy -p craftcrew-agents -p craftcrew-daemon -p craftcrew --all-targets -- -D warnings`: clean.
- `cargo test -p craftcrew-agents -p craftcrew-daemon`: all pass (agents lib 85; daemon 29 + 8). New tests: `claude_may_not_edit_the_material_nor_reach_the_secrets`, `each_rule_on_its_own` (the three rules separately), `material_around_the_agents_own_folder_gets_no_rule`, `dangerous_has_no_deny_rule_for_any_agent` (all three agents, new and resumed), `material_is_read_but_never_written_and_the_secrets_neither`, `dangerous_has_no_deny_rule` (Gemini settings and file), `names_are_compared_without_regard_to_case`, `other_endpoints_and_credentials_are_removed`; `the_whole_table` passes unchanged.
- Real Claude Code 2.1.339, no prompt sent: `the_installed_claude_accepts_every_flag` now builds the command with material, tokens and config for each of the four modes and runs it with empty stdin; every mode stops at "Input must be provided" with no "unknown option".
- `cargo test -p craftcrew --test skills --test folders --test gemini --test permissions --test both --test doctor`: all pass. End to end through the daemon and the fake CLIs: a Claude task with `--folder` has the material, tokens and config rules in `--disallowedTools`, a continuation keeps them, and `--dangerously-skip-permissions` has the `--add-dir` and no rule; a Gemini task's `.agents/settings.json` has the five kinds of deny rule, and none in dangerous.
- `cargo xtask layers`: OK. `cargo xtask no-api`: OK.

## Not done
- No real agent run: that a deny rule actually stops an edit in the real Claude Code (and in agy) is taken from their documentation, not observed. Only the option parser of the installed `claude` was exercised.
- Codex gets no rule for the tokens (see follow-ups); the docs say so plainly.
- The full `cargo xtask ci` and the whole `craftcrew` test suite were not run, only the tests named above.

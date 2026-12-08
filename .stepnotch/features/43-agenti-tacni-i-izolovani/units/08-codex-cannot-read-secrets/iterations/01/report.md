---
schema_version: 1
iteration: 1
intent: initial
summary: "Codex can no longer read or write CraftCrew's tokens and config.toml: outside the dangerous mode every Codex run (new, resumed, and the one that makes a picture) gets a permission profile that denies both paths, seen to hold on the installed Codex 0.171.0 without a prompt."
created_at: 2026-12-08T16:00:00Z
criteria_met: [1, 2, 3]
follow_ups:
  - "No real Codex task has run with the profile yet (that needs a prompt): `cargo xtask smoke` should show that a Standard task still writes its files and that the picture run of `generate_image` still makes a picture, since its sandbox argument changed from `--sandbox workspace-write` to the profile."
  - "The ban is Codex's sandbox: it holds for what Codex runs there. Codex's MCP servers run outside it; the only one a task has is the hub."
  - "A managed Codex (a `requirements.toml` with `allowed_permission_profiles`) may refuse a profile named `craftcrew` and fall back to its own, with a warning; not tried."
  - "The material folders get no entry in Codex's profile: Codex may not write outside its own folder, the exchange folder and the temporary folders, so material under `/tmp` or `$TMPDIR` would be writable, as it was before."
---

## What was done

- `craftcrew_agents::permissions::codex_profile_args`: the secrets of `Protected` as a Codex permission profile, `-c permissions.craftcrew={extends=":workspace",filesystem={"<tokens>"="deny","<config.toml>"="deny","<exchange>"="write"}} -c default_permissions="craftcrew"` (`:read-only` and nothing to write in for the Read mode; the folders of `--add-dir` are written into the profile too, since `exec resume` has no `--add-dir`). `"deny"` is neither read nor written, with everything under it, and Codex tells the model the entry cannot be asked away, so the Auto mode's review does not lift it.
- A profile does not count beside `--sandbox` (Codex then takes its older sandbox settings and drops the profile silently), so a Read or Standard run with secrets gets `-c sandbox_mode="…"` in place of the flag, the form a resumed run always had. `--approve-for-me` stays for a new Auto run: in Codex's source it is three `-c` settings, and `default_permissions` among the `-c` settings wins over any `sandbox_mode` that is not the flag, the user's own in `~/.codex/config.toml` included.
- The Dangerous mode gets nothing, as before: only `--dangerously-bypass-approvals-and-sandbox`.
- Without secrets named (callers that protect nothing) Codex's arguments are unchanged.
- The run that makes a picture (`codex::image_command`, the hub's `generate_image`) gets the same ban: `ImageRun` has `secret_dirs` and `secret_files`, the daemon fills them from the same place as a task's (`runner::secrets`).
- A path that is not absolute is left out (Codex stops for one); the daemon now names a secret by its real path too when the path itself is not there yet (`~/.craftcrew/tokens` before the first token), for all three agents.
- Also here, after the manager's note on the merged tools: the agents' deadline for the hub's answers (unit 07's report) now counts the approval wait before the work and never less than the ten minutes of one media call: 70 minutes as installed (`runner::longest_hub_answer`).

Decisions:
- An older Codex: `-c sandbox_mode` stays beside the profile, so a Codex that does not know profiles ignores the two keys and keeps its sandbox. Codex's source for 0.162.1 (the oldest tested) has the same profile keys, the same `"deny"` and the same rule for which setting wins, so the whole tested range takes them; a value Codex does not know inside a profile would stop it ("Error loading config.toml"), which `doctor`'s empty-prompt start with a task's arguments would show.
- The profile is one inline table in one `-c`, because a path has dots and slashes that a dotted key cannot carry.

## Files

- `crates/agents/src/permissions.rs` (`codex_profile_args`, `CODEX_PROFILE`, `PermissionArgsOpts::writable`, the module's notes), `crates/agents/src/codex.rs` (`ImageRun.secret_dirs`, `secret_files`; `image_command`)
- `crates/daemon/src/runner.rs` (`secrets`, `longest_hub_answer`, `with_real_path`), `crates/daemon/src/generate.rs`
- Tests: `crates/agents/src/permissions.rs`, `crates/agents/tests/codex.rs`, `apps/craftcrew/tests/folders.rs`, `generate_image.rs`, `tool_deadlines.rs`, `gemini.rs`
- `docs/ARCHITECTURE.md` (Permission modes: the table's Codex row and a paragraph; the deadline paragraph)
- `crates/testkit/src/fake_agent*.rs`: no change was needed (the fake records its arguments).

## How it was verified

- Acceptance 1: `codex_may_not_reach_the_secrets` and `codexs_profile_at_the_edges` (unit), `the_secrets_are_denied_in_every_mode_but_dangerous` (adapter: Read, Standard, Auto, new and resumed, the picture run; Dangerous none), and through the CLI with the stand-in Codex `codex_is_kept_from_the_tokens_and_the_settings` (Standard, `--read-only`, `--permissions auto`, `continue`, `--dangerously-skip-permissions`) and the picture run in `generate_image.rs`.
- Acceptance 2, on the installed codex-cli 0.171.0, nothing sent to a model (`the_installed_codex_keeps_the_secrets_out_of_reach`, skipped without `codex`):
  - `codex <the built settings> debug prompt-input` lists both paths as `<entry access="deny" escalatable="false">` in all of Read, Standard (new, resumed) and Auto (new, resumed), with the task's folder and the exchange folder as `write` outside the Read mode;
  - `codex <the built settings> sandbox -- sh -c …`: reading the token, reading `config.toml` and listing the tokens fail with "Operation not permitted", a file beside them is read, the task's folder and the exchange folder are written in Standard and not in Read; without the profile the same sandbox reads the token.
  - By hand: `codex exec` with an empty prompt takes the profile beside `--add-dir` and `--approve-for-me`; a profile in a scratch `CODEX_HOME` whose `config.toml` sets `sandbox_mode = "danger-full-access"` still wins; a link's spelling and the real path deny the same file; a missing path does no harm; a relative path stops Codex.
  - Read in Codex's source (tags `rust-v0.162.1` and `rust-v0.171.0`): `resolve_permission_config`, `take_auto_review_config_overrides`, `exec`'s overrides (no sandbox override without the flag; `--add-dir` becomes workspace roots, which `:workspace` writes).
- `doctor`'s check of the installed Codex with a task's arguments (`the_installed_claude_and_codex_take_a_tasks_arguments`) passes with the new arguments in all four modes.
- On the tree with media-studio (a1be08a) merged: `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test` for `craftcrew-agents`, `craftcrew-daemon`, `craftcrew-core`, `craftcrew-proto`, `craftcrew-testkit`, `xtask` (843 passed), `craftcrew-ui-egui` (196 passed), `craftcrew` (all 63 test files, 354 passed); none failed; `cargo xtask layers`; `cargo xtask no-api`.

## Not done

- No run through a real model: whether the ban holds inside a real `codex exec` session is argued from the same settings read by `debug prompt-input` and `sandbox` and from Codex's source, not seen.
- The switch for the user's skills in Antigravity (out of scope).

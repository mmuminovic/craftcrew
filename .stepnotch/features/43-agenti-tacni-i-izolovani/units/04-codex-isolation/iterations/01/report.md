---
schema_version: 1
iteration: 1
intent: initial
summary: >-
  Codex tasks now leave out the user's own skills, plugins and MCP servers (isolate_skills, isolate_mcp),
  on new and resumed runs; doctor says what stays out or is loaded; the Settings text is true for all three agents.
created_at: 2026-12-08T01:04:57Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "With isolate_mcp on and isolate_skills off, the MCP servers a Codex plugin brings (here chrome-devtools, cua_repl) stay: they are not in config.toml, and Codex refuses to start when a server that is not configured is turned off by name. They go only with the plugins (isolate_skills)."
  - "Gemini (agy) still has no switch for the user's own skills or MCP servers; whether agy loads skills from the user's home was not verified."
  - "The runner reads ~/.agents/skills and ~/.codex/config.toml before every Codex run (at most 2000 files, 8 folders deep); a skill the user adds while a run is going is seen by the next run only."
---

## What was done

Commit `209f22b` on `crew/agents`.

- `isolate_skills` (Codex): `-c features.plugins=false` and one
  `-c skills.config=[{path="<SKILL.md>",enabled=false},…]` naming every skill file of the user's. The CLI's own
  skills in `~/.codex/skills/.system` are never listed and stay (`imagegen`), as do the skills in the task's folder.
- `isolate_mcp` (Codex): `-c mcp_servers.<name>.enabled=false` for each server in the user's `config.toml` except
  `craftcrew`, placed before the hub's own `-c mcp_servers.craftcrew.*`.
- Both go with a new and with a resumed run (`exec` and `exec resume`); with a switch off nothing of it is sent.
- The runner builds the lists (`codex::user_extras`, read only) and passes them through
  `AgentRunOptions::codex_user_skills` / `codex_user_mcp_servers`.
- `doctor`: `DoctorReport.codex_user` (new module `craftcrew_proto::isolation`, `#[serde(default)]`): how many
  skills, which plugins and which servers of the user's a Codex task leaves out, or loads when a switch is off
  (a note `·` while isolated, a warning `⚠` once something is loaded).
- Settings: the hover text of both switches says what holds for Claude Code, Codex and Gemini; the skills
  checkbox no longer says "from ~/.claude". The config comments and `docs/GUIDE.md` say the same.

Where this differs from the brief, and why:

- **`-c features.plugins=false` instead of `--disable plugins`.** Both set the same key (the CLI's help says so).
  `--disable <feature the CLI does not know>` stops Codex with "Unknown feature flag", an unknown `-c` key is
  ignored, so an older Codex still runs. Checked on codex-cli 0.171.0: with the key, no plugin skill is listed.
- **Skills under `~/.codex/skills` (without `.system`) are turned off too**, not only `~/.agents/skills`: Codex
  loads both as the user's own (root `r0` in a temp home).
- **Server names with a dot** cannot be a dotted `-c` key; they go in one inline table
  `-c mcp_servers={"a.b"={enabled=false}}`, which is sent first, because an inline table for `mcp_servers` drops
  the dotted settings before it (the hub's included). Verified in a temp home with `codex mcp list`.
- **Only servers that are in `config.toml` are named**: for any other name Codex stops with "invalid transport in
  `mcp_servers.<name>`". Hence the list is read from the same file Codex reads (`$CODEX_HOME` or `~/.codex`).
- "One line in `settings_screen.rs`": two hover texts and one checkbox label changed (text only), because the MCP
  switch had no hover text and its claim was not true for Gemini either.
- `toml` became a dependency of `craftcrew-agents` (it was a dev-dependency; already in the workspace) to read the
  user's `config.toml`.

## Files

- `crates/agents/src/codex.rs`: `HUB_SERVER`, `PLUGINS_OFF`, `SYSTEM_SKILLS_DIR`, `mcp_off_args`, `skills_off`,
  `CodexUserExtras`, `codex_home`, `user_extras`, `skill_files`; `build_command`; module doc; tests.
- `crates/agents/src/adapter.rs`: `AgentRunOptions::codex_user_skills`, `codex_user_mcp_servers`.
- `crates/agents/Cargo.toml`: `toml` as a dependency.
- `crates/agents/tests/codex.rs`: the real-CLI parser probe now carries the isolation settings; new
  `the_installed_codex_lists_only_its_own_and_the_folders_skills`.
- `crates/daemon/src/runner.rs`, `crates/daemon/src/doctor.rs`.
- `crates/proto/src/isolation.rs` (new), `crates/proto/src/lib.rs`, `crates/proto/src/ipc.rs` (`DoctorReport.codex_user`).
- `apps/craftcrew/src/lib.rs` (`describe_doctor`), `apps/craftcrew/tests/codex_isolation.rs` (new).
- `crates/testkit/src/fake_agent_run.rs`: the fake `codex` does not start a server with `enabled=false`.
- `crates/ui-egui/src/settings_screen.rs` (text), `crates/ui-egui/src/state.rs`, `crates/ui-egui/tests/window.rs`
  (the new field in `DoctorReport` literals).
- `crates/core/src/config.rs` (comments of the two settings, also in the written `config.toml`).
- `docs/ARCHITECTURE.md` (the hub paragraph, § Skills: a table of what each agent would load and what is left
  out), `docs/GUIDE.md` (the two rows of the settings table).

## How it was verified

- `cargo fmt --all -- --check`: clean.
- `cargo clippy -p <crate> --all-targets -- -D warnings` for `craftcrew-agents`, `craftcrew-proto`,
  `craftcrew-testkit`, `craftcrew-daemon`, `craftcrew-core`, `craftcrew-ui-egui`, `craftcrew`: clean.
- `cargo test -p` for the same seven crates: all pass (`craftcrew`: 40 test targets, the 37 integration tests among them, run twice, no failure; neither of the two known flaky tests failed).
- `cargo xtask layers`: "OK: 14 crates, no layer violations." `cargo xtask no-api`: "OK: 513 packages and 362
  code files, no API dependencies."
- Criterion 1: `codex::tests::the_users_skills_plugins_and_servers_stay_out` (new and resumed run; both switches,
  each alone, both off: no `enabled=false`, no `features.`, no `skills.`), and end to end with the fake `codex`
  `apps/craftcrew/tests/codex_isolation.rs` (run, continue, settings off, one switch on; `doctor` text).
- Criterion 2, on the installed codex-cli 0.171.0 and the user's real home, read only, nothing sent to the model
  (`cargo test -p craftcrew-agents --test codex the_installed -- --nocapture`; the home folder is shortened to `~`
  here and the temp folder to `<task folder>`):

  ```
  codex debug prompt-input with the isolation settings (19 user skill files and the servers ["node_repl", "rea"] turned off): 65161 bytes, 5 skills listed, 5 of them the CLI's own or the folder's
    ~/.codex/skills/.system/imagegen/SKILL.md
    ~/.codex/skills/.system/openai-docs/SKILL.md
    ~/.codex/skills/.system/skill-creator/SKILL.md
    ~/.codex/skills/.system/skill-installer/SKILL.md
    <task folder>/.agents/skills/craftcrew-probe/SKILL.md
  ```

  Without the settings the same command lists 395 skills (111053 bytes): 365 of the plugin `ecc`, 19 from
  `~/.agents/skills`, 7 of the `openai-*` plugins, 4 system ones.
  `codex -c mcp_servers.node_repl.enabled=false -c mcp_servers.rea.enabled=false -c features.plugins=false mcp list`:
  `node_repl disabled`, `rea disabled`, no other server; without the settings: `chrome-devtools`, `cua_repl`,
  `node_repl`, `rea` enabled.
- Criterion 3: the texts were read against the code of the three adapters (Claude: `--strict-mcp-config`,
  `--setting-sources project,local`; Codex: this unit; Gemini: no switch, as `doctor` already says for its MCP
  servers). `cargo test -p craftcrew-ui-egui` passes.

## Not done

- The Settings screen was not looked at in the running app (no `--demo` run, no screenshot): only text of a hover
  hint and a checkbox label changed; the screen's tests pass.
- `craftcrew doctor` was not run against the user's real home (it would talk to the user's daemon); its Codex
  lines are covered by the sandbox test only.
- Nothing was run on Windows or Linux.

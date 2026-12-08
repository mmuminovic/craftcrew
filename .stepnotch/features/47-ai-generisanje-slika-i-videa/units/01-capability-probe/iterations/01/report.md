---
schema_version: 1
iteration: 1
intent: initial
summary: "The capability probe is in: craftcrew_agents::capabilities reads Codex's image tool from `codex features list`, assumes Antigravity's from install + sign-in and knows Claude has none; it is served as agents.capabilities, `craftcrew agents capabilities [--json]` and a line per agent in doctor. Commit c1dd4ae on crew/ai-generation."
created_at: 2026-12-08T12:00:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "ffmpeg is not listed under `render`: the dependency registry (craftcrew_core::deps, ffmpeg-deps) is not in this branch. After the merge, add it to `crate::render::tools()` from the registry."
  - "Antigravity's `generate_image` is marked `assumed`: only the opt-in smoke of unit 04 (run by the user) can turn that into a fact."
  - "apps/craftcrew/tests/common/mod.rs (Sandbox::env) passes the shell's NVM_DIR on to the daemon, so a test that removes a fake CLI can reach a real one under nvm. Setting NVM_DIR to an empty folder in Sandbox::env would close that for every test; I did not touch the shared file and set it in my own test only."
  - "Settings rows for the capabilities are wave 2 (the window); the data is already in DoctorReport.capabilities."
---

## What was done

- New proto module `craftcrew_proto::capabilities`: `Capability {yes|no|unknown}`, `CapabilitySource {cli|assumed|known}`, `AgentCapabilities {agent, image, video, how, reason, checked, cli_version}`, `RenderTool {name, path, note}`, `Capabilities {agents, render}` with `image_maker()`.
- `craftcrew_agents::capabilities`: a parser of `codex features list` (`<name> <stage…> <true|false>`, stages of several words), `image_feature` (on, off, missing, unreadable; `removed` counts as unreadable), `judge(status, feature)` and `read` / `read_at`. Codex: on + ChatGPT sign-in gives `yes`; off or not listed gives `no` with what to do; a failing command or unrecognizable text gives `unknown`. Antigravity: installed and signed in gives `yes`, `checked: assumed`. Claude: `no`, `checked: known`. `video` is `no` for all three. The question goes through `auth::ask` (cleaned environment, `forced_login_method="chatgpt"`, 20 s).
- Daemon: `agent_models::capabilities(d, agent, refresh)` and `capabilities_of(d, status, refresh)`. The sign-in is asked each time; the feature list is kept in `cache/agents/codex-features.json` for a day and the same CLI version, `refresh` asks again, an unreadable answer is never kept. IPC `agents.capabilities {agent?, refresh?}` registered next to `agents.models`.
- `doctor`: `DoctorReport.capabilities` (`#[serde(default)]`), filled from the sign-ins doctor already checks; the CLI prints a block "What the agents can make" with a line per agent between Agents and Apps.
- CLI: `craftcrew agents capabilities [claude|codex|gemini] [--refresh] [--json]`, with a table for people (agents, "Pictures from code", and one closing sentence saying who makes pictures).
- Render programs: new `crates/daemon/src/render.rs` with the Chromium finder (Chrome, Chromium, Edge, Brave per platform; `CRAFTCREW_BROWSER`, when set, is the only candidate) and `tools()` (chromium, node). Unit 02 builds the renderer on it.
- Testkit: the fake `codex` answers `features list` from a fixture cut from codex-cli 0.171.0; `FAKE_FEATURES` / `FAKE_FEATURES_CODEX` = `off`, `fail` or a file.
- `auth::locate_program(name)` added (the same search as for an agent CLI, for `node`).
- docs/ARCHITECTURE.md: new section "AI generation".

## Files

- crates/proto/src/capabilities.rs (new), crates/proto/src/lib.rs, crates/proto/src/ipc.rs (`DoctorReport.capabilities`)
- crates/agents/src/capabilities.rs (new), crates/agents/src/lib.rs, crates/agents/src/auth.rs (`locate_program`, `locate_program_in`), crates/agents/tests/capabilities.rs (new)
- crates/daemon/src/agent_models.rs, crates/daemon/src/methods.rs, crates/daemon/src/doctor.rs, crates/daemon/src/render.rs (new), crates/daemon/src/lib.rs, crates/daemon/tests/daemon.rs (the method list)
- apps/craftcrew/src/lib.rs, apps/craftcrew/src/agents_cmd.rs, apps/craftcrew/tests/agents_capabilities.rs (new)
- crates/testkit/src/fake_agent.rs, crates/testkit/fixtures/features/codex-features-list.txt (new)
- crates/ui-egui/src/state.rs, crates/ui-egui/tests/window.rs (only the new `capabilities: vec![]` field in three `DoctorReport {…}` test literals)
- docs/ARCHITECTURE.md

## How it was verified

All in the worktree, with `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`:

- `cargo fmt --all -- --check`: clean.
- `cargo clippy -p <crate> --all-targets -- -D warnings` for craftcrew-proto, craftcrew-agents, craftcrew-testkit, craftcrew-daemon, craftcrew, craftcrew-ui-egui: no warnings.
- `cargo test -p craftcrew-proto` (44 passed), `-p craftcrew-agents` (80 unit tests + all test files, including the new `--test capabilities`, 5 passed), `-p craftcrew-testkit`, `-p craftcrew-daemon` (31 + 8), `-p craftcrew` (all 37 test files and the unit tests, including the new `agents_capabilities`, 7 passed), `-p craftcrew-ui-egui`: all passed, no flaky failure this run.
- `cargo xtask layers`: "OK: 14 crates, no layer violations." `cargo xtask no-api`: "OK: 513 packages and 364 code files, no API dependencies."
- Criterion 1: `crates/agents/tests/capabilities.rs` and `apps/craftcrew/tests/agents_capabilities.rs` cover on, off, not listed, missing CLI, signed out, a failing command and unreadable text, with `fake-agent`.
- Criterion 2: `three_agents_with_the_image_tool_on` reads `craftcrew agents capabilities --json` and gets claude, codex, gemini in that order.
- Criterion 3: `doctor_has_a_line_per_agent` (text and `--json`).
- Nothing was asked of a real agent on purpose and no prompt was sent anywhere. One slip, said plainly: the first run of my missing-CLI test removed the fake `codex`, and the sandboxed daemon then found the real one through the shell's `NVM_DIR` and asked it `--version` and `login status` under the test's temporary HOME (it answered "not signed in"; `features list` was not asked, nothing was spent or written to the real `~/.codex`). The test now starts its daemon with an empty `NVM_DIR`.

## Not done

- ffmpeg among the render programs (waits for the dependency registry; see follow-ups).
- No window work: the Settings rows are wave 2 by the brief.
- The real `codex features list` was not run in this round (its format comes from the audit's capture of codex-cli 0.171.0, which the fixture is cut from).

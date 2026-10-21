---
schema_version: 1
iteration: 1
intent: initial
summary: Gemini (agy) tasks run end to end through the daemon runner, CLI, sessions, doctor and the desktop app; workspace MCP config, skills, material and sign-in handled; agy 1.4.3 --help checked
created_at: 2026-10-21T01:45:00+02:00
criteria_met: [1, 2, 3, 4, 5, 6, 7, 8, 9]
follow_ups:
  - "No Gemini task has run through the real agy, only through fake-agent. agy 1.4.3 was installed during this unit, but running a real task was not asked for, so it wasn't done. `cargo xtask smoke` (or one real `craftcrew run … --agent gemini`) should confirm: the prompt via `--input-format stream-json` without `-p`; the stream-json shape; that the run loads `.agents/mcp_config.json` from the task folder; and how MCP tools are named."
  - "Not confirmed that agy reads permission rules from a workspace `.agents/settings.json`. The docs and agy's built-in guide only show `permissions` in `~/.gemini/antigravity-cli/settings.json`. If a real run soft-denies the craftcrew tools, another way to allow `mcp(craftcrew/*)` per task is needed; CraftCrew must never edit the user's own settings. The same file carries the `write_file(<material>)` deny rules."
  - "isolate_mcp can't be honoured for Gemini: agy always loads `~/.gemini/config/mcp_config.json` (confirmed: that is where `agy mcp add` writes, in a throwaway HOME). This is documented in ARCHITECTURE.md and GUIDE.md, and `craftcrew doctor` names those servers (`DoctorReport.gemini_user_mcp_servers`). One untested option: per-server `\"disabled\": true` entries in the workspace mcp_config.json for the user's server names, if workspace entries override global ones."
  - "The Gemini sign-in check stays inferred from `~/.gemini/antigravity-cli/` (agy 1.4.3's `--help` has no status subcommand). On this machine that folder exists and the app shows Gemini signed in."
  - "From the real `agy --help` (1.4.3): `--effort` accepts low|medium|high|xhigh|max, not only low|medium|high as the docs say. Relevant for units 03–05 (model/effort catalog)."
  - "`--print-timeout` is still `24h`; agy 1.4.3 defaults to `0s` (\"waits until the turn completes\"), so the flag could be dropped. It was kept so an older agy with a 5m default can't cut tasks short."
  - "Test runs on this machine had long pauses: freshly built test binaries sometimes took 1–2 minutes to start, even though the tests inside finished in under a second (most likely macOS scanning each new executable). An earlier `craftcrew-agents --test run` run 'hung' that way and passed 3/3 when rerun alone."
  - "The full `cargo xtask ci` was not run here (the stepnotch check runs it). Passing: fmt, clippy -D warnings (workspace, all targets), `cargo xtask check-windows`, and tests for craftcrew-agents (all, including the real `agy --help` flag check), craftcrew-core, craftcrew-daemon, craftcrew-proto, craftcrew-ui-egui (all), and the craftcrew CLI tests gemini, doctor, config, mcp_control, skills, cli, both and sessions."
---

## What was done

**Runner** (`crates/daemon/src/runner.rs`)
- For a Gemini task, `craftcrew_agents::gemini::write_workspace_files` writes these into the working
  folder (the task's, or the session's):
  - `.agents/mcp_config.json` with the hub as its only server:
    `{"mcpServers":{"craftcrew":{"command":"<craftcrew, absolute>","args":["mcp","--task","<id>"]}}}`;
  - `.agents/settings.json` from `workspace_settings_for(mode, material)`: allow
    `mcp(craftcrew/*)`, plus a `write_file(<folder>)` deny rule for each material folder;
  - `.agents/.craftcrew-managed`, listing the files CraftCrew wrote.

  Both files are 0600. If a file of that name exists and CraftCrew didn't write it, it is left as
  it is and the task fails with "… is not CraftCrew's … move it out of the folder".
- Location: agy has no MCP config flag. Its built-in customization guide (strings in the agy 1.4.3
  binary) says workspace customizations, MCP `mcp_config.json` included, are read from `.agents/`
  at the project root, walking up from the current folder, with priority over `~/.gemini/config/`.
- The prompt starts with CraftCrew's instructions in a new conversation, as for Codex. Skills are
  copied to `<folder>/.agents/skills/<name>/` (where agy discovers workspace skills; new
  `skills::install_in` / `index_text_in`, same marker rules). `## Skills` lists the paths of those
  copies.
- The sign-in check (`assert_subscription(Gemini)`) runs first, as for the other agents. When agy
  itself exits with "authentication required", `run::finish` now sets the run's final text to
  `GEMINI_NOT_LOGGED_IN`, so the task fails with "sign in by running `agy` once…" rather than agy's
  raw stderr. Usage-limit events go to the existing `Limited` path.

**Permissions**: `agy --help` of the now-installed agy 1.4.3 confirms every flag the adapter uses
(`--input-format`, `--output-format`, `--print-timeout`, `--conversation`, `--model`, `--add-dir`,
`--mode`, `--sandbox`, `--dangerously-skip-permissions`). `--mode` offers
`accept-edits|auto|plan`, so the Auto mode is now `--mode auto` (it was `accept-edits`).
`tests/permissions.rs` checked every Gemini flag against the real `--help` in this run.

**Material folders**: Gemini keeps `--add-dir`, because agy can't read outside its workspace
otherwise. Since that makes the folder part of the workspace, where `accept-edits` writes without
asking, each material folder gets a deny rule `write_file(<dir>)`. The decision is in
ARCHITECTURE › Material folders.

**Config**: `default_agent` takes `gemini` (template comment `claude | codex | gemini`),
`[concurrency] gemini = 1` with the comment "Gemini (Antigravity CLI) agents" (default changed
from 2 to 1), and `config set` keys.

**CLI**: help and usage say `--agent claude|codex|gemini|both` (run), `claude|codex|gemini`
(session send, transfer), and the continue/doctor/session help mention Gemini. The MCP `run_task`
enum has `gemini`. `--agent both` is still Claude + Codex.

**Doctor**: Gemini line with path, version and sign-in. A missing agy is a warning with
`curl -fsSL https://antigravity.google/cli/install.sh | bash` (`auth::GEMINI_NOT_INSTALLED`),
never an error. A new `DoctorReport.gemini_user_mcp_servers` produces a warning when the user's
own agy config has MCP servers.

**App**: the prompt bar has Claude / Codex / Gemini; Settings › Global › Default agent offers
Gemini; Settings › Subscriptions has the Gemini row with "Most tasks at once"
(`concurrency.gemini`). A missing agy shows as "not installed (optional)", in muted text, with the
install hint, instead of a long red line that ran off the screen. Checked with screenshots through
`--control 7990` (dev app with a temporary CRAFTCREW_HOME, so the running CraftCrew was not
touched): the Sessions prompt bar shows Gemini; Settings shows Gemini signed in (agy 1.4.3,
`~/.local/bin/agy`), its concurrency 1, and the Gemini choice.

**Docs**: in ARCHITECTURE.md I updated the diagram (`agy`), the MCP hub per agent with the
`isolate_mcp` limitation, Sessions (`--conversation`, context tokens / fresh), Skills
(`.agents/skills`), Material folders (`--add-dir` plus deny rules) and the permissions table and
notes (`--mode auto`, unconfirmed settings location). In GUIDE.md I updated the intro, the
requirements (installing and signing in to agy), the top bar, the prompt bar, the permission modes,
sessions, skills, the MCP tool table, the settings table, safety, and troubleshooting.

## Tests
- `apps/craftcrew/tests/gemini.rs` (new, fake agy on the sandbox PATH):
  - a run is done with conversation, final text, usage and events; `.agents/mcp_config.json` and
    settings contents; instructions and `## Skills` with `.agents/skills` paths on stdin, no prompt
    in argv, no Google keys;
  - material: `--add-dir` plus the deny rule;
  - `session send --agent gemini` twice: the second has `--conversation <id>`, in the same folder,
    also seen in FAKE_AGENT_LOG;
  - `default_agent = gemini` and `concurrency.gemini` in config and through `config set`;
  - not signed in fails with the advice, both before the run and on agy's "authentication
    required";
  - doctor's Gemini line, the user-MCP warning, and a missing agy as a warning only.
- Unit tests: `gemini::write_workspace_files` (contents, 0600, replaced next time, a user's file
  never written over), material deny rules, `user_mcp_servers`, `skills::install_in`, and config
  (gemini default agent, concurrency comment).
- UI: `prompt_bar.rs` (Gemini button, a message sent with `agent: gemini`) and
  `settings_screen.rs` (default agent Gemini saved, Gemini concurrency shown).

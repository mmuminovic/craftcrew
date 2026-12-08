---
schema_version: 1
iteration: 1
intent: initial
summary: The agent's tool list carries a ranked few official tools per app (12 tools, 16 KB by default, from the settings); app_tools names all of them and app_tool calls any, through the same permission check.
created_at: 2026-12-08
criteria_met: [1, 2, 3]
follow_ups:
  - "Skills that name official tools directly (`figcraft__create_node`, `soundcraft__bounce_mix`, ...) in ux-review, ui-screens, ui-design-system and music-for-video: a tool outside the listed twelve is now called with `app_tool`. The hub's instructions say so, and I changed only pdf-delivery and skills/README.md; the skills area may want to reword the others."
  - "The ranking is by name (what the tool does, whether it is named for the document): a heuristic. Checked against the stored tool lists of the 16 installed apps (read-only); a per-app list of preferred tools in the catalog would be more exact."
  - "FigCraft and VectorCraft have definitions of 3 to 4 KB each, so 16 KB holds 9 and 10 of them, not 12."
  - "LightCraft's `cmd_<id>` tools were classified by the words of their names (`cmd_photo_deletePermanently` was a plain change whatever the command list said). They are now decided as the command they run; an app whose mirrors use another prefix would need it added (`MIRROR_PREFIX`)."
---

## What was done

- `Hub::tools` no longer forwards every official definition. Per app it lists what `official_short_list` picks, within `HubLimits::official_tools` (12) and `HubLimits::official_bytes` (16 000): the app's own high-level tools first, the kinds in turn (inspect, open/import, save/export/render, read, change, other), a tool named for the document before one named for a part; then tools that give input in the window; then the ones CraftCrew's own tools repeat (`command_run`, `command_list`, ...). A description over 1500 characters is cut with a pointer to `app_tools`. Tools that are one command under another name (`cmd_...`) are never listed.
- New hub tools: `app_tools {app, filter?}` (without a filter: every name by kind, the command mirrors only counted; with one: description and arguments of up to 20 matching tools, best match first, the rest by name, within the answer limit) and `app_tool {app, tool, arguments}` (the name as `app_tools` gives it, or `<app>__<tool>`). `app_tool` becomes the same `HubCall::Official` as a listed tool, so it goes through `allowed`, approvals, audit and the bounded result. `app_tools` starts no app when the list is stored.
- A `cmd_<id with . as _>` tool whose command is in the app's list is decided as that command with the tool's arguments as its parameters.
- Settings: new `[hub]` section (`official_tools`, `official_tools_kb`, `reply_chars`, `screenshot_px`, `screenshot_kb`) in `Config`, the default file and the key table; `HubSettings::limits()`; the daemon passes it to the hub (`hub_for`). This also wires unit 02's limits to the settings.
- `apps_list` says "N tools as <app>__<tool> (the main ones are in the tool list; app_tools names all, app_tool calls any)"; the hub's instructions and both docs describe it.
- fake-craft: `FAKE_MCP_TOOLS=<n>` makes `fake-craft mcp` a server of n tools shaped like LightCraft's.

`crates/mcp/src/client.rs` was not touched. `crates/daemon/src/official.rs` (named in the brief) needed no change: it already returns the whole stored list, and the choice is made in the hub, where the limits are.

## Files

- `crates/core/src/hub.rs` - ranking, `official_short_list`, `tools_answer`, `HubCall::Tools`, `app_tools`, `app_tool`, mirrors, `HubLimits` fields, tests.
- `crates/core/src/config.rs` - `HubSettings`, `[hub]`, keys, test.
- `crates/daemon/src/hub.rs` (limits from the settings), `crates/daemon/src/shrink.rs` (test constant).
- `crates/testkit/src/fake_craft/{mcp,mod}.rs` - the large fake server.
- `apps/craftcrew/tests/official_mcp.rs` (new test), `apps/craftcrew/tests/hub.rs` (tool name list).
- `docs/APPS.md`, `docs/ARCHITECTURE.md`, `skills/README.md`, `skills/pdf-delivery/SKILL.md`.

## How it was verified

In the worktree, `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`:

- `cargo fmt --all -- --check`: clean. `cargo clippy -p craftcrew-core -p craftcrew-daemon -p craftcrew-testkit -p craftcrew --all-targets -- -D warnings`: clean.
- `cargo test -p craftcrew-core`: 156 + 6 pass. New: `the_tool_list_carries_a_ranked_few_official_tools` (a 400-tool server of over 200 KB gives a whole tool list under 40 KB, 12 official tools within 16 KB), `app_tools_names_every_official_tool_and_describes_the_ones_asked_for`, `every_official_tool_is_called_through_app_tool_and_decided` (all 400 tools called through `app_tool`: in Read mode only the 8 that read go through; in Standard 397 reach the server and the 3 risky ones ask first, the mirrors as their commands), `hub_settings`.
- `cargo test -p craftcrew-daemon`, `-p craftcrew-testkit`: pass.
- `cargo test -p craftcrew --test official_mcp`: 5 pass. New `a_large_official_server_costs_a_short_tool_list`: fake `lightcraft-cli mcp` with 400 tools; 400 are stored, the tool list an agent gets over MCP is under 40 KB with 8 to 12 `lightcraft__` tools and no `cmd_` one; `app_tools`, `app_tool` on an unlisted tool, `cmd_library_import {mode: move}` asks as `library.import`, `cmd_photo_rate` runs `photo.rate`, `export` over an existing file outside the workspace asks.
- `cargo test -p craftcrew --test <t>` for hub, config, cli, skills, sessions, crew, phases, headless_app, transfer, approvals, permissions, run, runner, recipes, mcp_control, reviews, apps_lifecycle, gemini: all pass.
- `cargo xtask layers`, `cargo xtask no-api`: OK.
- The ranking was also simulated (a Python copy of the rule) over the stored tool lists of the installed apps, read from the database read-only: every app gets at most 12 tools and under 16 KB; LightCraft 11 of its 17 own tools, PdfCraft `doc_info, doc_open, doc_save, doc_list, ...`. That simulation is not a test in the repo.

## Not done

- Nothing from the acceptance list is open. Not run: real apps and real CLIs (by the rules), the full `cargo xtask ci`.

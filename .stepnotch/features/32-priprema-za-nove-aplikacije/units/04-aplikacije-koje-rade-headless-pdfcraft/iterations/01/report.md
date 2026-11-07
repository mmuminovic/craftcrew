---
schema_version: 1
iteration: 1
intent: initial
summary: Apps used only headless (CraftApp::works_headless) reuse the per-task headless sessions; never started, no transfer through windows, command list from the CLI, Apps card without Start
created_at: '2026-11-07T16:40:00.000Z'
criteria_met: [1, 2, 3, 4, 6]
follow_ups:
  - "Criterion 5 only partly: the per-app routing is tested in core (`an_app_used_headless_is_never_started`, a backend where one app is headless); the headless sessions themselves were already tested for \"Both\". An end-to-end test through the daemon with a headless app needs an app that is headless (PdfCraft, feature 33) and is written there."
  - "The headless session's roots are the task folder only (as for \"Both\"); the exchange folder is not added. Files from elsewhere must be copied into the task folder first."
  - "Transfers to/from a headless app are refused with an explanation; PdfCraft's unit can add AI-free transfers through its tools (a `Call::Tool` plan)."
---

The brief proposed a catalog field `work: Window | Headless` and new per-task MCP servers. CraftCrew already
had per-task headless sessions of `<app>-cli mcp` (for "Both": `official::headless_tools/headless_call`, roots on
the task folder, ended in `runner::finish` → `end_headless`), so this unit reuses them per app instead of per task:

- `craftcrew-proto`: `CraftApp::works_headless()` (exhaustive; false for all eight). It is in proto rather than the
  catalog so the UI can read it without new dependencies and no `AppStatus` field is needed.
- `core/src/hub.rs`: `HubBackend::headless_app(app)` (default: the task is headless or the app works headless). For
  such an app `run` checks only that it is installed (never `ready`, so it is never started or restarted);
  `apps_list` shows `"headless": true` and what that means instead of running/channel; a `transfer` naming it is
  refused ("works without its window… export the file into the task folder and open it with its tools").
- `daemon/src/hub.rs`: `call`, `screenshot`, `official_tools`, `official_call` go to the task's headless session
  when `headless_app(app)`.
- `manage::start` refuses a headless app (`ManageError::Headless`), so `craftcrew apps start`, the UI and agents
  cannot open its window with a channel.
- `daemon/src/commands.rs`: the command list of a headless app comes from its CLI
  (`probe::read_and_store`, factored out of `after_install`), never from its window.
- UI `apps_screen.rs`: the badge is "Ready (headless)" (CLI version in the hint) or "CLI missing"
  (`craftcrew install-cli <app>`), and the footer says "Works without a window" instead of Start/Stop/Restart.
- Docs: `docs/ARCHITECTURE.md` (Apps used only headless), `docs/APPS.md` › How CraftCrew forwards the official MCP.
- `cargo xtask ci`: all checks passed.

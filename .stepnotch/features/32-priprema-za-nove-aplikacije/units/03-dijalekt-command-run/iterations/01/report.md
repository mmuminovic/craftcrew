---
schema_version: 1
iteration: 1
intent: initial
summary: Dialect::CommandRun in the catalog; the control client renames engine.* to command.run/command.list; base64 `png` screenshots; fake-craft speaks it
created_at: '2026-11-07T16:00:00.000Z'
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "No app uses Dialect::CommandRun yet; TextureCraft and MaterialCraft set it in their units (feature 34), and fake-craft's Profile then turns it on for them by default."
---

- `catalog.rs`: `Dialect::{Engine, CommandRun}` and `CatalogEntry::dialect` (all eight `Engine`).
- `control.rs`: `wire(dialect, method, params)` renames `engine.execute {command, params}` → `command.run {id,
  params}` and `engine.commands` → `command.list` (params unchanged); every other method goes as it is. The
  client uses it in `exchange_once`, so hub, adapters, capabilities and policy keep saying `engine.*`.
  `with_dialect` for tests. A `CommandRun` app gets a 125 s reply deadline (`LONG_REPLY_TIMEOUT`), because its
  channel waits up to 120 s itself.
- `daemon/src/app_calls.rs::shoot`: a reply with `png` (base64) is written to the reserved file like the other
  base64 keys, so `app_screenshot` works for an app whose `ui.screenshot` takes no path.
- fake-craft: `FAKE_DIALECT=command-run` / `FakeCraftConfig::command_run(true)`: `command.run`/`command.list`
  answered, `engine.*` and `app.*` methods unknown, `ui.menu.invoke {id: "ui.quit"}` is a quit that asks,
  `ui.screenshot` answers `{width, height, png}`.
- Tests `crates/craft/tests/dialect.rs` (execute + list through the client, the plain client refused, base64
  screenshot, `wire` mapping). `docs/APPS.md` › Common protocol describes the channel.
- `cargo xtask ci`: all checks passed.

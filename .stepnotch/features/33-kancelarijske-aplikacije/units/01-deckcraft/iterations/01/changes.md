---
schema_version: 1
iteration: 1
git_base: fd4d78d68f6030e733f9149a96ea5f67561ad052
git_head: fd4d78d68f6030e733f9149a96ea5f67561ad052
files_changed: 34
captured_at: '2026-11-07T14:25:51.177Z'
stats:
  - file: README.md
    additions: 1
    deletions: 1
  - file: apps/craftcrew/src/lib.rs
    additions: 2
    deletions: 2
  - file: apps/craftcrew/src/mcp_control.rs
    additions: 4
    deletions: 3
  - file: apps/craftcrew/tests/apps.rs
    additions: 2
    deletions: 1
  - file: apps/craftcrew/tests/cli.rs
    additions: 1
    deletions: 1
  - file: apps/craftcrew/tests/doctor.rs
    additions: 1
    deletions: 1
  - file: apps/craftcrew/tests/updates.rs
    additions: 6
    deletions: 5
  - file: crates/core/src/config.rs
    additions: 3
    deletions: 3
  - file: crates/core/src/hub.rs
    additions: 2
    deletions: 2
  - file: crates/craft/src/adapters.rs
    additions: 58
    deletions: 0
  - file: crates/craft/src/capabilities.rs
    additions: 30
    deletions: 1
  - file: crates/craft/src/catalog.rs
    additions: 35
    deletions: 2
  - file: crates/craft/tests/adapters.rs
    additions: 12
    deletions: 1
  - file: crates/daemon/src/official.rs
    additions: 1
    deletions: 1
  - file: crates/proto/src/lib.rs
    additions: 9
    deletions: 3
  - file: crates/recipes/src/model.rs
    additions: 1
    deletions: 1
  - file: crates/recipes/tests/recipes.rs
    additions: 2
    deletions: 2
  - file: crates/testkit/fixtures/craft/README.md
    additions: 27
    deletions: 0
  - file: crates/testkit/src/fake_craft/mcp.rs
    additions: 1
    deletions: 1
  - file: crates/testkit/src/fake_craft/mod.rs
    additions: 5
    deletions: 2
  - file: crates/testkit/src/releases.rs
    additions: 2
    deletions: 1
  - file: crates/ui-egui/src/apps_screen.rs
    additions: 1
    deletions: 0
  - file: crates/ui-egui/src/demo.rs
    additions: 2
    deletions: 0
  - file: crates/ui-egui/src/kit.rs
    additions: 1
    deletions: 0
  - file: crates/ui-egui/src/theme.rs
    additions: 1
    deletions: 0
  - file: crates/ui-egui/tests/apps_screen.rs
    additions: 4
    deletions: 3
  - file: crates/ui-egui/tests/prompt_bar.rs
    additions: 1
    deletions: 1
  - file: docs/APPS.md
    additions: 66
    deletions: 0
  - file: docs/ARCHITECTURE.md
    additions: 2
    deletions: 2
  - file: docs/GUIDE.md
    additions: 1
    deletions: 1
  - file: recipes/schema.json
    additions: 10
    deletions: 5
  - file: crates/testkit/fixtures/craft/deckcraft/commands.json
    additions: 205
    deletions: 0
  - file: crates/testkit/fixtures/craft/deckcraft/headless-commands.json
    additions: 221
    deletions: 0
  - file: crates/testkit/fixtures/releases/deckcraft.json
    additions: 54
    deletions: 0
diff_snapshot: false
---

## Changed files

- `README.md` (+1 −1)
- `apps/craftcrew/src/lib.rs` (+2 −2)
- `apps/craftcrew/src/mcp_control.rs` (+4 −3)
- `apps/craftcrew/tests/apps.rs` (+2 −1)
- `apps/craftcrew/tests/cli.rs` (+1 −1)
- `apps/craftcrew/tests/doctor.rs` (+1 −1)
- `apps/craftcrew/tests/updates.rs` (+6 −5)
- `crates/core/src/config.rs` (+3 −3)
- `crates/core/src/hub.rs` (+2 −2)
- `crates/craft/src/adapters.rs` (+58 −0)
- `crates/craft/src/capabilities.rs` (+30 −1)
- `crates/craft/src/catalog.rs` (+35 −2)
- `crates/craft/tests/adapters.rs` (+12 −1)
- `crates/daemon/src/official.rs` (+1 −1)
- `crates/proto/src/lib.rs` (+9 −3)
- `crates/recipes/src/model.rs` (+1 −1)
- `crates/recipes/tests/recipes.rs` (+2 −2)
- `crates/testkit/fixtures/craft/README.md` (+27 −0)
- `crates/testkit/src/fake_craft/mcp.rs` (+1 −1)
- `crates/testkit/src/fake_craft/mod.rs` (+5 −2)
- `crates/testkit/src/releases.rs` (+2 −1)
- `crates/ui-egui/src/apps_screen.rs` (+1 −0)
- `crates/ui-egui/src/demo.rs` (+2 −0)
- `crates/ui-egui/src/kit.rs` (+1 −0)
- `crates/ui-egui/src/theme.rs` (+1 −0)
- `crates/ui-egui/tests/apps_screen.rs` (+4 −3)
- `crates/ui-egui/tests/prompt_bar.rs` (+1 −1)
- `docs/APPS.md` (+66 −0)
- `docs/ARCHITECTURE.md` (+2 −2)
- `docs/GUIDE.md` (+1 −1)
- `recipes/schema.json` (+10 −5)
- `crates/testkit/fixtures/craft/deckcraft/commands.json` (+205 −0)
- `crates/testkit/fixtures/craft/deckcraft/headless-commands.json` (+221 −0)
- `crates/testkit/fixtures/releases/deckcraft.json` (+54 −0)

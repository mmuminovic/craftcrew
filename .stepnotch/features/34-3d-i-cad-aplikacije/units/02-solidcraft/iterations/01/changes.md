---
schema_version: 1
iteration: 1
git_base: 2b6522bdbb554f398226e12d55357762031356fe
git_head: 2b6522bdbb554f398226e12d55357762031356fe
files_changed: 30
captured_at: '2026-11-07T16:13:41.015Z'
stats:
  - file: README.md
    additions: 1
    deletions: 1
  - file: apps/craftcrew/tests/apps.rs
    additions: 2
    deletions: 1
  - file: apps/craftcrew/tests/updates.rs
    additions: 1
    deletions: 0
  - file: crates/craft/src/adapters.rs
    additions: 42
    deletions: 0
  - file: crates/craft/src/capabilities.rs
    additions: 30
    deletions: 0
  - file: crates/craft/src/catalog.rs
    additions: 61
    deletions: 1
  - file: crates/craft/src/discover.rs
    additions: 1
    deletions: 0
  - file: crates/craft/src/releases.rs
    additions: 2
    deletions: 1
  - file: crates/craft/src/scan.rs
    additions: 7
    deletions: 0
  - file: crates/craft/tests/adapters.rs
    additions: 8
    deletions: 0
  - file: crates/daemon/src/official.rs
    additions: 3
    deletions: 0
  - file: crates/proto/src/lib.rs
    additions: 5
    deletions: 2
  - file: crates/testkit/fixtures/craft/README.md
    additions: 27
    deletions: 0
  - file: crates/testkit/src/fake_craft/mcp.rs
    additions: 2
    deletions: 1
  - file: crates/testkit/src/fake_craft/mod.rs
    additions: 19
    deletions: 5
  - file: crates/testkit/src/releases.rs
    additions: 2
    deletions: 0
  - file: crates/testkit/src/spawn.rs
    additions: 9
    deletions: 4
  - file: crates/testkit/tests/fake_craft.rs
    additions: 3
    deletions: 0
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
    additions: 1
    deletions: 0
  - file: docs/APPS.md
    additions: 67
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
  - file: crates/testkit/fixtures/craft/solidcraft/commands.json
    additions: 162
    deletions: 0
  - file: crates/testkit/fixtures/craft/solidcraft/headless-commands.json
    additions: 222
    deletions: 0
  - file: crates/testkit/fixtures/releases/solidcraft.json
    additions: 54
    deletions: 0
diff_snapshot: false
---

## Changed files

- `README.md` (+1 −1)
- `apps/craftcrew/tests/apps.rs` (+2 −1)
- `apps/craftcrew/tests/updates.rs` (+1 −0)
- `crates/craft/src/adapters.rs` (+42 −0)
- `crates/craft/src/capabilities.rs` (+30 −0)
- `crates/craft/src/catalog.rs` (+61 −1)
- `crates/craft/src/discover.rs` (+1 −0)
- `crates/craft/src/releases.rs` (+2 −1)
- `crates/craft/src/scan.rs` (+7 −0)
- `crates/craft/tests/adapters.rs` (+8 −0)
- `crates/daemon/src/official.rs` (+3 −0)
- `crates/proto/src/lib.rs` (+5 −2)
- `crates/testkit/fixtures/craft/README.md` (+27 −0)
- `crates/testkit/src/fake_craft/mcp.rs` (+2 −1)
- `crates/testkit/src/fake_craft/mod.rs` (+19 −5)
- `crates/testkit/src/releases.rs` (+2 −0)
- `crates/testkit/src/spawn.rs` (+9 −4)
- `crates/testkit/tests/fake_craft.rs` (+3 −0)
- `crates/ui-egui/src/apps_screen.rs` (+1 −0)
- `crates/ui-egui/src/demo.rs` (+2 −0)
- `crates/ui-egui/src/kit.rs` (+1 −0)
- `crates/ui-egui/src/theme.rs` (+1 −0)
- `crates/ui-egui/tests/apps_screen.rs` (+1 −0)
- `docs/APPS.md` (+67 −0)
- `docs/ARCHITECTURE.md` (+2 −2)
- `docs/GUIDE.md` (+1 −1)
- `recipes/schema.json` (+10 −5)
- `crates/testkit/fixtures/craft/solidcraft/commands.json` (+162 −0)
- `crates/testkit/fixtures/craft/solidcraft/headless-commands.json` (+222 −0)
- `crates/testkit/fixtures/releases/solidcraft.json` (+54 −0)

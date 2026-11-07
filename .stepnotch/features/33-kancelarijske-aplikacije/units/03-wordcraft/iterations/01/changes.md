---
schema_version: 1
iteration: 1
git_base: 120cac5d46a8f0b3bce5e4aa26688b05e56bc73f
git_head: 120cac5d46a8f0b3bce5e4aa26688b05e56bc73f
files_changed: 28
captured_at: '2026-11-07T15:17:24.738Z'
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
    additions: 44
    deletions: 0
  - file: crates/craft/src/capabilities.rs
    additions: 34
    deletions: 0
  - file: crates/craft/src/catalog.rs
    additions: 47
    deletions: 4
  - file: crates/craft/tests/adapters.rs
    additions: 10
    deletions: 1
  - file: crates/daemon/src/official.rs
    additions: 1
    deletions: 0
  - file: crates/proto/src/lib.rs
    additions: 7
    deletions: 17
  - file: crates/testkit/fixtures/craft/README.md
    additions: 27
    deletions: 0
  - file: crates/testkit/src/fake_craft/mcp.rs
    additions: 1
    deletions: 0
  - file: crates/testkit/src/fake_craft/mod.rs
    additions: 41
    deletions: 3
  - file: crates/testkit/src/releases.rs
    additions: 2
    deletions: 0
  - file: crates/testkit/src/spawn.rs
    additions: 9
    deletions: 2
  - file: crates/testkit/tests/fake_craft.rs
    additions: 11
    deletions: 3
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
  - file: crates/testkit/fixtures/craft/wordcraft/commands.json
    additions: 217
    deletions: 0
  - file: crates/testkit/fixtures/craft/wordcraft/headless-commands.json
    additions: 162
    deletions: 0
  - file: crates/testkit/fixtures/releases/wordcraft.json
    additions: 54
    deletions: 0
diff_snapshot: false
---

## Changed files

- `README.md` (+1 −1)
- `apps/craftcrew/tests/apps.rs` (+2 −1)
- `apps/craftcrew/tests/updates.rs` (+1 −0)
- `crates/craft/src/adapters.rs` (+44 −0)
- `crates/craft/src/capabilities.rs` (+34 −0)
- `crates/craft/src/catalog.rs` (+47 −4)
- `crates/craft/tests/adapters.rs` (+10 −1)
- `crates/daemon/src/official.rs` (+1 −0)
- `crates/proto/src/lib.rs` (+7 −17)
- `crates/testkit/fixtures/craft/README.md` (+27 −0)
- `crates/testkit/src/fake_craft/mcp.rs` (+1 −0)
- `crates/testkit/src/fake_craft/mod.rs` (+41 −3)
- `crates/testkit/src/releases.rs` (+2 −0)
- `crates/testkit/src/spawn.rs` (+9 −2)
- `crates/testkit/tests/fake_craft.rs` (+11 −3)
- `crates/ui-egui/src/apps_screen.rs` (+1 −0)
- `crates/ui-egui/src/demo.rs` (+2 −0)
- `crates/ui-egui/src/kit.rs` (+1 −0)
- `crates/ui-egui/src/theme.rs` (+1 −0)
- `crates/ui-egui/tests/apps_screen.rs` (+1 −0)
- `crates/ui-egui/tests/prompt_bar.rs` (+1 −1)
- `docs/APPS.md` (+66 −0)
- `docs/ARCHITECTURE.md` (+2 −2)
- `docs/GUIDE.md` (+1 −1)
- `recipes/schema.json` (+10 −5)
- `crates/testkit/fixtures/craft/wordcraft/commands.json` (+217 −0)
- `crates/testkit/fixtures/craft/wordcraft/headless-commands.json` (+162 −0)
- `crates/testkit/fixtures/releases/wordcraft.json` (+54 −0)

---
schema_version: 1
iteration: 1
git_base: 0660a8aecfb08ef7ad098f04fc1f2404310b04ba
git_head: 0660a8aecfb08ef7ad098f04fc1f2404310b04ba
files_changed: 27
captured_at: '2026-11-07T14:48:15.347Z'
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
    additions: 46
    deletions: 0
  - file: crates/craft/src/capabilities.rs
    additions: 26
    deletions: 0
  - file: crates/craft/src/catalog.rs
    additions: 54
    deletions: 7
  - file: crates/craft/tests/adapters.rs
    additions: 10
    deletions: 1
  - file: crates/daemon/src/official.rs
    additions: 1
    deletions: 0
  - file: crates/proto/src/lib.rs
    additions: 17
    deletions: 3
  - file: crates/testkit/fixtures/craft/README.md
    additions: 27
    deletions: 0
  - file: crates/testkit/src/fake_craft/mcp.rs
    additions: 1
    deletions: 0
  - file: crates/testkit/src/fake_craft/mod.rs
    additions: 20
    deletions: 5
  - file: crates/testkit/src/releases.rs
    additions: 2
    deletions: 0
  - file: crates/testkit/src/spawn.rs
    additions: 6
    deletions: 2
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
  - file: crates/testkit/fixtures/craft/gridcraft/commands.json
    additions: 203
    deletions: 0
  - file: crates/testkit/fixtures/craft/gridcraft/headless-commands.json
    additions: 224
    deletions: 0
  - file: crates/testkit/fixtures/releases/gridcraft.json
    additions: 54
    deletions: 0
diff_snapshot: false
---

## Changed files

- `README.md` (+1 −1)
- `apps/craftcrew/tests/apps.rs` (+2 −1)
- `apps/craftcrew/tests/updates.rs` (+1 −0)
- `crates/craft/src/adapters.rs` (+46 −0)
- `crates/craft/src/capabilities.rs` (+26 −0)
- `crates/craft/src/catalog.rs` (+54 −7)
- `crates/craft/tests/adapters.rs` (+10 −1)
- `crates/daemon/src/official.rs` (+1 −0)
- `crates/proto/src/lib.rs` (+17 −3)
- `crates/testkit/fixtures/craft/README.md` (+27 −0)
- `crates/testkit/src/fake_craft/mcp.rs` (+1 −0)
- `crates/testkit/src/fake_craft/mod.rs` (+20 −5)
- `crates/testkit/src/releases.rs` (+2 −0)
- `crates/testkit/src/spawn.rs` (+6 −2)
- `crates/ui-egui/src/apps_screen.rs` (+1 −0)
- `crates/ui-egui/src/demo.rs` (+2 −0)
- `crates/ui-egui/src/kit.rs` (+1 −0)
- `crates/ui-egui/src/theme.rs` (+1 −0)
- `crates/ui-egui/tests/apps_screen.rs` (+1 −0)
- `crates/ui-egui/tests/prompt_bar.rs` (+1 −1)
- `docs/APPS.md` (+67 −0)
- `docs/ARCHITECTURE.md` (+2 −2)
- `docs/GUIDE.md` (+1 −1)
- `recipes/schema.json` (+10 −5)
- `crates/testkit/fixtures/craft/gridcraft/commands.json` (+203 −0)
- `crates/testkit/fixtures/craft/gridcraft/headless-commands.json` (+224 −0)
- `crates/testkit/fixtures/releases/gridcraft.json` (+54 −0)

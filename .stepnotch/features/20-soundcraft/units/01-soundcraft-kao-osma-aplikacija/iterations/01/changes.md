---
schema_version: 1
iteration: 1
git_base: b96d904118c4349dcaa226f385bedb482c2a073d
git_head: b96d904118c4349dcaa226f385bedb482c2a073d
files_changed: 35
captured_at: '2026-10-17T17:47:15.394Z'
stats:
  - file: README.md
    additions: 1
    deletions: 1
  - file: apps/craftcrew/src/main.rs
    additions: 13
    deletions: 13
  - file: apps/craftcrew/src/mcp_control.rs
    additions: 2
    deletions: 2
  - file: apps/craftcrew/tests/apps.rs
    additions: 4
    deletions: 3
  - file: apps/craftcrew/tests/doctor.rs
    additions: 3
    deletions: 3
  - file: apps/craftcrew/tests/updates.rs
    additions: 14
    deletions: 13
  - file: crates/core/src/config.rs
    additions: 3
    deletions: 2
  - file: crates/core/src/hub.rs
    additions: 1
    deletions: 1
  - file: crates/craft/src/adapters.rs
    additions: 30
    deletions: 1
  - file: crates/craft/src/capabilities.rs
    additions: 4
    deletions: 0
  - file: crates/craft/src/catalog.rs
    additions: 27
    deletions: 4
  - file: crates/craft/src/lib.rs
    additions: 1
    deletions: 1
  - file: crates/craft/src/scan.rs
    additions: 1
    deletions: 1
  - file: crates/craft/tests/adapters.rs
    additions: 1
    deletions: 1
  - file: crates/craft/tests/scan.rs
    additions: 1
    deletions: 1
  - file: crates/daemon/src/doctor.rs
    additions: 1
    deletions: 1
  - file: crates/daemon/src/methods.rs
    additions: 1
    deletions: 1
  - file: crates/daemon/src/official.rs
    additions: 3
    deletions: 3
  - file: crates/daemon/tests/daemon.rs
    additions: 1
    deletions: 1
  - file: crates/proto/src/ipc.rs
    additions: 1
    deletions: 1
  - file: crates/proto/src/lib.rs
    additions: 3
    deletions: 1
  - file: crates/recipes/src/model.rs
    additions: 1
    deletions: 2
  - file: crates/recipes/tests/recipes.rs
    additions: 1
    deletions: 1
  - file: crates/testkit/fixtures/craft/README.md
    additions: 21
    deletions: 0
  - file: crates/testkit/src/fake_craft/mod.rs
    additions: 3
    deletions: 1
  - file: crates/testkit/src/releases.rs
    additions: 1
    deletions: 0
  - file: crates/ui-egui/src/apps_screen.rs
    additions: 2
    deletions: 1
  - file: crates/ui-egui/src/demo.rs
    additions: 3
    deletions: 1
  - file: crates/ui-egui/tests/apps_screen.rs
    additions: 4
    deletions: 3
  - file: docs/APPS.md
    additions: 50
    deletions: 1
  - file: docs/ARCHITECTURE.md
    additions: 3
    deletions: 2
  - file: docs/GUIDE.md
    additions: 2
    deletions: 2
  - file: recipes/schema.json
    additions: 10
    deletions: 5
  - file: crates/testkit/fixtures/craft/soundcraft/commands.json
    additions: 123
    deletions: 0
  - file: crates/testkit/fixtures/releases/soundcraft.json
    additions: 42
    deletions: 0
diff_snapshot: false
---

## Changed files

- `README.md` (+1 −1)
- `apps/craftcrew/src/main.rs` (+13 −13)
- `apps/craftcrew/src/mcp_control.rs` (+2 −2)
- `apps/craftcrew/tests/apps.rs` (+4 −3)
- `apps/craftcrew/tests/doctor.rs` (+3 −3)
- `apps/craftcrew/tests/updates.rs` (+14 −13)
- `crates/core/src/config.rs` (+3 −2)
- `crates/core/src/hub.rs` (+1 −1)
- `crates/craft/src/adapters.rs` (+30 −1)
- `crates/craft/src/capabilities.rs` (+4 −0)
- `crates/craft/src/catalog.rs` (+27 −4)
- `crates/craft/src/lib.rs` (+1 −1)
- `crates/craft/src/scan.rs` (+1 −1)
- `crates/craft/tests/adapters.rs` (+1 −1)
- `crates/craft/tests/scan.rs` (+1 −1)
- `crates/daemon/src/doctor.rs` (+1 −1)
- `crates/daemon/src/methods.rs` (+1 −1)
- `crates/daemon/src/official.rs` (+3 −3)
- `crates/daemon/tests/daemon.rs` (+1 −1)
- `crates/proto/src/ipc.rs` (+1 −1)
- `crates/proto/src/lib.rs` (+3 −1)
- `crates/recipes/src/model.rs` (+1 −2)
- `crates/recipes/tests/recipes.rs` (+1 −1)
- `crates/testkit/fixtures/craft/README.md` (+21 −0)
- `crates/testkit/src/fake_craft/mod.rs` (+3 −1)
- `crates/testkit/src/releases.rs` (+1 −0)
- `crates/ui-egui/src/apps_screen.rs` (+2 −1)
- `crates/ui-egui/src/demo.rs` (+3 −1)
- `crates/ui-egui/tests/apps_screen.rs` (+4 −3)
- `docs/APPS.md` (+50 −1)
- `docs/ARCHITECTURE.md` (+3 −2)
- `docs/GUIDE.md` (+2 −2)
- `recipes/schema.json` (+10 −5)
- `crates/testkit/fixtures/craft/soundcraft/commands.json` (+123 −0)
- `crates/testkit/fixtures/releases/soundcraft.json` (+42 −0)

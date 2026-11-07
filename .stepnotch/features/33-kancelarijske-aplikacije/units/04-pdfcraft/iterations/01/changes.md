---
schema_version: 1
iteration: 1
git_base: f3496f0df7cbf13746dc121c44147f6acdcbeef0
git_head: f3496f0df7cbf13746dc121c44147f6acdcbeef0
files_changed: 27
captured_at: '2026-11-07T15:33:38.000Z'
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
    additions: 33
    deletions: 0
  - file: crates/craft/src/capabilities.rs
    additions: 24
    deletions: 0
  - file: crates/craft/src/catalog.rs
    additions: 33
    deletions: 1
  - file: crates/craft/tests/adapters.rs
    additions: 6
    deletions: 0
  - file: crates/daemon/src/official.rs
    additions: 1
    deletions: 0
  - file: crates/proto/src/lib.rs
    additions: 5
    deletions: 3
  - file: crates/testkit/fixtures/craft/README.md
    additions: 25
    deletions: 0
  - file: crates/testkit/src/fake_craft/mcp.rs
    additions: 1
    deletions: 0
  - file: crates/testkit/src/fake_craft/mod.rs
    additions: 5
    deletions: 2
  - file: crates/testkit/src/releases.rs
    additions: 2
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
  - file: crates/ui-egui/tests/prompt_bar.rs
    additions: 2
    deletions: 1
  - file: docs/APPS.md
    additions: 70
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
  - file: apps/craftcrew/tests/headless_app.rs
    additions: 58
    deletions: 0
  - file: crates/testkit/fixtures/craft/pdfcraft/commands.json
    additions: 613
    deletions: 0
  - file: crates/testkit/fixtures/craft/pdfcraft/headless-commands.json
    additions: 607
    deletions: 0
  - file: crates/testkit/fixtures/releases/pdfcraft.json
    additions: 54
    deletions: 0
diff_snapshot: false
---

## Changed files

- `README.md` (+1 −1)
- `apps/craftcrew/tests/apps.rs` (+2 −1)
- `apps/craftcrew/tests/updates.rs` (+1 −0)
- `crates/craft/src/adapters.rs` (+33 −0)
- `crates/craft/src/capabilities.rs` (+24 −0)
- `crates/craft/src/catalog.rs` (+33 −1)
- `crates/craft/tests/adapters.rs` (+6 −0)
- `crates/daemon/src/official.rs` (+1 −0)
- `crates/proto/src/lib.rs` (+5 −3)
- `crates/testkit/fixtures/craft/README.md` (+25 −0)
- `crates/testkit/src/fake_craft/mcp.rs` (+1 −0)
- `crates/testkit/src/fake_craft/mod.rs` (+5 −2)
- `crates/testkit/src/releases.rs` (+2 −0)
- `crates/ui-egui/src/apps_screen.rs` (+1 −0)
- `crates/ui-egui/src/demo.rs` (+2 −0)
- `crates/ui-egui/src/kit.rs` (+1 −0)
- `crates/ui-egui/src/theme.rs` (+1 −0)
- `crates/ui-egui/tests/apps_screen.rs` (+1 −0)
- `crates/ui-egui/tests/prompt_bar.rs` (+2 −1)
- `docs/APPS.md` (+70 −0)
- `docs/ARCHITECTURE.md` (+2 −2)
- `docs/GUIDE.md` (+1 −1)
- `recipes/schema.json` (+10 −5)
- `apps/craftcrew/tests/headless_app.rs` (+58 −0)
- `crates/testkit/fixtures/craft/pdfcraft/commands.json` (+613 −0)
- `crates/testkit/fixtures/craft/pdfcraft/headless-commands.json` (+607 −0)
- `crates/testkit/fixtures/releases/pdfcraft.json` (+54 −0)

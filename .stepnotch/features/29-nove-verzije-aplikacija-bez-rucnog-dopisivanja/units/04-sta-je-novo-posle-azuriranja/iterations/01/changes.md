---
schema_version: 1
iteration: 1
git_base: 218d256aa9dce6f23d2655b13283c12fa30e9fd6
git_head: 218d256aa9dce6f23d2655b13283c12fa30e9fd6
files_changed: 37
captured_at: '2026-10-24T14:42:11.902Z'
stats:
  - file: apps/craftcrew/src/lib.rs
    additions: 132
    deletions: 17
  - file: apps/craftcrew/tests/install.rs
    additions: 13
    deletions: 1
  - file: crates/core/src/db.rs
    additions: 2
    deletions: 0
  - file: crates/core/src/hub.rs
    additions: 8
    deletions: 3
  - file: crates/core/src/policy.rs
    additions: 34
    deletions: 2
  - file: crates/core/src/repo/capabilities.rs
    additions: 31
    deletions: 1
  - file: crates/core/src/repo/mod.rs
    additions: 5
    deletions: 1
  - file: crates/core/tests/policy.rs
    additions: 30
    deletions: 0
  - file: crates/craft/src/capabilities.rs
    additions: 181
    deletions: 1
  - file: crates/daemon/src/approvals.rs
    additions: 11
    deletions: 4
  - file: crates/daemon/src/commands.rs
    additions: 6
    deletions: 2
  - file: crates/daemon/src/lib.rs
    additions: 1
    deletions: 0
  - file: crates/daemon/src/methods.rs
    additions: 24
    deletions: 2
  - file: crates/daemon/src/probe.rs
    additions: 1
    deletions: 0
  - file: crates/daemon/src/updates.rs
    additions: 1
    deletions: 0
  - file: crates/daemon/tests/daemon.rs
    additions: 2
    deletions: 0
  - file: crates/proto/src/ipc.rs
    additions: 92
    deletions: 2
  - file: crates/proto/src/lib.rs
    additions: 16
    deletions: 0
  - file: crates/ui-egui/src/apps_screen.rs
    additions: 1
    deletions: 0
  - file: crates/ui-egui/src/demo.rs
    additions: 43
    deletions: 3
  - file: crates/ui-egui/src/lib.rs
    additions: 12
    deletions: 0
  - file: crates/ui-egui/src/notify.rs
    additions: 44
    deletions: 9
  - file: crates/ui-egui/src/shell.rs
    additions: 4
    deletions: 0
  - file: crates/ui-egui/src/state.rs
    additions: 15
    deletions: 0
  - file: crates/ui-egui/src/tasks_screen.rs
    additions: 47
    deletions: 0
  - file: crates/ui-egui/src/updates_screen.rs
    additions: 98
    deletions: 4
  - file: crates/ui-egui/tests/updates_screen.rs
    additions: 62
    deletions: 1
  - file: docs/APPS.md
    additions: 4
    deletions: 0
  - file: docs/ARCHITECTURE.md
    additions: 10
    deletions: 0
  - file: apps/craftcrew/tests/reviews.rs
    additions: 228
    deletions: 0
  - file: crates/core/src/migrations/016_command_reviews.sql
    additions: 12
    deletions: 0
  - file: crates/core/src/repo/reviews.rs
    additions: 66
    deletions: 0
  - file: crates/daemon/src/reviews.rs
    additions: 224
    deletions: 0
  - file: crates/testkit/fixtures/craft/photocraft/capabilities-0.12.0.json
    additions: 48
    deletions: 0
  - file: crates/testkit/fixtures/craft/photocraft/capabilities-0.15.1.json
    additions: 158
    deletions: 0
  - file: crates/testkit/fixtures/craft/vectorcraft/capabilities-0.14.0.json
    additions: 55
    deletions: 0
  - file: crates/testkit/fixtures/craft/vectorcraft/capabilities-0.16.0.json
    additions: 127
    deletions: 0
diff_snapshot: false
---

## Changed files

- `apps/craftcrew/src/lib.rs` (+132 −17)
- `apps/craftcrew/tests/install.rs` (+13 −1)
- `crates/core/src/db.rs` (+2 −0)
- `crates/core/src/hub.rs` (+8 −3)
- `crates/core/src/policy.rs` (+34 −2)
- `crates/core/src/repo/capabilities.rs` (+31 −1)
- `crates/core/src/repo/mod.rs` (+5 −1)
- `crates/core/tests/policy.rs` (+30 −0)
- `crates/craft/src/capabilities.rs` (+181 −1)
- `crates/daemon/src/approvals.rs` (+11 −4)
- `crates/daemon/src/commands.rs` (+6 −2)
- `crates/daemon/src/lib.rs` (+1 −0)
- `crates/daemon/src/methods.rs` (+24 −2)
- `crates/daemon/src/probe.rs` (+1 −0)
- `crates/daemon/src/updates.rs` (+1 −0)
- `crates/daemon/tests/daemon.rs` (+2 −0)
- `crates/proto/src/ipc.rs` (+92 −2)
- `crates/proto/src/lib.rs` (+16 −0)
- `crates/ui-egui/src/apps_screen.rs` (+1 −0)
- `crates/ui-egui/src/demo.rs` (+43 −3)
- `crates/ui-egui/src/lib.rs` (+12 −0)
- `crates/ui-egui/src/notify.rs` (+44 −9)
- `crates/ui-egui/src/shell.rs` (+4 −0)
- `crates/ui-egui/src/state.rs` (+15 −0)
- `crates/ui-egui/src/tasks_screen.rs` (+47 −0)
- `crates/ui-egui/src/updates_screen.rs` (+98 −4)
- `crates/ui-egui/tests/updates_screen.rs` (+62 −1)
- `docs/APPS.md` (+4 −0)
- `docs/ARCHITECTURE.md` (+10 −0)
- `apps/craftcrew/tests/reviews.rs` (+228 −0)
- `crates/core/src/migrations/016_command_reviews.sql` (+12 −0)
- `crates/core/src/repo/reviews.rs` (+66 −0)
- `crates/daemon/src/reviews.rs` (+224 −0)
- `crates/testkit/fixtures/craft/photocraft/capabilities-0.12.0.json` (+48 −0)
- `crates/testkit/fixtures/craft/photocraft/capabilities-0.15.1.json` (+158 −0)
- `crates/testkit/fixtures/craft/vectorcraft/capabilities-0.14.0.json` (+55 −0)
- `crates/testkit/fixtures/craft/vectorcraft/capabilities-0.16.0.json` (+127 −0)

---
schema_version: 1
iteration: 1
git_base: dd48e28420b78e88a5cc49978bfc15e56c3c44a6
git_head: dd48e28420b78e88a5cc49978bfc15e56c3c44a6
files_changed: 21
captured_at: '2026-10-18T23:38:18.644Z'
stats:
  - file: apps/craftcrew/src/main.rs
    additions: 42
    deletions: 6
  - file: apps/craftcrew/tests/apps.rs
    additions: 66
    deletions: 1
  - file: crates/core/src/db.rs
    additions: 3
    deletions: 1
  - file: crates/core/src/repo/mod.rs
    additions: 2
    deletions: 0
  - file: crates/craft/src/scan.rs
    additions: 2
    deletions: 0
  - file: crates/daemon/src/install.rs
    additions: 7
    deletions: 0
  - file: crates/daemon/src/lib.rs
    additions: 1
    deletions: 0
  - file: crates/daemon/src/methods.rs
    additions: 34
    deletions: 3
  - file: crates/daemon/tests/daemon.rs
    additions: 2
    deletions: 0
  - file: crates/proto/src/ipc.rs
    additions: 27
    deletions: 0
  - file: crates/ui-egui/src/apps_screen.rs
    additions: 19
    deletions: 0
  - file: crates/ui-egui/src/demo.rs
    additions: 1
    deletions: 0
  - file: crates/ui-egui/src/lib.rs
    additions: 30
    deletions: 0
  - file: crates/ui-egui/src/shell.rs
    additions: 2
    deletions: 0
  - file: crates/ui-egui/src/state.rs
    additions: 1
    deletions: 0
  - file: crates/ui-egui/tests/apps_screen.rs
    additions: 51
    deletions: 0
  - file: docs/APPS.md
    additions: 10
    deletions: 0
  - file: docs/ARCHITECTURE.md
    additions: 7
    deletions: 0
  - file: crates/core/src/migrations/013_started_apps.sql
    additions: 9
    deletions: 0
  - file: crates/core/src/repo/started_apps.rs
    additions: 65
    deletions: 0
  - file: crates/daemon/src/started.rs
    additions: 91
    deletions: 0
diff_snapshot: false
---

## Changed files

- `apps/craftcrew/src/main.rs` (+42 −6)
- `apps/craftcrew/tests/apps.rs` (+66 −1)
- `crates/core/src/db.rs` (+3 −1)
- `crates/core/src/repo/mod.rs` (+2 −0)
- `crates/craft/src/scan.rs` (+2 −0)
- `crates/daemon/src/install.rs` (+7 −0)
- `crates/daemon/src/lib.rs` (+1 −0)
- `crates/daemon/src/methods.rs` (+34 −3)
- `crates/daemon/tests/daemon.rs` (+2 −0)
- `crates/proto/src/ipc.rs` (+27 −0)
- `crates/ui-egui/src/apps_screen.rs` (+19 −0)
- `crates/ui-egui/src/demo.rs` (+1 −0)
- `crates/ui-egui/src/lib.rs` (+30 −0)
- `crates/ui-egui/src/shell.rs` (+2 −0)
- `crates/ui-egui/src/state.rs` (+1 −0)
- `crates/ui-egui/tests/apps_screen.rs` (+51 −0)
- `docs/APPS.md` (+10 −0)
- `docs/ARCHITECTURE.md` (+7 −0)
- `crates/core/src/migrations/013_started_apps.sql` (+9 −0)
- `crates/core/src/repo/started_apps.rs` (+65 −0)
- `crates/daemon/src/started.rs` (+91 −0)

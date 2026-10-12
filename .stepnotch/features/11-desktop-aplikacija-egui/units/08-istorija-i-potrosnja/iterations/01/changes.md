---
schema_version: 1
iteration: 1
git_base: 8980ef813b46e398177acba9d60ab3153bbf7a25
git_head: 8980ef813b46e398177acba9d60ab3153bbf7a25
files_changed: 18
captured_at: '2026-10-12T19:26:02.010Z'
stats:
  - file: Cargo.lock
    additions: 2
    deletions: 0
  - file: Cargo.toml
    additions: 2
    deletions: 0
  - file: apps/ork/tests/tasks_cmd.rs
    additions: 40
    deletions: 0
  - file: crates/core/src/repo/mod.rs
    additions: 2
    deletions: 0
  - file: crates/core/src/repo/tasks.rs
    additions: 2
    deletions: 2
  - file: crates/daemon/Cargo.toml
    additions: 2
    deletions: 0
  - file: crates/daemon/src/methods.rs
    additions: 85
    deletions: 0
  - file: crates/daemon/tests/daemon.rs
    additions: 2
    deletions: 0
  - file: crates/proto/src/ipc.rs
    additions: 55
    deletions: 0
  - file: crates/ui-egui/Cargo.toml
    additions: 1
    deletions: 0
  - file: crates/ui-egui/src/demo.rs
    additions: 25
    deletions: 0
  - file: crates/ui-egui/src/lib.rs
    additions: 26
    deletions: 0
  - file: crates/ui-egui/src/state.rs
    additions: 118
    deletions: 2
  - file: crates/ui-egui/src/tasks_screen.rs
    additions: 12
    deletions: 1
  - file: crates/ui-egui/tests/task_screen.rs
    additions: 10
    deletions: 2
  - file: crates/core/src/repo/history.rs
    additions: 194
    deletions: 0
  - file: crates/ui-egui/src/history_view.rs
    additions: 273
    deletions: 0
  - file: crates/ui-egui/tests/history.rs
    additions: 148
    deletions: 0
diff_snapshot: false
---

## Changed files

- `Cargo.lock` (+2 −0)
- `Cargo.toml` (+2 −0)
- `apps/ork/tests/tasks_cmd.rs` (+40 −0)
- `crates/core/src/repo/mod.rs` (+2 −0)
- `crates/core/src/repo/tasks.rs` (+2 −2)
- `crates/daemon/Cargo.toml` (+2 −0)
- `crates/daemon/src/methods.rs` (+85 −0)
- `crates/daemon/tests/daemon.rs` (+2 −0)
- `crates/proto/src/ipc.rs` (+55 −0)
- `crates/ui-egui/Cargo.toml` (+1 −0)
- `crates/ui-egui/src/demo.rs` (+25 −0)
- `crates/ui-egui/src/lib.rs` (+26 −0)
- `crates/ui-egui/src/state.rs` (+118 −2)
- `crates/ui-egui/src/tasks_screen.rs` (+12 −1)
- `crates/ui-egui/tests/task_screen.rs` (+10 −2)
- `crates/core/src/repo/history.rs` (+194 −0)
- `crates/ui-egui/src/history_view.rs` (+273 −0)
- `crates/ui-egui/tests/history.rs` (+148 −0)

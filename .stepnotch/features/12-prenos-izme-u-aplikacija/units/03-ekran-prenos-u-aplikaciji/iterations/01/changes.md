---
schema_version: 1
iteration: 1
git_base: ea95189eb97cf95b0b188b7f0aab8bc1dc98ffd3
git_head: ea95189eb97cf95b0b188b7f0aab8bc1dc98ffd3
files_changed: 19
captured_at: '2026-10-12T20:20:21.335Z'
stats:
  - file: apps/ork/src/transfer_cmd.rs
    additions: 2
    deletions: 1
  - file: apps/ork/tests/transfer.rs
    additions: 48
    deletions: 0
  - file: crates/core/src/hub.rs
    additions: 2
    deletions: 1
  - file: crates/core/src/transfer.rs
    additions: 294
    deletions: 56
  - file: crates/daemon/src/methods.rs
    additions: 9
    deletions: 0
  - file: crates/daemon/src/transfer.rs
    additions: 43
    deletions: 12
  - file: crates/daemon/tests/daemon.rs
    additions: 1
    deletions: 0
  - file: crates/proto/src/ipc.rs
    additions: 44
    deletions: 3
  - file: crates/ui-egui/src/demo.rs
    additions: 49
    deletions: 0
  - file: crates/ui-egui/src/lib.rs
    additions: 27
    deletions: 0
  - file: crates/ui-egui/src/permission_select.rs
    additions: 2
    deletions: 1
  - file: crates/ui-egui/src/prompt_bar.rs
    additions: 28
    deletions: 16
  - file: crates/ui-egui/src/shell.rs
    additions: 3
    deletions: 0
  - file: crates/ui-egui/src/state.rs
    additions: 34
    deletions: 4
  - file: crates/ui-egui/src/tasks_screen.rs
    additions: 8
    deletions: 0
  - file: crates/ui-egui/src/theme.rs
    additions: 15
    deletions: 0
  - file: crates/ui-egui/tests/task_screen.rs
    additions: 8
    deletions: 0
  - file: crates/ui-egui/src/transfer_screen.rs
    additions: 581
    deletions: 0
  - file: crates/ui-egui/tests/transfer_screen.rs
    additions: 257
    deletions: 0
diff_snapshot: false
---

## Changed files

- `apps/ork/src/transfer_cmd.rs` (+2 −1)
- `apps/ork/tests/transfer.rs` (+48 −0)
- `crates/core/src/hub.rs` (+2 −1)
- `crates/core/src/transfer.rs` (+294 −56)
- `crates/daemon/src/methods.rs` (+9 −0)
- `crates/daemon/src/transfer.rs` (+43 −12)
- `crates/daemon/tests/daemon.rs` (+1 −0)
- `crates/proto/src/ipc.rs` (+44 −3)
- `crates/ui-egui/src/demo.rs` (+49 −0)
- `crates/ui-egui/src/lib.rs` (+27 −0)
- `crates/ui-egui/src/permission_select.rs` (+2 −1)
- `crates/ui-egui/src/prompt_bar.rs` (+28 −16)
- `crates/ui-egui/src/shell.rs` (+3 −0)
- `crates/ui-egui/src/state.rs` (+34 −4)
- `crates/ui-egui/src/tasks_screen.rs` (+8 −0)
- `crates/ui-egui/src/theme.rs` (+15 −0)
- `crates/ui-egui/tests/task_screen.rs` (+8 −0)
- `crates/ui-egui/src/transfer_screen.rs` (+581 −0)
- `crates/ui-egui/tests/transfer_screen.rs` (+257 −0)

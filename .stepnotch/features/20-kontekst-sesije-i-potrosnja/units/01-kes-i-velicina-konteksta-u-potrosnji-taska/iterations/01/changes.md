---
schema_version: 1
iteration: 1
git_base: a7509223459234a4e7c33e3c6ce4a258dd4d1712
git_head: a7509223459234a4e7c33e3c6ce4a258dd4d1712
files_changed: 17
captured_at: '2026-10-16T20:30:08.639Z'
stats:
  - file: crates/agents/src/claude.rs
    additions: 21
    deletions: 3
  - file: crates/agents/src/codex.rs
    additions: 5
    deletions: 1
  - file: crates/agents/tests/claude.rs
    additions: 67
    deletions: 5
  - file: crates/agents/tests/codex.rs
    additions: 40
    deletions: 5
  - file: crates/daemon/src/methods.rs
    additions: 3
    deletions: 0
  - file: crates/daemon/src/runner.rs
    additions: 48
    deletions: 4
  - file: crates/proto/src/ipc.rs
    additions: 22
    deletions: 0
  - file: crates/proto/src/lib.rs
    additions: 78
    deletions: 11
  - file: crates/testkit/src/lib.rs
    additions: 5
    deletions: 0
  - file: crates/ui-egui/src/demo.rs
    additions: 3
    deletions: 2
  - file: crates/ui-egui/src/history_view.rs
    additions: 4
    deletions: 1
  - file: crates/ui-egui/src/task_detail.rs
    additions: 8
    deletions: 1
  - file: crates/ui-egui/src/tasks_screen.rs
    additions: 76
    deletions: 4
  - file: crates/ui-egui/tests/sessions_screen.rs
    additions: 13
    deletions: 1
  - file: crates/ui-egui/tests/task_screen.rs
    additions: 14
    deletions: 1
  - file: docs/ARCHITECTURE.md
    additions: 19
    deletions: 1
  - file: docs/GUIDE.md
    additions: 5
    deletions: 2
diff_snapshot: false
---

## Changed files

- `crates/agents/src/claude.rs` (+21 −3)
- `crates/agents/src/codex.rs` (+5 −1)
- `crates/agents/tests/claude.rs` (+67 −5)
- `crates/agents/tests/codex.rs` (+40 −5)
- `crates/daemon/src/methods.rs` (+3 −0)
- `crates/daemon/src/runner.rs` (+48 −4)
- `crates/proto/src/ipc.rs` (+22 −0)
- `crates/proto/src/lib.rs` (+78 −11)
- `crates/testkit/src/lib.rs` (+5 −0)
- `crates/ui-egui/src/demo.rs` (+3 −2)
- `crates/ui-egui/src/history_view.rs` (+4 −1)
- `crates/ui-egui/src/task_detail.rs` (+8 −1)
- `crates/ui-egui/src/tasks_screen.rs` (+76 −4)
- `crates/ui-egui/tests/sessions_screen.rs` (+13 −1)
- `crates/ui-egui/tests/task_screen.rs` (+14 −1)
- `docs/ARCHITECTURE.md` (+19 −1)
- `docs/GUIDE.md` (+5 −2)

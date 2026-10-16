---
schema_version: 1
iteration: 1
git_base: 1ccc35afa68ca8f451f271006cf26d1c47319cc9
git_head: 1ccc35afa68ca8f451f271006cf26d1c47319cc9
files_changed: 20
captured_at: '2026-10-16T15:44:56.484Z'
stats:
  - file: apps/craftcrew/src/main.rs
    additions: 47
    deletions: 4
  - file: apps/craftcrew/src/session_cmd.rs
    additions: 21
    deletions: 1
  - file: apps/craftcrew/tests/skills.rs
    additions: 43
    deletions: 0
  - file: crates/core/src/db.rs
    additions: 1
    deletions: 0
  - file: crates/core/src/repo/mod.rs
    additions: 2
    deletions: 1
  - file: crates/core/src/repo/sessions.rs
    additions: 19
    deletions: 0
  - file: crates/daemon/src/methods.rs
    additions: 12
    deletions: 0
  - file: crates/daemon/src/runner.rs
    additions: 9
    deletions: 4
  - file: crates/daemon/src/sessions.rs
    additions: 37
    deletions: 1
  - file: crates/daemon/tests/daemon.rs
    additions: 1
    deletions: 0
  - file: crates/proto/src/ipc.rs
    additions: 5
    deletions: 0
  - file: crates/ui-egui/src/demo.rs
    additions: 12
    deletions: 0
  - file: crates/ui-egui/src/lib.rs
    additions: 10
    deletions: 0
  - file: crates/ui-egui/src/sessions_screen.rs
    additions: 88
    deletions: 3
  - file: crates/ui-egui/src/shell.rs
    additions: 2
    deletions: 0
  - file: crates/ui-egui/src/state.rs
    additions: 13
    deletions: 0
  - file: crates/ui-egui/tests/sessions_screen.rs
    additions: 54
    deletions: 0
  - file: docs/ARCHITECTURE.md
    additions: 7
    deletions: 1
  - file: docs/GUIDE.md
    additions: 6
    deletions: 2
  - file: crates/core/src/migrations/008_session_skills.sql
    additions: 3
    deletions: 0
diff_snapshot: false
---

## Changed files

- `apps/craftcrew/src/main.rs` (+47 −4)
- `apps/craftcrew/src/session_cmd.rs` (+21 −1)
- `apps/craftcrew/tests/skills.rs` (+43 −0)
- `crates/core/src/db.rs` (+1 −0)
- `crates/core/src/repo/mod.rs` (+2 −1)
- `crates/core/src/repo/sessions.rs` (+19 −0)
- `crates/daemon/src/methods.rs` (+12 −0)
- `crates/daemon/src/runner.rs` (+9 −4)
- `crates/daemon/src/sessions.rs` (+37 −1)
- `crates/daemon/tests/daemon.rs` (+1 −0)
- `crates/proto/src/ipc.rs` (+5 −0)
- `crates/ui-egui/src/demo.rs` (+12 −0)
- `crates/ui-egui/src/lib.rs` (+10 −0)
- `crates/ui-egui/src/sessions_screen.rs` (+88 −3)
- `crates/ui-egui/src/shell.rs` (+2 −0)
- `crates/ui-egui/src/state.rs` (+13 −0)
- `crates/ui-egui/tests/sessions_screen.rs` (+54 −0)
- `docs/ARCHITECTURE.md` (+7 −1)
- `docs/GUIDE.md` (+6 −2)
- `crates/core/src/migrations/008_session_skills.sql` (+3 −0)

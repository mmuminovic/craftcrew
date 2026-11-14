---
schema_version: 1
iteration: 1
git_base: 41fc46192d4d8655350a6b842c62a31cf1b64f66
git_head: 41fc46192d4d8655350a6b842c62a31cf1b64f66
files_changed: 23
captured_at: '2026-11-14T15:39:50.782Z'
stats:
  - file: crates/core/src/config.rs
    additions: 10
    deletions: 0
  - file: crates/core/src/db.rs
    additions: 5
    deletions: 0
  - file: crates/core/src/journal.rs
    additions: 51
    deletions: 4
  - file: crates/core/src/layout.rs
    additions: 81
    deletions: 2
  - file: crates/core/src/repo/mod.rs
    additions: 5
    deletions: 0
  - file: crates/core/src/runner.rs
    additions: 26
    deletions: 0
  - file: crates/daemon/src/crew.rs
    additions: 7
    deletions: 3
  - file: crates/daemon/src/lib.rs
    additions: 4
    deletions: 0
  - file: crates/daemon/src/methods.rs
    additions: 33
    deletions: 0
  - file: crates/daemon/src/runner.rs
    additions: 28
    deletions: 3
  - file: crates/daemon/src/sessions.rs
    additions: 61
    deletions: 10
  - file: crates/daemon/tests/daemon.rs
    additions: 4
    deletions: 0
  - file: crates/proto/src/ipc.rs
    additions: 72
    deletions: 2
  - file: crates/proto/src/lib.rs
    additions: 60
    deletions: 0
  - file: crates/ui-egui/src/demo.rs
    additions: 1
    deletions: 0
  - file: crates/ui-egui/src/sessions_screen.rs
    additions: 1
    deletions: 0
  - file: docs/GUIDE.md
    additions: 33
    deletions: 0
  - file: apps/craftcrew/tests/phases.rs
    additions: 485
    deletions: 0
  - file: crates/core/src/migrations/017_phased_work.sql
    additions: 41
    deletions: 0
  - file: crates/core/src/prompts/phase.md
    additions: 38
    deletions: 0
  - file: crates/core/src/prompts/planner.md
    additions: 53
    deletions: 0
  - file: crates/core/src/repo/projects.rs
    additions: 223
    deletions: 0
  - file: crates/daemon/src/phases.rs
    additions: 1160
    deletions: 0
diff_snapshot: false
---

## Changed files

- `crates/core/src/config.rs` (+10 −0)
- `crates/core/src/db.rs` (+5 −0)
- `crates/core/src/journal.rs` (+51 −4)
- `crates/core/src/layout.rs` (+81 −2)
- `crates/core/src/repo/mod.rs` (+5 −0)
- `crates/core/src/runner.rs` (+26 −0)
- `crates/daemon/src/crew.rs` (+7 −3)
- `crates/daemon/src/lib.rs` (+4 −0)
- `crates/daemon/src/methods.rs` (+33 −0)
- `crates/daemon/src/runner.rs` (+28 −3)
- `crates/daemon/src/sessions.rs` (+61 −10)
- `crates/daemon/tests/daemon.rs` (+4 −0)
- `crates/proto/src/ipc.rs` (+72 −2)
- `crates/proto/src/lib.rs` (+60 −0)
- `crates/ui-egui/src/demo.rs` (+1 −0)
- `crates/ui-egui/src/sessions_screen.rs` (+1 −0)
- `docs/GUIDE.md` (+33 −0)
- `apps/craftcrew/tests/phases.rs` (+485 −0)
- `crates/core/src/migrations/017_phased_work.sql` (+41 −0)
- `crates/core/src/prompts/phase.md` (+38 −0)
- `crates/core/src/prompts/planner.md` (+53 −0)
- `crates/core/src/repo/projects.rs` (+223 −0)
- `crates/daemon/src/phases.rs` (+1160 −0)

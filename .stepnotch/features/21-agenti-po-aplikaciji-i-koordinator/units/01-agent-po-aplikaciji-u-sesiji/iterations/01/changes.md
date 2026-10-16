---
schema_version: 1
iteration: 1
git_base: 83d6048ba5a8295d357b37cd85f2cc4aa29e30cc
git_head: 83d6048ba5a8295d357b37cd85f2cc4aa29e30cc
files_changed: 16
captured_at: '2026-10-16T21:38:15.664Z'
stats:
  - file: apps/craftcrew/src/main.rs
    additions: 45
    deletions: 4
  - file: apps/craftcrew/src/session_cmd.rs
    additions: 69
    deletions: 4
  - file: apps/craftcrew/tests/sessions.rs
    additions: 90
    deletions: 0
  - file: crates/core/src/db.rs
    additions: 1
    deletions: 0
  - file: crates/core/src/repo/mod.rs
    additions: 2
    deletions: 2
  - file: crates/core/src/repo/sessions.rs
    additions: 17
    deletions: 0
  - file: crates/core/src/runner.rs
    additions: 38
    deletions: 9
  - file: crates/daemon/src/methods.rs
    additions: 11
    deletions: 0
  - file: crates/daemon/src/sessions.rs
    additions: 88
    deletions: 7
  - file: crates/daemon/tests/daemon.rs
    additions: 1
    deletions: 0
  - file: crates/proto/src/ipc.rs
    additions: 46
    deletions: 0
  - file: crates/proto/src/lib.rs
    additions: 14
    deletions: 0
  - file: crates/ui-egui/src/demo.rs
    additions: 2
    deletions: 0
  - file: docs/ARCHITECTURE.md
    additions: 14
    deletions: 0
  - file: docs/GUIDE.md
    additions: 8
    deletions: 0
  - file: crates/core/src/migrations/010_session_mode.sql
    additions: 4
    deletions: 0
diff_snapshot: false
---

## Changed files

- `apps/craftcrew/src/main.rs` (+45 −4)
- `apps/craftcrew/src/session_cmd.rs` (+69 −4)
- `apps/craftcrew/tests/sessions.rs` (+90 −0)
- `crates/core/src/db.rs` (+1 −0)
- `crates/core/src/repo/mod.rs` (+2 −2)
- `crates/core/src/repo/sessions.rs` (+17 −0)
- `crates/core/src/runner.rs` (+38 −9)
- `crates/daemon/src/methods.rs` (+11 −0)
- `crates/daemon/src/sessions.rs` (+88 −7)
- `crates/daemon/tests/daemon.rs` (+1 −0)
- `crates/proto/src/ipc.rs` (+46 −0)
- `crates/proto/src/lib.rs` (+14 −0)
- `crates/ui-egui/src/demo.rs` (+2 −0)
- `docs/ARCHITECTURE.md` (+14 −0)
- `docs/GUIDE.md` (+8 −0)
- `crates/core/src/migrations/010_session_mode.sql` (+4 −0)

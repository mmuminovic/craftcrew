---
schema_version: 1
iteration: 1
git_base: 6ca0977a424e1b2fa2ba0ed13eac4cb156d16cfb
git_head: 6ca0977a424e1b2fa2ba0ed13eac4cb156d16cfb
files_changed: 17
captured_at: '2026-10-18T13:31:15.989Z'
stats:
  - file: apps/craftcrew/src/main.rs
    additions: 59
    deletions: 2
  - file: apps/craftcrew/src/session_cmd.rs
    additions: 36
    deletions: 1
  - file: crates/core/src/db.rs
    additions: 22
    deletions: 0
  - file: crates/core/src/repo/mod.rs
    additions: 2
    deletions: 2
  - file: crates/core/src/repo/sessions.rs
    additions: 21
    deletions: 1
  - file: crates/core/src/runner.rs
    additions: 26
    deletions: 0
  - file: crates/daemon/src/hub.rs
    additions: 5
    deletions: 3
  - file: crates/daemon/src/methods.rs
    additions: 12
    deletions: 0
  - file: crates/daemon/src/narration.rs
    additions: 56
    deletions: 0
  - file: crates/daemon/src/runner.rs
    additions: 4
    deletions: 0
  - file: crates/daemon/src/sessions.rs
    additions: 23
    deletions: 3
  - file: crates/daemon/tests/daemon.rs
    additions: 1
    deletions: 0
  - file: crates/proto/src/ipc.rs
    additions: 6
    deletions: 2
  - file: crates/ui-egui/src/demo.rs
    additions: 1
    deletions: 0
  - file: docs/ARCHITECTURE.md
    additions: 11
    deletions: 0
  - file: apps/craftcrew/tests/session_narrator.rs
    additions: 143
    deletions: 0
  - file: crates/core/src/migrations/012_session_narrator.sql
    additions: 3
    deletions: 0
diff_snapshot: false
---

## Changed files

- `apps/craftcrew/src/main.rs` (+59 −2)
- `apps/craftcrew/src/session_cmd.rs` (+36 −1)
- `crates/core/src/db.rs` (+22 −0)
- `crates/core/src/repo/mod.rs` (+2 −2)
- `crates/core/src/repo/sessions.rs` (+21 −1)
- `crates/core/src/runner.rs` (+26 −0)
- `crates/daemon/src/hub.rs` (+5 −3)
- `crates/daemon/src/methods.rs` (+12 −0)
- `crates/daemon/src/narration.rs` (+56 −0)
- `crates/daemon/src/runner.rs` (+4 −0)
- `crates/daemon/src/sessions.rs` (+23 −3)
- `crates/daemon/tests/daemon.rs` (+1 −0)
- `crates/proto/src/ipc.rs` (+6 −2)
- `crates/ui-egui/src/demo.rs` (+1 −0)
- `docs/ARCHITECTURE.md` (+11 −0)
- `apps/craftcrew/tests/session_narrator.rs` (+143 −0)
- `crates/core/src/migrations/012_session_narrator.sql` (+3 −0)

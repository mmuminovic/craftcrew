---
schema_version: 1
iteration: 1
git_base: 94254d9c358347e6dc43c675bb1a77601c6ed1f5
git_head: 94254d9c358347e6dc43c675bb1a77601c6ed1f5
files_changed: 26
captured_at: '2026-10-16T21:55:44.934Z'
stats:
  - file: apps/craftcrew/tests/sessions.rs
    additions: 1
    deletions: 10
  - file: crates/core/src/config.rs
    additions: 9
    deletions: 1
  - file: crates/core/src/db.rs
    additions: 6
    deletions: 1
  - file: crates/core/src/hub.rs
    additions: 16
    deletions: 1
  - file: crates/core/src/journal.rs
    additions: 23
    deletions: 2
  - file: crates/core/src/repo/mod.rs
    additions: 1
    deletions: 1
  - file: crates/core/src/repo/tasks.rs
    additions: 28
    deletions: 1
  - file: crates/core/src/runner.rs
    additions: 7
    deletions: 0
  - file: crates/daemon/src/lib.rs
    additions: 4
    deletions: 0
  - file: crates/daemon/src/runner.rs
    additions: 26
    deletions: 5
  - file: crates/daemon/src/sessions.rs
    additions: 225
    deletions: 53
  - file: crates/proto/src/ipc.rs
    additions: 10
    deletions: 0
  - file: crates/testkit/fixtures/README.md
    additions: 1
    deletions: 0
  - file: crates/testkit/src/fake_agent_run.rs
    additions: 42
    deletions: 2
  - file: crates/ui-egui/src/demo.rs
    additions: 2
    deletions: 0
  - file: crates/ui-egui/src/history_view.rs
    additions: 2
    deletions: 0
  - file: crates/ui-egui/src/notify.rs
    additions: 2
    deletions: 0
  - file: crates/ui-egui/src/state.rs
    additions: 2
    deletions: 0
  - file: crates/ui-egui/tests/link.rs
    additions: 2
    deletions: 0
  - file: crates/ui-egui/tests/window.rs
    additions: 2
    deletions: 0
  - file: docs/ARCHITECTURE.md
    additions: 38
    deletions: 4
  - file: docs/GUIDE.md
    additions: 10
    deletions: 2
  - file: apps/craftcrew/tests/crew.rs
    additions: 317
    deletions: 0
  - file: crates/core/src/migrations/011_crew_roles.sql
    additions: 9
    deletions: 0
  - file: crates/core/src/prompts/coordinator.md
    additions: 35
    deletions: 0
  - file: crates/daemon/src/crew.rs
    additions: 622
    deletions: 0
diff_snapshot: false
---

## Changed files

- `apps/craftcrew/tests/sessions.rs` (+1 −10)
- `crates/core/src/config.rs` (+9 −1)
- `crates/core/src/db.rs` (+6 −1)
- `crates/core/src/hub.rs` (+16 −1)
- `crates/core/src/journal.rs` (+23 −2)
- `crates/core/src/repo/mod.rs` (+1 −1)
- `crates/core/src/repo/tasks.rs` (+28 −1)
- `crates/core/src/runner.rs` (+7 −0)
- `crates/daemon/src/lib.rs` (+4 −0)
- `crates/daemon/src/runner.rs` (+26 −5)
- `crates/daemon/src/sessions.rs` (+225 −53)
- `crates/proto/src/ipc.rs` (+10 −0)
- `crates/testkit/fixtures/README.md` (+1 −0)
- `crates/testkit/src/fake_agent_run.rs` (+42 −2)
- `crates/ui-egui/src/demo.rs` (+2 −0)
- `crates/ui-egui/src/history_view.rs` (+2 −0)
- `crates/ui-egui/src/notify.rs` (+2 −0)
- `crates/ui-egui/src/state.rs` (+2 −0)
- `crates/ui-egui/tests/link.rs` (+2 −0)
- `crates/ui-egui/tests/window.rs` (+2 −0)
- `docs/ARCHITECTURE.md` (+38 −4)
- `docs/GUIDE.md` (+10 −2)
- `apps/craftcrew/tests/crew.rs` (+317 −0)
- `crates/core/src/migrations/011_crew_roles.sql` (+9 −0)
- `crates/core/src/prompts/coordinator.md` (+35 −0)
- `crates/daemon/src/crew.rs` (+622 −0)

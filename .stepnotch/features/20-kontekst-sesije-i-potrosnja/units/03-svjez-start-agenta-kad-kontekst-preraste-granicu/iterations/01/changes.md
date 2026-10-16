---
schema_version: 1
iteration: 1
git_base: 65ddfcd0d1fbd5f0fc77a51de9f54e7f238ec6db
git_head: 65ddfcd0d1fbd5f0fc77a51de9f54e7f238ec6db
files_changed: 29
captured_at: '2026-10-16T21:14:36.056Z'
stats:
  - file: apps/craftcrew/src/main.rs
    additions: 8
    deletions: 3
  - file: apps/craftcrew/tests/sessions.rs
    additions: 52
    deletions: 1
  - file: crates/core/src/config.rs
    additions: 26
    deletions: 0
  - file: crates/core/src/db.rs
    additions: 15
    deletions: 0
  - file: crates/core/src/journal.rs
    additions: 1
    deletions: 0
  - file: crates/core/src/repo/mod.rs
    additions: 3
    deletions: 1
  - file: crates/core/src/repo/tasks.rs
    additions: 28
    deletions: 2
  - file: crates/core/src/runner.rs
    additions: 21
    deletions: 8
  - file: crates/daemon/src/runner.rs
    additions: 1
    deletions: 0
  - file: crates/daemon/src/sessions.rs
    additions: 44
    deletions: 7
  - file: crates/proto/src/ipc.rs
    additions: 5
    deletions: 0
  - file: crates/testkit/fixtures/README.md
    additions: 2
    deletions: 0
  - file: crates/testkit/tests/agent_fixtures.rs
    additions: 4
    deletions: 2
  - file: crates/ui-egui/src/demo.rs
    additions: 1
    deletions: 0
  - file: crates/ui-egui/src/history_view.rs
    additions: 1
    deletions: 0
  - file: crates/ui-egui/src/link.rs
    additions: 1
    deletions: 0
  - file: crates/ui-egui/src/notify.rs
    additions: 1
    deletions: 0
  - file: crates/ui-egui/src/prompt_bar.rs
    additions: 11
    deletions: 0
  - file: crates/ui-egui/src/sessions_screen.rs
    additions: 57
    deletions: 5
  - file: crates/ui-egui/src/settings_screen.rs
    additions: 11
    deletions: 0
  - file: crates/ui-egui/src/state.rs
    additions: 20
    deletions: 1
  - file: crates/ui-egui/tests/link.rs
    additions: 1
    deletions: 0
  - file: crates/ui-egui/tests/sessions_screen.rs
    additions: 62
    deletions: 0
  - file: crates/ui-egui/tests/settings_screen.rs
    additions: 6
    deletions: 0
  - file: crates/ui-egui/tests/window.rs
    additions: 1
    deletions: 0
  - file: docs/ARCHITECTURE.md
    additions: 11
    deletions: 0
  - file: docs/GUIDE.md
    additions: 12
    deletions: 0
  - file: crates/core/src/migrations/009_fresh_start.sql
    additions: 4
    deletions: 0
  - file: crates/testkit/fixtures/claude/big-context.jsonl
    additions: 4
    deletions: 0
diff_snapshot: false
---

## Changed files

- `apps/craftcrew/src/main.rs` (+8 −3)
- `apps/craftcrew/tests/sessions.rs` (+52 −1)
- `crates/core/src/config.rs` (+26 −0)
- `crates/core/src/db.rs` (+15 −0)
- `crates/core/src/journal.rs` (+1 −0)
- `crates/core/src/repo/mod.rs` (+3 −1)
- `crates/core/src/repo/tasks.rs` (+28 −2)
- `crates/core/src/runner.rs` (+21 −8)
- `crates/daemon/src/runner.rs` (+1 −0)
- `crates/daemon/src/sessions.rs` (+44 −7)
- `crates/proto/src/ipc.rs` (+5 −0)
- `crates/testkit/fixtures/README.md` (+2 −0)
- `crates/testkit/tests/agent_fixtures.rs` (+4 −2)
- `crates/ui-egui/src/demo.rs` (+1 −0)
- `crates/ui-egui/src/history_view.rs` (+1 −0)
- `crates/ui-egui/src/link.rs` (+1 −0)
- `crates/ui-egui/src/notify.rs` (+1 −0)
- `crates/ui-egui/src/prompt_bar.rs` (+11 −0)
- `crates/ui-egui/src/sessions_screen.rs` (+57 −5)
- `crates/ui-egui/src/settings_screen.rs` (+11 −0)
- `crates/ui-egui/src/state.rs` (+20 −1)
- `crates/ui-egui/tests/link.rs` (+1 −0)
- `crates/ui-egui/tests/sessions_screen.rs` (+62 −0)
- `crates/ui-egui/tests/settings_screen.rs` (+6 −0)
- `crates/ui-egui/tests/window.rs` (+1 −0)
- `docs/ARCHITECTURE.md` (+11 −0)
- `docs/GUIDE.md` (+12 −0)
- `crates/core/src/migrations/009_fresh_start.sql` (+4 −0)
- `crates/testkit/fixtures/claude/big-context.jsonl` (+4 −0)

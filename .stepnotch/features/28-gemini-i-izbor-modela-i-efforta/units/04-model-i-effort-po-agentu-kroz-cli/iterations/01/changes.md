---
schema_version: 1
iteration: 1
git_base: ab3cb307c0e7ff8fb96356819ae4d61d923f445b
git_head: ab3cb307c0e7ff8fb96356819ae4d61d923f445b
files_changed: 32
captured_at: '2026-10-21T06:12:09.619Z'
stats:
  - file: apps/craftcrew/src/main.rs
    additions: 37
    deletions: 14
  - file: apps/craftcrew/src/mcp_control.rs
    additions: 26
    deletions: 5
  - file: apps/craftcrew/src/run.rs
    additions: 52
    deletions: 4
  - file: apps/craftcrew/src/session_cmd.rs
    additions: 3
    deletions: 0
  - file: apps/craftcrew/src/tasks_cmd.rs
    additions: 5
    deletions: 3
  - file: apps/craftcrew/tests/both.rs
    additions: 87
    deletions: 0
  - file: apps/craftcrew/tests/runner.rs
    additions: 1
    deletions: 1
  - file: apps/craftcrew/tests/sessions.rs
    additions: 55
    deletions: 0
  - file: crates/agents/src/adapter.rs
    additions: 39
    deletions: 0
  - file: crates/agents/src/claude.rs
    additions: 6
    deletions: 2
  - file: crates/agents/src/codex.rs
    additions: 9
    deletions: 2
  - file: crates/agents/src/gemini.rs
    additions: 8
    deletions: 1
  - file: crates/agents/src/models.rs
    additions: 70
    deletions: 1
  - file: crates/core/src/config.rs
    additions: 88
    deletions: 1
  - file: crates/core/src/db.rs
    additions: 3
    deletions: 2
  - file: crates/core/src/journal.rs
    additions: 1
    deletions: 0
  - file: crates/core/src/repo/tasks.rs
    additions: 10
    deletions: 5
  - file: crates/core/src/runner.rs
    additions: 99
    deletions: 4
  - file: crates/daemon/src/agent_models.rs
    additions: 24
    deletions: 0
  - file: crates/daemon/src/crew.rs
    additions: 5
    deletions: 0
  - file: crates/daemon/src/methods.rs
    additions: 31
    deletions: 5
  - file: crates/daemon/src/recipes.rs
    additions: 1
    deletions: 0
  - file: crates/daemon/src/runner.rs
    additions: 17
    deletions: 4
  - file: crates/daemon/src/sessions.rs
    additions: 22
    deletions: 5
  - file: crates/daemon/src/transfer.rs
    additions: 1
    deletions: 0
  - file: crates/proto/src/ipc.rs
    additions: 35
    deletions: 0
  - file: crates/ui-egui/src/demo.rs
    additions: 2
    deletions: 0
  - file: crates/ui-egui/src/sessions_screen.rs
    additions: 4
    deletions: 1
  - file: crates/ui-egui/tests/sessions_screen.rs
    additions: 1
    deletions: 1
  - file: docs/ARCHITECTURE.md
    additions: 35
    deletions: 5
  - file: docs/GUIDE.md
    additions: 2
    deletions: 0
  - file: crates/core/src/migrations/014_task_effort.sql
    additions: 3
    deletions: 0
diff_snapshot: false
---

## Changed files

- `apps/craftcrew/src/main.rs` (+37 −14)
- `apps/craftcrew/src/mcp_control.rs` (+26 −5)
- `apps/craftcrew/src/run.rs` (+52 −4)
- `apps/craftcrew/src/session_cmd.rs` (+3 −0)
- `apps/craftcrew/src/tasks_cmd.rs` (+5 −3)
- `apps/craftcrew/tests/both.rs` (+87 −0)
- `apps/craftcrew/tests/runner.rs` (+1 −1)
- `apps/craftcrew/tests/sessions.rs` (+55 −0)
- `crates/agents/src/adapter.rs` (+39 −0)
- `crates/agents/src/claude.rs` (+6 −2)
- `crates/agents/src/codex.rs` (+9 −2)
- `crates/agents/src/gemini.rs` (+8 −1)
- `crates/agents/src/models.rs` (+70 −1)
- `crates/core/src/config.rs` (+88 −1)
- `crates/core/src/db.rs` (+3 −2)
- `crates/core/src/journal.rs` (+1 −0)
- `crates/core/src/repo/tasks.rs` (+10 −5)
- `crates/core/src/runner.rs` (+99 −4)
- `crates/daemon/src/agent_models.rs` (+24 −0)
- `crates/daemon/src/crew.rs` (+5 −0)
- `crates/daemon/src/methods.rs` (+31 −5)
- `crates/daemon/src/recipes.rs` (+1 −0)
- `crates/daemon/src/runner.rs` (+17 −4)
- `crates/daemon/src/sessions.rs` (+22 −5)
- `crates/daemon/src/transfer.rs` (+1 −0)
- `crates/proto/src/ipc.rs` (+35 −0)
- `crates/ui-egui/src/demo.rs` (+2 −0)
- `crates/ui-egui/src/sessions_screen.rs` (+4 −1)
- `crates/ui-egui/tests/sessions_screen.rs` (+1 −1)
- `docs/ARCHITECTURE.md` (+35 −5)
- `docs/GUIDE.md` (+2 −0)
- `crates/core/src/migrations/014_task_effort.sql` (+3 −0)

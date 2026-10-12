---
schema_version: 1
iteration: 1
git_base: 6247ce11cd24de3dead88e240f6cafa2ff783743
git_head: 6247ce11cd24de3dead88e240f6cafa2ff783743
files_changed: 20
captured_at: '2026-10-12T16:46:06.627Z'
stats:
  - file: apps/ork/tests/approvals.rs
    additions: 2
    deletions: 0
  - file: apps/ork/tests/hub.rs
    additions: 4
    deletions: 0
  - file: apps/ork/tests/official_mcp.rs
    additions: 4
    deletions: 0
  - file: crates/agents/src/lib.rs
    additions: 1
    deletions: 1
  - file: crates/agents/src/run.rs
    additions: 27
    deletions: 5
  - file: crates/core/src/db.rs
    additions: 5
    deletions: 1
  - file: crates/core/src/lib.rs
    additions: 1
    deletions: 0
  - file: crates/core/src/repo/mod.rs
    additions: 2
    deletions: 2
  - file: crates/core/src/repo/tasks.rs
    additions: 21
    deletions: 1
  - file: crates/daemon/src/approvals.rs
    additions: 16
    deletions: 1
  - file: crates/daemon/src/lib.rs
    additions: 15
    deletions: 2
  - file: crates/daemon/src/methods.rs
    additions: 60
    deletions: 0
  - file: crates/daemon/tests/daemon.rs
    additions: 6
    deletions: 0
  - file: crates/proto/src/ipc.rs
    additions: 19
    deletions: 0
  - file: crates/testkit/src/fake_agent_run.rs
    additions: 7
    deletions: 1
  - file: apps/ork/tests/runner.rs
    additions: 280
    deletions: 0
  - file: crates/core/src/migrations/003_task_options.sql
    additions: 4
    deletions: 0
  - file: crates/core/src/prompts/agent.md
    additions: 28
    deletions: 0
  - file: crates/core/src/runner.rs
    additions: 296
    deletions: 0
  - file: crates/daemon/src/runner.rs
    additions: 466
    deletions: 0
diff_snapshot: false
---

## Changed files

- `apps/ork/tests/approvals.rs` (+2 −0)
- `apps/ork/tests/hub.rs` (+4 −0)
- `apps/ork/tests/official_mcp.rs` (+4 −0)
- `crates/agents/src/lib.rs` (+1 −1)
- `crates/agents/src/run.rs` (+27 −5)
- `crates/core/src/db.rs` (+5 −1)
- `crates/core/src/lib.rs` (+1 −0)
- `crates/core/src/repo/mod.rs` (+2 −2)
- `crates/core/src/repo/tasks.rs` (+21 −1)
- `crates/daemon/src/approvals.rs` (+16 −1)
- `crates/daemon/src/lib.rs` (+15 −2)
- `crates/daemon/src/methods.rs` (+60 −0)
- `crates/daemon/tests/daemon.rs` (+6 −0)
- `crates/proto/src/ipc.rs` (+19 −0)
- `crates/testkit/src/fake_agent_run.rs` (+7 −1)
- `apps/ork/tests/runner.rs` (+280 −0)
- `crates/core/src/migrations/003_task_options.sql` (+4 −0)
- `crates/core/src/prompts/agent.md` (+28 −0)
- `crates/core/src/runner.rs` (+296 −0)
- `crates/daemon/src/runner.rs` (+466 −0)

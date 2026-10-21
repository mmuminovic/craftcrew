---
schema_version: 1
iteration: 1
git_base: f2c6ecea5cf13618b147568325802b5216094395
git_head: f2c6ecea5cf13618b147568325802b5216094395
files_changed: 22
captured_at: '2026-10-21T00:07:20.460Z'
stats:
  - file: apps/craftcrew/src/main.rs
    additions: 24
    deletions: 15
  - file: apps/craftcrew/src/mcp_control.rs
    additions: 2
    deletions: 2
  - file: apps/craftcrew/tests/both.rs
    additions: 1
    deletions: 1
  - file: crates/agents/src/auth.rs
    additions: 11
    deletions: 5
  - file: crates/agents/src/gemini.rs
    additions: 158
    deletions: 6
  - file: crates/agents/src/permissions.rs
    additions: 9
    deletions: 9
  - file: crates/agents/src/run.rs
    additions: 4
    deletions: 2
  - file: crates/agents/tests/permissions.rs
    additions: 2
    deletions: 2
  - file: crates/core/src/config.rs
    additions: 8
    deletions: 3
  - file: crates/core/src/skills.rs
    additions: 27
    deletions: 2
  - file: crates/daemon/src/doctor.rs
    additions: 1
    deletions: 0
  - file: crates/daemon/src/runner.rs
    additions: 24
    deletions: 7
  - file: crates/proto/src/ipc.rs
    additions: 5
    deletions: 1
  - file: crates/ui-egui/src/prompt_bar.rs
    additions: 1
    deletions: 1
  - file: crates/ui-egui/src/settings_screen.rs
    additions: 17
    deletions: 6
  - file: crates/ui-egui/src/state.rs
    additions: 2
    deletions: 0
  - file: crates/ui-egui/tests/prompt_bar.rs
    additions: 5
    deletions: 1
  - file: crates/ui-egui/tests/settings_screen.rs
    additions: 7
    deletions: 1
  - file: crates/ui-egui/tests/window.rs
    additions: 1
    deletions: 0
  - file: docs/ARCHITECTURE.md
    additions: 31
    deletions: 11
  - file: docs/GUIDE.md
    additions: 31
    deletions: 20
  - file: apps/craftcrew/tests/gemini.rs
    additions: 220
    deletions: 0
diff_snapshot: false
---

## Changed files

- `apps/craftcrew/src/main.rs` (+24 −15)
- `apps/craftcrew/src/mcp_control.rs` (+2 −2)
- `apps/craftcrew/tests/both.rs` (+1 −1)
- `crates/agents/src/auth.rs` (+11 −5)
- `crates/agents/src/gemini.rs` (+158 −6)
- `crates/agents/src/permissions.rs` (+9 −9)
- `crates/agents/src/run.rs` (+4 −2)
- `crates/agents/tests/permissions.rs` (+2 −2)
- `crates/core/src/config.rs` (+8 −3)
- `crates/core/src/skills.rs` (+27 −2)
- `crates/daemon/src/doctor.rs` (+1 −0)
- `crates/daemon/src/runner.rs` (+24 −7)
- `crates/proto/src/ipc.rs` (+5 −1)
- `crates/ui-egui/src/prompt_bar.rs` (+1 −1)
- `crates/ui-egui/src/settings_screen.rs` (+17 −6)
- `crates/ui-egui/src/state.rs` (+2 −0)
- `crates/ui-egui/tests/prompt_bar.rs` (+5 −1)
- `crates/ui-egui/tests/settings_screen.rs` (+7 −1)
- `crates/ui-egui/tests/window.rs` (+1 −0)
- `docs/ARCHITECTURE.md` (+31 −11)
- `docs/GUIDE.md` (+31 −20)
- `apps/craftcrew/tests/gemini.rs` (+220 −0)

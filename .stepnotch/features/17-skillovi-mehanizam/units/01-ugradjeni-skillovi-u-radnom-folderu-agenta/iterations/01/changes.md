---
schema_version: 1
iteration: 1
git_base: 46cc58dc5ef681dc05fd8f7841693bb159080431
git_head: 46cc58dc5ef681dc05fd8f7841693bb159080431
files_changed: 20
captured_at: '2026-10-16T15:39:05.326Z'
stats:
  - file: crates/agents/src/claude.rs
    additions: 1
    deletions: 0
  - file: crates/agents/src/permissions.rs
    additions: 19
    deletions: 11
  - file: crates/core/src/config.rs
    additions: 17
    deletions: 0
  - file: crates/core/src/lib.rs
    additions: 2
    deletions: 1
  - file: crates/core/src/paths.rs
    additions: 5
    deletions: 2
  - file: crates/core/src/prompts/agent.md
    additions: 2
    deletions: 1
  - file: crates/daemon/src/methods.rs
    additions: 1
    deletions: 0
  - file: crates/daemon/src/runner.rs
    additions: 33
    deletions: 0
  - file: crates/daemon/tests/daemon.rs
    additions: 1
    deletions: 0
  - file: crates/proto/src/ipc.rs
    additions: 12
    deletions: 0
  - file: crates/ui-egui/src/link.rs
    additions: 4
    deletions: 2
  - file: crates/ui-egui/src/settings_screen.rs
    additions: 40
    deletions: 0
  - file: crates/ui-egui/src/state.rs
    additions: 6
    deletions: 2
  - file: crates/ui-egui/tests/settings_screen.rs
    additions: 13
    deletions: 0
  - file: docs/ARCHITECTURE.md
    additions: 29
    deletions: 5
  - file: docs/GUIDE.md
    additions: 30
    deletions: 0
  - file: apps/craftcrew/tests/skills.rs
    additions: 98
    deletions: 0
  - file: crates/core/src/skills.rs
    additions: 388
    deletions: 0
  - file: skills/README.md
    additions: 25
    deletions: 0
  - file: skills/craftcrew-basics/SKILL.md
    additions: 39
    deletions: 0
diff_snapshot: false
---

## Changed files

- `crates/agents/src/claude.rs` (+1 −0)
- `crates/agents/src/permissions.rs` (+19 −11)
- `crates/core/src/config.rs` (+17 −0)
- `crates/core/src/lib.rs` (+2 −1)
- `crates/core/src/paths.rs` (+5 −2)
- `crates/core/src/prompts/agent.md` (+2 −1)
- `crates/daemon/src/methods.rs` (+1 −0)
- `crates/daemon/src/runner.rs` (+33 −0)
- `crates/daemon/tests/daemon.rs` (+1 −0)
- `crates/proto/src/ipc.rs` (+12 −0)
- `crates/ui-egui/src/link.rs` (+4 −2)
- `crates/ui-egui/src/settings_screen.rs` (+40 −0)
- `crates/ui-egui/src/state.rs` (+6 −2)
- `crates/ui-egui/tests/settings_screen.rs` (+13 −0)
- `docs/ARCHITECTURE.md` (+29 −5)
- `docs/GUIDE.md` (+30 −0)
- `apps/craftcrew/tests/skills.rs` (+98 −0)
- `crates/core/src/skills.rs` (+388 −0)
- `skills/README.md` (+25 −0)
- `skills/craftcrew-basics/SKILL.md` (+39 −0)

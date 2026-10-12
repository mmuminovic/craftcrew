---
schema_version: 1
iteration: 1
git_base: ea81b110c435456f363e4987415b4c4b6a6ea505
git_head: ea81b110c435456f363e4987415b4c4b6a6ea505
files_changed: 21
captured_at: '2026-10-12T19:12:09.232Z'
stats:
  - file: Cargo.lock
    additions: 49
    deletions: 0
  - file: Cargo.toml
    additions: 2
    deletions: 0
  - file: apps/orkestar/Cargo.toml
    additions: 1
    deletions: 0
  - file: apps/orkestar/src/main.rs
    additions: 9
    deletions: 0
  - file: crates/core/src/config.rs
    additions: 7
    deletions: 1
  - file: crates/ui-egui/src/apps_screen.rs
    additions: 36
    deletions: 2
  - file: crates/ui-egui/src/demo.rs
    additions: 15
    deletions: 0
  - file: crates/ui-egui/src/lib.rs
    additions: 67
    deletions: 1
  - file: crates/ui-egui/src/link.rs
    additions: 1
    deletions: 0
  - file: crates/ui-egui/src/settings_screen.rs
    additions: 12
    deletions: 0
  - file: crates/ui-egui/src/shell.rs
    additions: 9
    deletions: 7
  - file: crates/ui-egui/src/state.rs
    additions: 17
    deletions: 2
  - file: crates/ui-egui/src/tasks_screen.rs
    additions: 4
    deletions: 1
  - file: crates/ui-egui/tests/apps_screen.rs
    additions: 2
    deletions: 2
  - file: crates/ui-egui/tests/prompt_bar.rs
    additions: 1
    deletions: 1
  - file: crates/ui-egui/tests/task_screen.rs
    additions: 2
    deletions: 1
  - file: crates/ui-egui/tests/window.rs
    additions: 12
    deletions: 1
  - file: crates/ui-egui/src/audit_screen.rs
    additions: 208
    deletions: 0
  - file: crates/ui-egui/src/danger_badge.rs
    additions: 48
    deletions: 0
  - file: crates/ui-egui/src/notify.rs
    additions: 155
    deletions: 0
  - file: crates/ui-egui/tests/safety.rs
    additions: 200
    deletions: 0
diff_snapshot: false
---

## Changed files

- `Cargo.lock` (+49 −0)
- `Cargo.toml` (+2 −0)
- `apps/orkestar/Cargo.toml` (+1 −0)
- `apps/orkestar/src/main.rs` (+9 −0)
- `crates/core/src/config.rs` (+7 −1)
- `crates/ui-egui/src/apps_screen.rs` (+36 −2)
- `crates/ui-egui/src/demo.rs` (+15 −0)
- `crates/ui-egui/src/lib.rs` (+67 −1)
- `crates/ui-egui/src/link.rs` (+1 −0)
- `crates/ui-egui/src/settings_screen.rs` (+12 −0)
- `crates/ui-egui/src/shell.rs` (+9 −7)
- `crates/ui-egui/src/state.rs` (+17 −2)
- `crates/ui-egui/src/tasks_screen.rs` (+4 −1)
- `crates/ui-egui/tests/apps_screen.rs` (+2 −2)
- `crates/ui-egui/tests/prompt_bar.rs` (+1 −1)
- `crates/ui-egui/tests/task_screen.rs` (+2 −1)
- `crates/ui-egui/tests/window.rs` (+12 −1)
- `crates/ui-egui/src/audit_screen.rs` (+208 −0)
- `crates/ui-egui/src/danger_badge.rs` (+48 −0)
- `crates/ui-egui/src/notify.rs` (+155 −0)
- `crates/ui-egui/tests/safety.rs` (+200 −0)

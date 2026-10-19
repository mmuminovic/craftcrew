---
schema_version: 1
iteration: 1
git_base: 998aa3e4725537ce8bfe6ea5247c1424814ae073
git_head: 998aa3e4725537ce8bfe6ea5247c1424814ae073
files_changed: 21
captured_at: '2026-10-19T01:45:42.895Z'
stats:
  - file: apps/craftcrew/src/main.rs
    additions: 48
    deletions: 0
  - file: crates/core/src/config.rs
    additions: 25
    deletions: 1
  - file: crates/core/src/paths.rs
    additions: 7
    deletions: 2
  - file: crates/craft/src/install.rs
    additions: 43
    deletions: 22
  - file: crates/craft/src/lib.rs
    additions: 2
    deletions: 0
  - file: crates/craft/src/scan.rs
    additions: 14
    deletions: 2
  - file: crates/craft/tests/install.rs
    additions: 2
    deletions: 0
  - file: crates/craft/tests/install_portable.rs
    additions: 2
    deletions: 0
  - file: crates/daemon/src/install.rs
    additions: 38
    deletions: 4
  - file: crates/daemon/src/methods.rs
    additions: 9
    deletions: 3
  - file: crates/proto/src/ipc.rs
    additions: 14
    deletions: 0
  - file: crates/proto/src/lib.rs
    additions: 15
    deletions: 0
  - file: crates/testkit/src/bundle.rs
    additions: 45
    deletions: 0
  - file: crates/testkit/src/lib.rs
    additions: 2
    deletions: 2
  - file: crates/ui-egui/src/state.rs
    additions: 1
    deletions: 0
  - file: crates/ui-egui/src/updates_screen.rs
    additions: 2
    deletions: 0
  - file: docs/APPS.md
    additions: 14
    deletions: 0
  - file: docs/ARCHITECTURE.md
    additions: 4
    deletions: 1
  - file: apps/craftcrew/tests/build.rs
    additions: 35
    deletions: 0
  - file: crates/craft/src/source.rs
    additions: 281
    deletions: 0
  - file: crates/craft/tests/source_build.rs
    additions: 180
    deletions: 0
diff_snapshot: false
---

## Changed files

- `apps/craftcrew/src/main.rs` (+48 −0)
- `crates/core/src/config.rs` (+25 −1)
- `crates/core/src/paths.rs` (+7 −2)
- `crates/craft/src/install.rs` (+43 −22)
- `crates/craft/src/lib.rs` (+2 −0)
- `crates/craft/src/scan.rs` (+14 −2)
- `crates/craft/tests/install.rs` (+2 −0)
- `crates/craft/tests/install_portable.rs` (+2 −0)
- `crates/daemon/src/install.rs` (+38 −4)
- `crates/daemon/src/methods.rs` (+9 −3)
- `crates/proto/src/ipc.rs` (+14 −0)
- `crates/proto/src/lib.rs` (+15 −0)
- `crates/testkit/src/bundle.rs` (+45 −0)
- `crates/testkit/src/lib.rs` (+2 −2)
- `crates/ui-egui/src/state.rs` (+1 −0)
- `crates/ui-egui/src/updates_screen.rs` (+2 −0)
- `docs/APPS.md` (+14 −0)
- `docs/ARCHITECTURE.md` (+4 −1)
- `apps/craftcrew/tests/build.rs` (+35 −0)
- `crates/craft/src/source.rs` (+281 −0)
- `crates/craft/tests/source_build.rs` (+180 −0)

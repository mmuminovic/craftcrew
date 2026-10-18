---
schema_version: 1
iteration: 1
git_base: 30befbb6505946b1438fe3cd41f4db69d75aadfb
git_head: 30befbb6505946b1438fe3cd41f4db69d75aadfb
files_changed: 18
captured_at: '2026-10-18T11:18:07.479Z'
stats:
  - file: Cargo.lock
    additions: 1
    deletions: 0
  - file: apps/craftcrew/src/main.rs
    additions: 198
    deletions: 1
  - file: apps/craftcrew/tests/common/mod.rs
    additions: 8
    deletions: 2
  - file: crates/daemon/Cargo.toml
    additions: 1
    deletions: 0
  - file: crates/daemon/src/doctor.rs
    additions: 3
    deletions: 2
  - file: crates/daemon/src/lib.rs
    additions: 5
    deletions: 0
  - file: crates/daemon/src/methods.rs
    additions: 58
    deletions: 0
  - file: crates/daemon/tests/daemon.rs
    additions: 9
    deletions: 0
  - file: crates/proto/src/ipc.rs
    additions: 115
    deletions: 1
  - file: crates/testkit/src/bundle.rs
    additions: 16
    deletions: 0
  - file: crates/testkit/src/fake_tts.rs
    additions: 5
    deletions: 0
  - file: crates/testkit/src/lib.rs
    additions: 1
    deletions: 1
  - file: crates/ui-egui/src/state.rs
    additions: 1
    deletions: 0
  - file: crates/ui-egui/tests/window.rs
    additions: 1
    deletions: 0
  - file: docs/ARCHITECTURE.md
    additions: 23
    deletions: 1
  - file: apps/craftcrew/src/tts_cmd.rs
    additions: 255
    deletions: 0
  - file: apps/craftcrew/tests/tts.rs
    additions: 279
    deletions: 0
  - file: crates/daemon/src/narration.rs
    additions: 629
    deletions: 0
diff_snapshot: false
---

## Changed files

- `Cargo.lock` (+1 −0)
- `apps/craftcrew/src/main.rs` (+198 −1)
- `apps/craftcrew/tests/common/mod.rs` (+8 −2)
- `crates/daemon/Cargo.toml` (+1 −0)
- `crates/daemon/src/doctor.rs` (+3 −2)
- `crates/daemon/src/lib.rs` (+5 −0)
- `crates/daemon/src/methods.rs` (+58 −0)
- `crates/daemon/tests/daemon.rs` (+9 −0)
- `crates/proto/src/ipc.rs` (+115 −1)
- `crates/testkit/src/bundle.rs` (+16 −0)
- `crates/testkit/src/fake_tts.rs` (+5 −0)
- `crates/testkit/src/lib.rs` (+1 −1)
- `crates/ui-egui/src/state.rs` (+1 −0)
- `crates/ui-egui/tests/window.rs` (+1 −0)
- `docs/ARCHITECTURE.md` (+23 −1)
- `apps/craftcrew/src/tts_cmd.rs` (+255 −0)
- `apps/craftcrew/tests/tts.rs` (+279 −0)
- `crates/daemon/src/narration.rs` (+629 −0)

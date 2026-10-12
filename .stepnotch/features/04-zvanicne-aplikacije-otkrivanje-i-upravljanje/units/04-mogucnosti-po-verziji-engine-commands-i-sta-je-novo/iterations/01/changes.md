---
schema_version: 1
iteration: 1
git_base: 9484616ee6a618b31cf493c40f4aef3724c3bc1e
git_head: 9484616ee6a618b31cf493c40f4aef3724c3bc1e
files_changed: 23
captured_at: '2026-10-12T13:07:30.326Z'
stats:
  - file: apps/ork/src/main.rs
    additions: 150
    deletions: 2
  - file: apps/ork/tests/app.rs
    additions: 2
    deletions: 1
  - file: crates/core/src/lib.rs
    additions: 1
    deletions: 0
  - file: crates/craft/src/control.rs
    additions: 10
    deletions: 1
  - file: crates/craft/src/lib.rs
    additions: 1
    deletions: 0
  - file: crates/craft/tests/control.rs
    additions: 1
    deletions: 0
  - file: crates/daemon/src/app_calls.rs
    additions: 34
    deletions: 43
  - file: crates/daemon/src/lib.rs
    additions: 1
    deletions: 0
  - file: crates/daemon/src/methods.rs
    additions: 26
    deletions: 0
  - file: crates/daemon/tests/daemon.rs
    additions: 2
    deletions: 0
  - file: crates/proto/src/ipc.rs
    additions: 58
    deletions: 1
  - file: crates/proto/src/lib.rs
    additions: 59
    deletions: 0
  - file: crates/testkit/src/bundle.rs
    additions: 20
    deletions: 1
  - file: crates/testkit/src/fake_craft/mod.rs
    additions: 15
    deletions: 0
  - file: crates/testkit/src/fake_craft/server.rs
    additions: 3
    deletions: 1
  - file: crates/testkit/src/lib.rs
    additions: 1
    deletions: 1
  - file: docs/APLIKACIJE.md
    additions: 29
    deletions: 0
  - file: docs/ARHITEKTURA.md
    additions: 4
    deletions: 1
  - file: docs/SMOKE.md
    additions: 63
    deletions: 0
  - file: apps/ork/tests/commands.rs
    additions: 151
    deletions: 0
  - file: crates/core/src/time.rs
    additions: 55
    deletions: 0
  - file: crates/craft/src/capabilities.rs
    additions: 608
    deletions: 0
  - file: crates/daemon/src/commands.rs
    additions: 114
    deletions: 0
diff_snapshot: false
---

## Changed files

- `apps/ork/src/main.rs` (+150 −2)
- `apps/ork/tests/app.rs` (+2 −1)
- `crates/core/src/lib.rs` (+1 −0)
- `crates/craft/src/control.rs` (+10 −1)
- `crates/craft/src/lib.rs` (+1 −0)
- `crates/craft/tests/control.rs` (+1 −0)
- `crates/daemon/src/app_calls.rs` (+34 −43)
- `crates/daemon/src/lib.rs` (+1 −0)
- `crates/daemon/src/methods.rs` (+26 −0)
- `crates/daemon/tests/daemon.rs` (+2 −0)
- `crates/proto/src/ipc.rs` (+58 −1)
- `crates/proto/src/lib.rs` (+59 −0)
- `crates/testkit/src/bundle.rs` (+20 −1)
- `crates/testkit/src/fake_craft/mod.rs` (+15 −0)
- `crates/testkit/src/fake_craft/server.rs` (+3 −1)
- `crates/testkit/src/lib.rs` (+1 −1)
- `docs/APLIKACIJE.md` (+29 −0)
- `docs/ARHITEKTURA.md` (+4 −1)
- `docs/SMOKE.md` (+63 −0)
- `apps/ork/tests/commands.rs` (+151 −0)
- `crates/core/src/time.rs` (+55 −0)
- `crates/craft/src/capabilities.rs` (+608 −0)
- `crates/daemon/src/commands.rs` (+114 −0)

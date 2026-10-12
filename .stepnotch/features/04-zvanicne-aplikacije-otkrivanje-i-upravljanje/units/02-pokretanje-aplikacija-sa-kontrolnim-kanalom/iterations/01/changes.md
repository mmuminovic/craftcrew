---
schema_version: 1
iteration: 1
git_base: 14782960ae58d2e82dabc143f9a6361f3bdc772c
git_head: 14782960ae58d2e82dabc143f9a6361f3bdc772c
files_changed: 25
captured_at: '2026-10-12T12:15:46.841Z'
stats:
  - file: Cargo.lock
    additions: 3
    deletions: 0
  - file: apps/ork/Cargo.toml
    additions: 1
    deletions: 0
  - file: apps/ork/src/main.rs
    additions: 246
    deletions: 10
  - file: apps/ork/tests/apps.rs
    additions: 102
    deletions: 5
  - file: apps/ork/tests/common/mod.rs
    additions: 34
    deletions: 3
  - file: crates/core/src/config.rs
    additions: 7
    deletions: 0
  - file: crates/craft/Cargo.toml
    additions: 2
    deletions: 0
  - file: crates/craft/src/catalog.rs
    additions: 30
    deletions: 0
  - file: crates/craft/src/lib.rs
    additions: 3
    deletions: 1
  - file: crates/craft/src/probe.rs
    additions: 41
    deletions: 19
  - file: crates/craft/src/process.rs
    additions: 30
    deletions: 7
  - file: crates/craft/src/scan.rs
    additions: 94
    deletions: 55
  - file: crates/craft/tests/scan.rs
    additions: 6
    deletions: 8
  - file: crates/daemon/src/lib.rs
    additions: 13
    deletions: 1
  - file: crates/daemon/src/methods.rs
    additions: 110
    deletions: 1
  - file: crates/daemon/tests/daemon.rs
    additions: 19
    deletions: 2
  - file: crates/proto/src/ipc.rs
    additions: 55
    deletions: 0
  - file: crates/testkit/src/bundle.rs
    additions: 51
    deletions: 0
  - file: crates/testkit/src/fake_craft/mod.rs
    additions: 4
    deletions: 0
  - file: crates/testkit/src/fake_craft/server.rs
    additions: 10
    deletions: 1
  - file: crates/testkit/src/lib.rs
    additions: 17
    deletions: 1
  - file: docs/APLIKACIJE.md
    additions: 56
    deletions: 0
  - file: crates/craft/src/manage.rs
    additions: 459
    deletions: 0
  - file: crates/craft/tests/manage.rs
    additions: 248
    deletions: 0
  - file: docs/SMOKE.md
    additions: 144
    deletions: 0
diff_snapshot: false
---

## Changed files

- `Cargo.lock` (+3 −0)
- `apps/ork/Cargo.toml` (+1 −0)
- `apps/ork/src/main.rs` (+246 −10)
- `apps/ork/tests/apps.rs` (+102 −5)
- `apps/ork/tests/common/mod.rs` (+34 −3)
- `crates/core/src/config.rs` (+7 −0)
- `crates/craft/Cargo.toml` (+2 −0)
- `crates/craft/src/catalog.rs` (+30 −0)
- `crates/craft/src/lib.rs` (+3 −1)
- `crates/craft/src/probe.rs` (+41 −19)
- `crates/craft/src/process.rs` (+30 −7)
- `crates/craft/src/scan.rs` (+94 −55)
- `crates/craft/tests/scan.rs` (+6 −8)
- `crates/daemon/src/lib.rs` (+13 −1)
- `crates/daemon/src/methods.rs` (+110 −1)
- `crates/daemon/tests/daemon.rs` (+19 −2)
- `crates/proto/src/ipc.rs` (+55 −0)
- `crates/testkit/src/bundle.rs` (+51 −0)
- `crates/testkit/src/fake_craft/mod.rs` (+4 −0)
- `crates/testkit/src/fake_craft/server.rs` (+10 −1)
- `crates/testkit/src/lib.rs` (+17 −1)
- `docs/APLIKACIJE.md` (+56 −0)
- `crates/craft/src/manage.rs` (+459 −0)
- `crates/craft/tests/manage.rs` (+248 −0)
- `docs/SMOKE.md` (+144 −0)

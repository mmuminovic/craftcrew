---
schema_version: 1
iteration: 1
git_base: 52400a0cc31e5a7f2f1bb3d297f3b60907e7a401
git_head: 52400a0cc31e5a7f2f1bb3d297f3b60907e7a401
files_changed: 21
captured_at: '2026-10-12T12:49:48.477Z'
stats:
  - file: apps/ork/src/main.rs
    additions: 163
    deletions: 28
  - file: apps/ork/tests/apps.rs
    additions: 6
    deletions: 21
  - file: apps/ork/tests/common/mod.rs
    additions: 16
    deletions: 0
  - file: crates/craft/src/catalog.rs
    additions: 34
    deletions: 0
  - file: crates/craft/src/lib.rs
    additions: 2
    deletions: 0
  - file: crates/craft/tests/manage.rs
    additions: 10
    deletions: 1
  - file: crates/craft/tests/scan.rs
    additions: 2
    deletions: 1
  - file: crates/daemon/src/lib.rs
    additions: 8
    deletions: 2
  - file: crates/daemon/src/methods.rs
    additions: 42
    deletions: 1
  - file: crates/daemon/tests/daemon.rs
    additions: 3
    deletions: 0
  - file: crates/testkit/src/bundle.rs
    additions: 3
    deletions: 1
  - file: crates/testkit/src/fake_craft/mod.rs
    additions: 4
    deletions: 0
  - file: crates/testkit/src/fake_craft/server.rs
    additions: 15
    deletions: 1
  - file: crates/testkit/src/lib.rs
    additions: 33
    deletions: 9
  - file: docs/APLIKACIJE.md
    additions: 36
    deletions: 0
  - file: docs/ARHITEKTURA.md
    additions: 4
    deletions: 0
  - file: docs/SMOKE.md
    additions: 60
    deletions: 0
  - file: apps/ork/tests/app.rs
    additions: 216
    deletions: 0
  - file: crates/craft/src/control.rs
    additions: 397
    deletions: 0
  - file: crates/craft/tests/control.rs
    additions: 226
    deletions: 0
  - file: crates/daemon/src/app_calls.rs
    additions: 310
    deletions: 0
diff_snapshot: false
---

## Changed files

- `apps/ork/src/main.rs` (+163 −28)
- `apps/ork/tests/apps.rs` (+6 −21)
- `apps/ork/tests/common/mod.rs` (+16 −0)
- `crates/craft/src/catalog.rs` (+34 −0)
- `crates/craft/src/lib.rs` (+2 −0)
- `crates/craft/tests/manage.rs` (+10 −1)
- `crates/craft/tests/scan.rs` (+2 −1)
- `crates/daemon/src/lib.rs` (+8 −2)
- `crates/daemon/src/methods.rs` (+42 −1)
- `crates/daemon/tests/daemon.rs` (+3 −0)
- `crates/testkit/src/bundle.rs` (+3 −1)
- `crates/testkit/src/fake_craft/mod.rs` (+4 −0)
- `crates/testkit/src/fake_craft/server.rs` (+15 −1)
- `crates/testkit/src/lib.rs` (+33 −9)
- `docs/APLIKACIJE.md` (+36 −0)
- `docs/ARHITEKTURA.md` (+4 −0)
- `docs/SMOKE.md` (+60 −0)
- `apps/ork/tests/app.rs` (+216 −0)
- `crates/craft/src/control.rs` (+397 −0)
- `crates/craft/tests/control.rs` (+226 −0)
- `crates/daemon/src/app_calls.rs` (+310 −0)

---
schema_version: 1
iteration: 1
git_base: f580fd1317f0e03ae01537d6193f003b19cc170a
git_head: f580fd1317f0e03ae01537d6193f003b19cc170a
files_changed: 22
captured_at: '2026-10-12T13:47:20.276Z'
stats:
  - file: Cargo.lock
    additions: 2
    deletions: 0
  - file: apps/ork/Cargo.toml
    additions: 1
    deletions: 0
  - file: apps/ork/src/main.rs
    additions: 208
    deletions: 2
  - file: crates/core/src/config.rs
    additions: 12
    deletions: 1
  - file: crates/craft/Cargo.toml
    additions: 1
    deletions: 0
  - file: crates/craft/src/discover.rs
    additions: 16
    deletions: 3
  - file: crates/craft/src/lib.rs
    additions: 1
    deletions: 0
  - file: crates/craft/src/releases.rs
    additions: 1
    deletions: 1
  - file: crates/daemon/src/lib.rs
    additions: 1
    deletions: 0
  - file: crates/daemon/src/methods.rs
    additions: 18
    deletions: 1
  - file: crates/daemon/src/updates.rs
    additions: 20
    deletions: 2
  - file: crates/daemon/tests/daemon.rs
    additions: 3
    deletions: 1
  - file: crates/proto/src/ipc.rs
    additions: 48
    deletions: 1
  - file: crates/proto/src/lib.rs
    additions: 14
    deletions: 0
  - file: crates/testkit/src/lib.rs
    additions: 1
    deletions: 1
  - file: crates/testkit/src/releases.rs
    additions: 108
    deletions: 3
  - file: docs/APLIKACIJE.md
    additions: 45
    deletions: 0
  - file: docs/SMOKE.md
    additions: 67
    deletions: 0
  - file: apps/ork/tests/install.rs
    additions: 207
    deletions: 0
  - file: crates/craft/src/install.rs
    additions: 756
    deletions: 0
  - file: crates/craft/tests/install.rs
    additions: 272
    deletions: 0
  - file: crates/daemon/src/install.rs
    additions: 160
    deletions: 0
diff_snapshot: false
---

## Changed files

- `Cargo.lock` (+2 −0)
- `apps/ork/Cargo.toml` (+1 −0)
- `apps/ork/src/main.rs` (+208 −2)
- `crates/core/src/config.rs` (+12 −1)
- `crates/craft/Cargo.toml` (+1 −0)
- `crates/craft/src/discover.rs` (+16 −3)
- `crates/craft/src/lib.rs` (+1 −0)
- `crates/craft/src/releases.rs` (+1 −1)
- `crates/daemon/src/lib.rs` (+1 −0)
- `crates/daemon/src/methods.rs` (+18 −1)
- `crates/daemon/src/updates.rs` (+20 −2)
- `crates/daemon/tests/daemon.rs` (+3 −1)
- `crates/proto/src/ipc.rs` (+48 −1)
- `crates/proto/src/lib.rs` (+14 −0)
- `crates/testkit/src/lib.rs` (+1 −1)
- `crates/testkit/src/releases.rs` (+108 −3)
- `docs/APLIKACIJE.md` (+45 −0)
- `docs/SMOKE.md` (+67 −0)
- `apps/ork/tests/install.rs` (+207 −0)
- `crates/craft/src/install.rs` (+756 −0)
- `crates/craft/tests/install.rs` (+272 −0)
- `crates/daemon/src/install.rs` (+160 −0)

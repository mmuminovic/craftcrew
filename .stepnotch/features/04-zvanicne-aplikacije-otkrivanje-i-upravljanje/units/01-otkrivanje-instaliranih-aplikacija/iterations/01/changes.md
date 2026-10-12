---
schema_version: 1
iteration: 1
git_base: e77ff75f94d57a7e3a92ef2438ebe5e6357c435a
git_head: e77ff75f94d57a7e3a92ef2438ebe5e6357c435a
files_changed: 21
captured_at: '2026-10-12T11:58:10.128Z'
stats:
  - file: Cargo.lock
    additions: 10
    deletions: 0
  - file: apps/ork/Cargo.toml
    additions: 3
    deletions: 0
  - file: apps/ork/src/main.rs
    additions: 58
    deletions: 1
  - file: crates/core/src/config.rs
    additions: 7
    deletions: 1
  - file: crates/core/src/paths.rs
    additions: 22
    deletions: 0
  - file: crates/craft/Cargo.toml
    additions: 9
    deletions: 0
  - file: crates/craft/src/lib.rs
    additions: 14
    deletions: 0
  - file: crates/daemon/Cargo.toml
    additions: 2
    deletions: 0
  - file: crates/daemon/src/lib.rs
    additions: 7
    deletions: 2
  - file: crates/daemon/src/methods.rs
    additions: 62
    deletions: 3
  - file: crates/daemon/tests/daemon.rs
    additions: 50
    deletions: 3
  - file: crates/proto/src/ipc.rs
    additions: 29
    deletions: 3
  - file: crates/testkit/src/bundle.rs
    additions: 8
    deletions: 22
  - file: crates/testkit/src/fake_craft/mod.rs
    additions: 54
    deletions: 16
  - file: apps/ork/tests/apps.rs
    additions: 96
    deletions: 0
  - file: crates/craft/src/catalog.rs
    additions: 196
    deletions: 0
  - file: crates/craft/src/discover.rs
    additions: 188
    deletions: 0
  - file: crates/craft/src/probe.rs
    additions: 89
    deletions: 0
  - file: crates/craft/src/process.rs
    additions: 91
    deletions: 0
  - file: crates/craft/src/scan.rs
    additions: 96
    deletions: 0
  - file: crates/craft/tests/scan.rs
    additions: 157
    deletions: 0
diff_snapshot: false
---

## Changed files

- `Cargo.lock` (+10 −0)
- `apps/ork/Cargo.toml` (+3 −0)
- `apps/ork/src/main.rs` (+58 −1)
- `crates/core/src/config.rs` (+7 −1)
- `crates/core/src/paths.rs` (+22 −0)
- `crates/craft/Cargo.toml` (+9 −0)
- `crates/craft/src/lib.rs` (+14 −0)
- `crates/daemon/Cargo.toml` (+2 −0)
- `crates/daemon/src/lib.rs` (+7 −2)
- `crates/daemon/src/methods.rs` (+62 −3)
- `crates/daemon/tests/daemon.rs` (+50 −3)
- `crates/proto/src/ipc.rs` (+29 −3)
- `crates/testkit/src/bundle.rs` (+8 −22)
- `crates/testkit/src/fake_craft/mod.rs` (+54 −16)
- `apps/ork/tests/apps.rs` (+96 −0)
- `crates/craft/src/catalog.rs` (+196 −0)
- `crates/craft/src/discover.rs` (+188 −0)
- `crates/craft/src/probe.rs` (+89 −0)
- `crates/craft/src/process.rs` (+91 −0)
- `crates/craft/src/scan.rs` (+96 −0)
- `crates/craft/tests/scan.rs` (+157 −0)

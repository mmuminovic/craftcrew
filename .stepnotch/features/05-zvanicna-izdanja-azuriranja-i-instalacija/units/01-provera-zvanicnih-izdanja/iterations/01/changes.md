---
schema_version: 1
iteration: 1
git_base: 866e4931e5b236ad2f8d4b20a13e1e792a5e603e
git_head: 866e4931e5b236ad2f8d4b20a13e1e792a5e603e
files_changed: 25
captured_at: '2026-10-12T13:16:37.789Z'
stats:
  - file: apps/ork/src/main.rs
    additions: 79
    deletions: 1
  - file: apps/ork/tests/common/mod.rs
    additions: 13
    deletions: 4
  - file: crates/core/src/db.rs
    additions: 2
    deletions: 2
  - file: crates/core/src/repo/mod.rs
    additions: 2
    deletions: 0
  - file: crates/craft/src/lib.rs
    additions: 1
    deletions: 0
  - file: crates/daemon/src/lib.rs
    additions: 1
    deletions: 0
  - file: crates/daemon/src/methods.rs
    additions: 10
    deletions: 0
  - file: crates/daemon/tests/daemon.rs
    additions: 2
    deletions: 1
  - file: crates/proto/src/ipc.rs
    additions: 77
    deletions: 0
  - file: crates/testkit/src/bundle.rs
    additions: 8
    deletions: 0
  - file: crates/testkit/src/lib.rs
    additions: 3
    deletions: 1
  - file: docs/APLIKACIJE.md
    additions: 36
    deletions: 0
  - file: docs/SMOKE.md
    additions: 27
    deletions: 0
  - file: apps/ork/tests/updates.rs
    additions: 131
    deletions: 0
  - file: crates/core/src/migrations/002_releases.sql
    additions: 16
    deletions: 0
  - file: crates/core/src/repo/releases.rs
    additions: 111
    deletions: 0
  - file: crates/craft/src/releases.rs
    additions: 274
    deletions: 0
  - file: crates/daemon/src/updates.rs
    additions: 115
    deletions: 0
  - file: crates/testkit/fixtures/releases/designcraft.json
    additions: 42
    deletions: 0
  - file: crates/testkit/fixtures/releases/effectcraft.json
    additions: 42
    deletions: 0
  - file: crates/testkit/fixtures/releases/filmcraft.json
    additions: 42
    deletions: 0
  - file: crates/testkit/fixtures/releases/lightcraft.json
    additions: 42
    deletions: 0
  - file: crates/testkit/fixtures/releases/photocraft.json
    additions: 42
    deletions: 0
  - file: crates/testkit/fixtures/releases/vectorcraft.json
    additions: 42
    deletions: 0
  - file: crates/testkit/src/releases.rs
    additions: 73
    deletions: 0
diff_snapshot: false
---

## Changed files

- `apps/ork/src/main.rs` (+79 −1)
- `apps/ork/tests/common/mod.rs` (+13 −4)
- `crates/core/src/db.rs` (+2 −2)
- `crates/core/src/repo/mod.rs` (+2 −0)
- `crates/craft/src/lib.rs` (+1 −0)
- `crates/daemon/src/lib.rs` (+1 −0)
- `crates/daemon/src/methods.rs` (+10 −0)
- `crates/daemon/tests/daemon.rs` (+2 −1)
- `crates/proto/src/ipc.rs` (+77 −0)
- `crates/testkit/src/bundle.rs` (+8 −0)
- `crates/testkit/src/lib.rs` (+3 −1)
- `docs/APLIKACIJE.md` (+36 −0)
- `docs/SMOKE.md` (+27 −0)
- `apps/ork/tests/updates.rs` (+131 −0)
- `crates/core/src/migrations/002_releases.sql` (+16 −0)
- `crates/core/src/repo/releases.rs` (+111 −0)
- `crates/craft/src/releases.rs` (+274 −0)
- `crates/daemon/src/updates.rs` (+115 −0)
- `crates/testkit/fixtures/releases/designcraft.json` (+42 −0)
- `crates/testkit/fixtures/releases/effectcraft.json` (+42 −0)
- `crates/testkit/fixtures/releases/filmcraft.json` (+42 −0)
- `crates/testkit/fixtures/releases/lightcraft.json` (+42 −0)
- `crates/testkit/fixtures/releases/photocraft.json` (+42 −0)
- `crates/testkit/fixtures/releases/vectorcraft.json` (+42 −0)
- `crates/testkit/src/releases.rs` (+73 −0)

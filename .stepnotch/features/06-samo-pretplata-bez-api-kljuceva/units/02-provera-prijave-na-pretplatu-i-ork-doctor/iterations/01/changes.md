---
schema_version: 1
iteration: 1
git_base: 9f46bffaae3ac1710af189aa9f387dce4bceebda
git_head: 9f46bffaae3ac1710af189aa9f387dce4bceebda
files_changed: 20
captured_at: '2026-10-12T14:08:25.143Z'
stats:
  - file: Cargo.lock
    additions: 4
    deletions: 0
  - file: apps/ork/src/main.rs
    additions: 122
    deletions: 2
  - file: apps/ork/tests/common/mod.rs
    additions: 21
    deletions: 2
  - file: crates/agents/Cargo.toml
    additions: 3
    deletions: 0
  - file: crates/agents/src/lib.rs
    additions: 4
    deletions: 0
  - file: crates/daemon/Cargo.toml
    additions: 1
    deletions: 0
  - file: crates/daemon/src/lib.rs
    additions: 1
    deletions: 0
  - file: crates/daemon/src/methods.rs
    additions: 18
    deletions: 2
  - file: crates/daemon/src/updates.rs
    additions: 21
    deletions: 1
  - file: crates/daemon/tests/daemon.rs
    additions: 1
    deletions: 0
  - file: crates/proto/src/ipc.rs
    additions: 52
    deletions: 0
  - file: crates/testkit/Cargo.toml
    additions: 4
    deletions: 0
  - file: crates/testkit/src/lib.rs
    additions: 5
    deletions: 1
  - file: crates/testkit/src/spawn.rs
    additions: 38
    deletions: 0
  - file: apps/ork/tests/doctor.rs
    additions: 123
    deletions: 0
  - file: crates/agents/src/auth.rs
    additions: 354
    deletions: 0
  - file: crates/agents/tests/auth.rs
    additions: 77
    deletions: 0
  - file: crates/daemon/src/doctor.rs
    additions: 61
    deletions: 0
  - file: crates/testkit/src/bin/fake-agent.rs
    additions: 5
    deletions: 0
  - file: crates/testkit/src/fake_agent.rs
    additions: 234
    deletions: 0
diff_snapshot: false
---

## Changed files

- `Cargo.lock` (+4 −0)
- `apps/ork/src/main.rs` (+122 −2)
- `apps/ork/tests/common/mod.rs` (+21 −2)
- `crates/agents/Cargo.toml` (+3 −0)
- `crates/agents/src/lib.rs` (+4 −0)
- `crates/daemon/Cargo.toml` (+1 −0)
- `crates/daemon/src/lib.rs` (+1 −0)
- `crates/daemon/src/methods.rs` (+18 −2)
- `crates/daemon/src/updates.rs` (+21 −1)
- `crates/daemon/tests/daemon.rs` (+1 −0)
- `crates/proto/src/ipc.rs` (+52 −0)
- `crates/testkit/Cargo.toml` (+4 −0)
- `crates/testkit/src/lib.rs` (+5 −1)
- `crates/testkit/src/spawn.rs` (+38 −0)
- `apps/ork/tests/doctor.rs` (+123 −0)
- `crates/agents/src/auth.rs` (+354 −0)
- `crates/agents/tests/auth.rs` (+77 −0)
- `crates/daemon/src/doctor.rs` (+61 −0)
- `crates/testkit/src/bin/fake-agent.rs` (+5 −0)
- `crates/testkit/src/fake_agent.rs` (+234 −0)

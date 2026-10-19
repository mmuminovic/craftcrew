---
schema_version: 1
iteration: 1
git_base: 8576a3094646aad08e3080493e79123c93a9fba4
git_head: 8576a3094646aad08e3080493e79123c93a9fba4
files_changed: 26
captured_at: '2026-10-19T01:04:57.972Z'
stats:
  - file: AGENTS.md
    additions: 3
    deletions: 0
  - file: apps/craftcrew/src/daemon_client.rs
    additions: 16
    deletions: 9
  - file: crates/agents/Cargo.toml
    additions: 3
    deletions: 1
  - file: crates/agents/src/auth.rs
    additions: 39
    deletions: 4
  - file: crates/agents/src/claude.rs
    additions: 9
    deletions: 2
  - file: crates/agents/src/run.rs
    additions: 23
    deletions: 10
  - file: crates/agents/src/spawn.rs
    additions: 86
    deletions: 7
  - file: crates/core/src/legacy.rs
    additions: 2
    deletions: 0
  - file: crates/core/src/paths.rs
    additions: 29
    deletions: 7
  - file: crates/craft/Cargo.toml
    additions: 3
    deletions: 1
  - file: crates/craft/src/install.rs
    additions: 10
    deletions: 3
  - file: crates/craft/src/manage.rs
    additions: 8
    deletions: 15
  - file: crates/craft/src/process.rs
    additions: 82
    deletions: 0
  - file: crates/daemon/Cargo.toml
    additions: 3
    deletions: 1
  - file: crates/daemon/src/lib.rs
    additions: 29
    deletions: 6
  - file: crates/daemon/src/narration.rs
    additions: 5
    deletions: 6
  - file: crates/daemon/src/self_update.rs
    additions: 3
    deletions: 0
  - file: crates/tts/src/audio.rs
    additions: 3
    deletions: 0
  - file: crates/tts/src/elevenlabs.rs
    additions: 3
    deletions: 4
  - file: crates/tts/src/key.rs
    additions: 9
    deletions: 9
  - file: crates/tts/src/lib.rs
    additions: 1
    deletions: 0
  - file: docs/ARCHITECTURE.md
    additions: 29
    deletions: 0
  - file: xtask/src/bundle.rs
    additions: 4
    deletions: 0
  - file: xtask/src/main.rs
    additions: 7
    deletions: 0
  - file: crates/tts/src/private.rs
    additions: 41
    deletions: 0
  - file: xtask/src/check_windows.rs
    additions: 49
    deletions: 0
diff_snapshot: false
---

## Changed files

- `AGENTS.md` (+3 −0)
- `apps/craftcrew/src/daemon_client.rs` (+16 −9)
- `crates/agents/Cargo.toml` (+3 −1)
- `crates/agents/src/auth.rs` (+39 −4)
- `crates/agents/src/claude.rs` (+9 −2)
- `crates/agents/src/run.rs` (+23 −10)
- `crates/agents/src/spawn.rs` (+86 −7)
- `crates/core/src/legacy.rs` (+2 −0)
- `crates/core/src/paths.rs` (+29 −7)
- `crates/craft/Cargo.toml` (+3 −1)
- `crates/craft/src/install.rs` (+10 −3)
- `crates/craft/src/manage.rs` (+8 −15)
- `crates/craft/src/process.rs` (+82 −0)
- `crates/daemon/Cargo.toml` (+3 −1)
- `crates/daemon/src/lib.rs` (+29 −6)
- `crates/daemon/src/narration.rs` (+5 −6)
- `crates/daemon/src/self_update.rs` (+3 −0)
- `crates/tts/src/audio.rs` (+3 −0)
- `crates/tts/src/elevenlabs.rs` (+3 −4)
- `crates/tts/src/key.rs` (+9 −9)
- `crates/tts/src/lib.rs` (+1 −0)
- `docs/ARCHITECTURE.md` (+29 −0)
- `xtask/src/bundle.rs` (+4 −0)
- `xtask/src/main.rs` (+7 −0)
- `crates/tts/src/private.rs` (+41 −0)
- `xtask/src/check_windows.rs` (+49 −0)

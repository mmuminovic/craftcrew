---
schema_version: 1
iteration: 1
git_base: c7b621bbeca7cb2875b22e5e2df1b788998b0167
git_head: c7b621bbeca7cb2875b22e5e2df1b788998b0167
files_changed: 32
captured_at: '2026-10-24T12:57:53.852Z'
stats:
  - file: apps/craftcrew/src/lib.rs
    additions: 4
    deletions: 0
  - file: apps/craftcrew/tests/commands.rs
    additions: 42
    deletions: 1
  - file: apps/craftcrew/tests/install.rs
    additions: 67
    deletions: 5
  - file: crates/core/src/db.rs
    additions: 1
    deletions: 0
  - file: crates/core/src/repo/capabilities.rs
    additions: 35
    deletions: 4
  - file: crates/core/src/repo/mod.rs
    additions: 1
    deletions: 1
  - file: crates/craft/src/capabilities.rs
    additions: 110
    deletions: 6
  - file: crates/craft/src/install.rs
    additions: 1
    deletions: 0
  - file: crates/daemon/src/commands.rs
    additions: 20
    deletions: 11
  - file: crates/daemon/src/install.rs
    additions: 46
    deletions: 19
  - file: crates/daemon/src/lib.rs
    additions: 1
    deletions: 0
  - file: crates/daemon/src/official.rs
    additions: 4
    deletions: 3
  - file: crates/mcp/src/client.rs
    additions: 15
    deletions: 6
  - file: crates/proto/src/ipc.rs
    additions: 4
    deletions: 0
  - file: crates/testkit/fixtures/craft/README.md
    additions: 20
    deletions: 0
  - file: crates/testkit/src/fake_craft/mcp.rs
    additions: 25
    deletions: 6
  - file: crates/testkit/src/fake_craft/mod.rs
    additions: 50
    deletions: 0
  - file: crates/testkit/src/lib.rs
    additions: 4
    deletions: 2
  - file: crates/testkit/src/releases.rs
    additions: 46
    deletions: 10
  - file: crates/ui-egui/src/state.rs
    additions: 4
    deletions: 0
  - file: crates/ui-egui/tests/updates_screen.rs
    additions: 8
    deletions: 2
  - file: docs/APPS.md
    additions: 22
    deletions: 7
  - file: crates/core/src/migrations/015_capabilities_source.sql
    additions: 5
    deletions: 0
  - file: crates/daemon/src/probe.rs
    additions: 203
    deletions: 0
  - file: crates/testkit/fixtures/craft/designcraft/headless-commands.json
    additions: 41
    deletions: 0
  - file: crates/testkit/fixtures/craft/effectcraft/headless-commands.json
    additions: 40
    deletions: 0
  - file: crates/testkit/fixtures/craft/figcraft/headless-commands.json
    additions: 34
    deletions: 0
  - file: crates/testkit/fixtures/craft/filmcraft/headless-commands.json
    additions: 59
    deletions: 0
  - file: crates/testkit/fixtures/craft/lightcraft/headless-commands.json
    additions: 41
    deletions: 0
  - file: crates/testkit/fixtures/craft/photocraft/headless-commands.json
    additions: 48
    deletions: 0
  - file: crates/testkit/fixtures/craft/soundcraft/headless-commands.json
    additions: 46
    deletions: 0
  - file: crates/testkit/fixtures/craft/vectorcraft/headless-commands.json
    additions: 38
    deletions: 0
diff_snapshot: false
---

## Changed files

- `apps/craftcrew/src/lib.rs` (+4 −0)
- `apps/craftcrew/tests/commands.rs` (+42 −1)
- `apps/craftcrew/tests/install.rs` (+67 −5)
- `crates/core/src/db.rs` (+1 −0)
- `crates/core/src/repo/capabilities.rs` (+35 −4)
- `crates/core/src/repo/mod.rs` (+1 −1)
- `crates/craft/src/capabilities.rs` (+110 −6)
- `crates/craft/src/install.rs` (+1 −0)
- `crates/daemon/src/commands.rs` (+20 −11)
- `crates/daemon/src/install.rs` (+46 −19)
- `crates/daemon/src/lib.rs` (+1 −0)
- `crates/daemon/src/official.rs` (+4 −3)
- `crates/mcp/src/client.rs` (+15 −6)
- `crates/proto/src/ipc.rs` (+4 −0)
- `crates/testkit/fixtures/craft/README.md` (+20 −0)
- `crates/testkit/src/fake_craft/mcp.rs` (+25 −6)
- `crates/testkit/src/fake_craft/mod.rs` (+50 −0)
- `crates/testkit/src/lib.rs` (+4 −2)
- `crates/testkit/src/releases.rs` (+46 −10)
- `crates/ui-egui/src/state.rs` (+4 −0)
- `crates/ui-egui/tests/updates_screen.rs` (+8 −2)
- `docs/APPS.md` (+22 −7)
- `crates/core/src/migrations/015_capabilities_source.sql` (+5 −0)
- `crates/daemon/src/probe.rs` (+203 −0)
- `crates/testkit/fixtures/craft/designcraft/headless-commands.json` (+41 −0)
- `crates/testkit/fixtures/craft/effectcraft/headless-commands.json` (+40 −0)
- `crates/testkit/fixtures/craft/figcraft/headless-commands.json` (+34 −0)
- `crates/testkit/fixtures/craft/filmcraft/headless-commands.json` (+59 −0)
- `crates/testkit/fixtures/craft/lightcraft/headless-commands.json` (+41 −0)
- `crates/testkit/fixtures/craft/photocraft/headless-commands.json` (+48 −0)
- `crates/testkit/fixtures/craft/soundcraft/headless-commands.json` (+46 −0)
- `crates/testkit/fixtures/craft/vectorcraft/headless-commands.json` (+38 −0)

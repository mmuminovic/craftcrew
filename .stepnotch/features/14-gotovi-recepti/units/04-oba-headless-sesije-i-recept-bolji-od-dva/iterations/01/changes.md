---
schema_version: 1
iteration: 1
git_base: 3672836540fd69b870246ef31d06a0d3beaa9c2a
git_head: 3672836540fd69b870246ef31d06a0d3beaa9c2a
files_changed: 32
captured_at: '2026-10-13T06:59:42.478Z'
stats:
  - file: apps/ork/src/main.rs
    additions: 46
    deletions: 11
  - file: apps/ork/src/recipe_cmd.rs
    additions: 36
    deletions: 0
  - file: apps/ork/src/run.rs
    additions: 18
    deletions: 9
  - file: apps/ork/tests/run.rs
    additions: 1
    deletions: 1
  - file: crates/core/src/db.rs
    additions: 1
    deletions: 0
  - file: crates/core/src/hub.rs
    additions: 11
    deletions: 1
  - file: crates/core/src/repo/mod.rs
    additions: 1
    deletions: 1
  - file: crates/core/src/repo/tasks.rs
    additions: 10
    deletions: 1
  - file: crates/core/src/runner.rs
    additions: 91
    deletions: 7
  - file: crates/daemon/src/hub.rs
    additions: 109
    deletions: 0
  - file: crates/daemon/src/lib.rs
    additions: 3
    deletions: 0
  - file: crates/daemon/src/methods.rs
    additions: 22
    deletions: 1
  - file: crates/daemon/src/official.rs
    additions: 79
    deletions: 0
  - file: crates/daemon/src/recipes.rs
    additions: 54
    deletions: 2
  - file: crates/daemon/src/runner.rs
    additions: 25
    deletions: 2
  - file: crates/daemon/src/transfer.rs
    additions: 3
    deletions: 0
  - file: crates/daemon/tests/daemon.rs
    additions: 1
    deletions: 0
  - file: crates/recipes/src/catalog.rs
    additions: 1
    deletions: 0
  - file: crates/recipes/src/model.rs
    additions: 12
    deletions: 1
  - file: crates/recipes/src/resolve.rs
    additions: 4
    deletions: 0
  - file: crates/recipes/src/validate.rs
    additions: 1
    deletions: 1
  - file: crates/testkit/src/fake_agent_run.rs
    additions: 24
    deletions: 18
  - file: crates/testkit/src/fake_craft/mcp.rs
    additions: 163
    deletions: 1
  - file: crates/testkit/src/fake_craft/mod.rs
    additions: 41
    deletions: 4
  - file: crates/ui-egui/src/prompt_bar.rs
    additions: 25
    deletions: 5
  - file: crates/ui-egui/src/state.rs
    additions: 8
    deletions: 0
  - file: crates/ui-egui/tests/prompt_bar.rs
    additions: 40
    deletions: 1
  - file: docs/ARHITEKTURA.md
    additions: 11
    deletions: 2
  - file: recipes/schema.json
    additions: 11
    deletions: 0
  - file: apps/ork/tests/both.rs
    additions: 165
    deletions: 0
  - file: crates/core/src/migrations/005_headless.sql
    additions: 3
    deletions: 0
  - file: recipes/bolji-od-dva.toml
    additions: 79
    deletions: 0
diff_snapshot: false
---

## Changed files

- `apps/ork/src/main.rs` (+46 −11)
- `apps/ork/src/recipe_cmd.rs` (+36 −0)
- `apps/ork/src/run.rs` (+18 −9)
- `apps/ork/tests/run.rs` (+1 −1)
- `crates/core/src/db.rs` (+1 −0)
- `crates/core/src/hub.rs` (+11 −1)
- `crates/core/src/repo/mod.rs` (+1 −1)
- `crates/core/src/repo/tasks.rs` (+10 −1)
- `crates/core/src/runner.rs` (+91 −7)
- `crates/daemon/src/hub.rs` (+109 −0)
- `crates/daemon/src/lib.rs` (+3 −0)
- `crates/daemon/src/methods.rs` (+22 −1)
- `crates/daemon/src/official.rs` (+79 −0)
- `crates/daemon/src/recipes.rs` (+54 −2)
- `crates/daemon/src/runner.rs` (+25 −2)
- `crates/daemon/src/transfer.rs` (+3 −0)
- `crates/daemon/tests/daemon.rs` (+1 −0)
- `crates/recipes/src/catalog.rs` (+1 −0)
- `crates/recipes/src/model.rs` (+12 −1)
- `crates/recipes/src/resolve.rs` (+4 −0)
- `crates/recipes/src/validate.rs` (+1 −1)
- `crates/testkit/src/fake_agent_run.rs` (+24 −18)
- `crates/testkit/src/fake_craft/mcp.rs` (+163 −1)
- `crates/testkit/src/fake_craft/mod.rs` (+41 −4)
- `crates/ui-egui/src/prompt_bar.rs` (+25 −5)
- `crates/ui-egui/src/state.rs` (+8 −0)
- `crates/ui-egui/tests/prompt_bar.rs` (+40 −1)
- `docs/ARHITEKTURA.md` (+11 −2)
- `recipes/schema.json` (+11 −0)
- `apps/ork/tests/both.rs` (+165 −0)
- `crates/core/src/migrations/005_headless.sql` (+3 −0)
- `recipes/bolji-od-dva.toml` (+79 −0)

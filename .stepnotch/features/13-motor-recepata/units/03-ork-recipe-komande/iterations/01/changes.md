---
schema_version: 1
iteration: 1
git_base: 3f761ec6fee5028a535781b4045e00721ae81a7e
git_head: 3f761ec6fee5028a535781b4045e00721ae81a7e
files_changed: 27
captured_at: '2026-10-13T05:54:44.688Z'
stats:
  - file: Cargo.lock
    additions: 3
    deletions: 0
  - file: apps/ork/Cargo.toml
    additions: 1
    deletions: 0
  - file: apps/ork/src/main.rs
    additions: 119
    deletions: 0
  - file: apps/ork/src/run.rs
    additions: 5
    deletions: 1
  - file: crates/core/src/db.rs
    additions: 17
    deletions: 1
  - file: crates/core/src/paths.rs
    additions: 5
    deletions: 2
  - file: crates/core/src/repo/mod.rs
    additions: 5
    deletions: 0
  - file: crates/core/src/repo/tasks.rs
    additions: 1
    deletions: 1
  - file: crates/core/src/runner.rs
    additions: 5
    deletions: 1
  - file: crates/daemon/Cargo.toml
    additions: 1
    deletions: 0
  - file: crates/daemon/src/lib.rs
    additions: 2
    deletions: 0
  - file: crates/daemon/src/methods.rs
    additions: 28
    deletions: 0
  - file: crates/daemon/src/runner.rs
    additions: 34
    deletions: 10
  - file: crates/daemon/src/transfer.rs
    additions: 29
    deletions: 8
  - file: crates/daemon/tests/daemon.rs
    additions: 5
    deletions: 0
  - file: crates/proto/src/ipc.rs
    additions: 2
    deletions: 2
  - file: crates/recipes/Cargo.toml
    additions: 3
    deletions: 0
  - file: crates/recipes/src/lib.rs
    additions: 6
    deletions: 0
  - file: docs/ARHITEKTURA.md
    additions: 14
    deletions: 0
  - file: apps/ork/src/recipe_cmd.rs
    additions: 481
    deletions: 0
  - file: apps/ork/tests/recipes.rs
    additions: 278
    deletions: 0
  - file: crates/core/src/migrations/004_recipes.sql
    additions: 33
    deletions: 0
  - file: crates/core/src/repo/recipes.rs
    additions: 263
    deletions: 0
  - file: crates/daemon/src/recipes.rs
    additions: 569
    deletions: 0
  - file: crates/recipes/src/catalog.rs
    additions: 138
    deletions: 0
  - file: crates/recipes/src/plan.rs
    additions: 166
    deletions: 0
  - file: crates/recipes/src/resolve.rs
    additions: 214
    deletions: 0
diff_snapshot: false
---

## Changed files

- `Cargo.lock` (+3 −0)
- `apps/ork/Cargo.toml` (+1 −0)
- `apps/ork/src/main.rs` (+119 −0)
- `apps/ork/src/run.rs` (+5 −1)
- `crates/core/src/db.rs` (+17 −1)
- `crates/core/src/paths.rs` (+5 −2)
- `crates/core/src/repo/mod.rs` (+5 −0)
- `crates/core/src/repo/tasks.rs` (+1 −1)
- `crates/core/src/runner.rs` (+5 −1)
- `crates/daemon/Cargo.toml` (+1 −0)
- `crates/daemon/src/lib.rs` (+2 −0)
- `crates/daemon/src/methods.rs` (+28 −0)
- `crates/daemon/src/runner.rs` (+34 −10)
- `crates/daemon/src/transfer.rs` (+29 −8)
- `crates/daemon/tests/daemon.rs` (+5 −0)
- `crates/proto/src/ipc.rs` (+2 −2)
- `crates/recipes/Cargo.toml` (+3 −0)
- `crates/recipes/src/lib.rs` (+6 −0)
- `docs/ARHITEKTURA.md` (+14 −0)
- `apps/ork/src/recipe_cmd.rs` (+481 −0)
- `apps/ork/tests/recipes.rs` (+278 −0)
- `crates/core/src/migrations/004_recipes.sql` (+33 −0)
- `crates/core/src/repo/recipes.rs` (+263 −0)
- `crates/daemon/src/recipes.rs` (+569 −0)
- `crates/recipes/src/catalog.rs` (+138 −0)
- `crates/recipes/src/plan.rs` (+166 −0)
- `crates/recipes/src/resolve.rs` (+214 −0)

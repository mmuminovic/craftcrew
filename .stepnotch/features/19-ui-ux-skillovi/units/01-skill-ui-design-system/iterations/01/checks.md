---
schema_version: 1
iteration: 1
ran_at: '2026-10-16T18:52:03.971Z'
all_passed: true
checks:
  - command: bash .stepnotch/ci-linux.sh lint
    passed: true
    exit_code: 0
    duration_ms: 3014
  - command: bash .stepnotch/ci-linux.sh test
    passed: true
    exit_code: 0
    duration_ms: 78409
---

## bash .stepnotch/ci-linux.sh lint

_✓ passed · 3014 ms_

```text
Checking craftcrew-testkit v0.1.0 (/home/mmuminovic/projects/craftcrew/crates/testkit)
    Checking craftcrew-core v0.1.0 (/home/mmuminovic/projects/craftcrew/crates/core)
    Checking craftcrew-craft v0.1.0 (/home/mmuminovic/projects/craftcrew/crates/craft)
    Checking craftcrew-agents v0.1.0 (/home/mmuminovic/projects/craftcrew/crates/agents)
    Checking craftcrew-daemon v0.1.0 (/home/mmuminovic/projects/craftcrew/crates/daemon)
    Checking craftcrew v0.1.0 (/home/mmuminovic/projects/craftcrew/apps/craftcrew)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.76s
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.09s
     Running `target/debug/xtask layers`
Layers (docs/ARCHITECTURE.md › Repo structure and layers)

crate                workspace dependencies
craftcrew            craftcrew-core, craftcrew-craft (dev), craftcrew-daemon, craftcrew-ipc, craftcrew-mcp, craftcrew-proto, craftcrew-recipes, craftcrew-testkit (dev)
craftcrew-agents     craftcrew-proto, craftcrew-testkit (dev)
craftcrew-app        craftcrew-core, craftcrew-ipc, craftcrew-proto, craftcrew-ui-egui
craftcrew-core       craftcrew-craft, craftcrew-mcp, craftcrew-proto
craftcrew-craft      craftcrew-proto, craftcrew-testkit (dev)
craftcrew-daemon     craftcrew-agents, craftcrew-core, craftcrew-craft, craftcrew-ipc, craftcrew-mcp, craftcrew-proto, craftcrew-recipes, craftcrew-testkit (dev)
craftcrew-ipc        craftcrew-proto
craftcrew-mcp        -
craftcrew-proto      -
craftcrew-recipes    craftcrew-proto
craftcrew-testkit    craftcrew-proto
craftcrew-ui-egui    craftcrew-ipc, craftcrew-proto
xtask                craftcrew-agents, craftcrew-proto, craftcrew-recipes

OK: 13 crates, no layer violations.
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.05s
     Running `target/debug/xtask no-api`
Subscription only (docs/ARCHITECTURE.md › Hard rules, rule 2)

OK: 486 packages and 230 code files, no API dependencies.
```

## bash .stepnotch/ci-linux.sh test

_✓ passed · 78409 ms_

```text
Doc-tests craftcrew_mcp

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests craftcrew_proto

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests craftcrew_recipes

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests craftcrew_testkit

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests craftcrew_ui_egui

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

---
schema_version: 1
iteration: 1
ran_at: '2026-10-16T16:01:48.516Z'
all_passed: false
checks:
  - command: bash .stepnotch/ci-linux.sh lint
    passed: true
    exit_code: 0
    duration_ms: 2583
  - command: bash .stepnotch/ci-linux.sh test
    passed: false
    exit_code: 101
    duration_ms: 73466
---

## bash .stepnotch/ci-linux.sh lint

_✓ passed · 2583 ms_

```text
Checking craftcrew-core v0.1.0 (/home/mmuminovic/projects/craftcrew/crates/core)
    Checking craftcrew-daemon v0.1.0 (/home/mmuminovic/projects/craftcrew/crates/daemon)
    Checking craftcrew v0.1.0 (/home/mmuminovic/projects/craftcrew/apps/craftcrew)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.34s
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.08s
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
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.06s
     Running `target/debug/xtask no-api`
Subscription only (docs/ARCHITECTURE.md › Hard rules, rule 2)

OK: 486 packages and 228 code files, no API dependencies.
```

## bash .stepnotch/ci-linux.sh test

_✗ failed (exit 101) · 73466 ms_

```text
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

error: 1 target failed:
    `-p craftcrew-craft --test manage`
---- failed tests (full log: target/ci-linux-test.log) ----
test always_on_sets_and_removes_the_launchctl_variables ... FAILED
thread 'always_on_sets_and_removes_the_launchctl_variables' (3033756) panicked at crates/craft/tests/manage.rs:238:62:
```

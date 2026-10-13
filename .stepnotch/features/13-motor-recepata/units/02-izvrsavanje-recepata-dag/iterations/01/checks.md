---
schema_version: 1
iteration: 1
ran_at: '2026-10-12T20:39:33.579Z'
all_passed: false
checks:
  - command: cargo xtask ci
    passed: false
    exit_code: 1
    duration_ms: 3450
---

## cargo xtask ci

_✗ failed (exit 1) · 3450 ms_

```text
Compiling orkestar-proto v0.1.0 (/Users/muhamedmuminovic/Desktop/experiments/orkestar/crates/proto)
   Compiling orkestar-recipes v0.1.0 (/Users/muhamedmuminovic/Desktop/experiments/orkestar/crates/recipes)
   Compiling orkestar-agents v0.1.0 (/Users/muhamedmuminovic/Desktop/experiments/orkestar/crates/agents)
   Compiling xtask v0.1.0 (/Users/muhamedmuminovic/Desktop/experiments/orkestar/xtask)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.67s
     Running `target/debug/xtask ci`
$ cargo fmt --all --check
Diff in /Users/muhamedmuminovic/Desktop/experiments/orkestar/crates/proto/src/ipc.rs:12:
 use serde_json::Value;
 
 use crate::{
[31m-    AgentEvent, AgentKind, ApprovalDecision, CommandKind, CraftApp, InstallAction, PermissionMode, PermissionSource, RecipeStepState, Risk,
(B[m[31m-    TaskKind, TaskState, TransferAs,
(B[m[32m+    AgentEvent, AgentKind, ApprovalDecision, CommandKind, CraftApp, InstallAction, PermissionMode, PermissionSource, RecipeStepState, Risk, TaskKind,
(B[m[32m+    TaskState, TransferAs,
(B[m };
 
 /// Bumped when a message changes incompatibly; `hello` refuses a different one.
greška: cargo fmt --all --check: završeno sa exit status: 1
```

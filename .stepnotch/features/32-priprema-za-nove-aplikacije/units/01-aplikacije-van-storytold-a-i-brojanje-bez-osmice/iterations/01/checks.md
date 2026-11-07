---
schema_version: 1
iteration: 1
ran_at: '2026-11-07T12:55:17.791Z'
all_passed: false
checks:
  - command: cargo xtask ci
    passed: false
    exit_code: 1
    duration_ms: 5678
---

## cargo xtask ci

_✗ failed (exit 1) · 5678 ms_

```text
Compiling craftcrew-proto v0.6.3 (/Users/muhamedmuminovic/Desktop/mms/craftcrew/crates/proto)
   Compiling craftcrew-recipes v0.6.3 (/Users/muhamedmuminovic/Desktop/mms/craftcrew/crates/recipes)
   Compiling craftcrew-agents v0.6.3 (/Users/muhamedmuminovic/Desktop/mms/craftcrew/crates/agents)
   Compiling xtask v0.6.3 (/Users/muhamedmuminovic/Desktop/mms/craftcrew/xtask)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 4.71s
     Running `target/debug/xtask ci`
$ cargo fmt --all --check
Diff in /Users/muhamedmuminovic/Desktop/mms/craftcrew/crates/craft/src/releases.rs:34:
 /// account, so an old `config.toml` still finds every app.
 pub fn release_url(template: &str, app: CraftApp) -> String {
     let owner = crate::catalog::entry(app).owner;
[31m-    let template = if owner == crate::catalog::OFFICIAL {
(B[m[31m-        template.to_owned()
(B[m[31m-    } else {
(B[m[31m-        template.replace("/storytold/{app}/", "/{owner}/{app}/")
(B[m[31m-    };
(B[m[32m+    let template = if owner == crate::catalog::OFFICIAL { template.to_owned() } else { template.replace("/storytold/{app}/", "/{owner}/{app}/") };
(B[m     template.replace("{owner}", owner).replace("{app}", app.as_str())
 }
 
error: cargo fmt --all --check: exited with exit status: 1
```

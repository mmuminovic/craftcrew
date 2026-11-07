---
schema_version: 1
iteration: 1
ran_at: '2026-11-07T18:44:59.774Z'
all_passed: false
checks:
  - command: cargo xtask ci
    passed: false
    exit_code: 1
    duration_ms: 5502
---

## cargo xtask ci

_✗ failed (exit 1) · 5502 ms_

```text
Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.15s
     Running `target/debug/xtask ci`
$ cargo fmt --all --check
$ cargo clippy --workspace --all-targets -- -D warnings
    Checking craftcrew-recipes v0.6.3 (/Users/muhamedmuminovic/Desktop/mms/craftcrew/crates/recipes)
    Checking craftcrew-daemon v0.6.3 (/Users/muhamedmuminovic/Desktop/mms/craftcrew/crates/daemon)
    Checking xtask v0.6.3 (/Users/muhamedmuminovic/Desktop/mms/craftcrew/xtask)
error: very complex type used. Consider factoring parts into `type` definitions
   --> crates/recipes/tests/recipes.rs:367:16
    |
367 |     let cases: [(&str, &[(&str, &str, &[&str])]); 4] = [
    |                ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.99.0/index.html#type_complexity
    = note: `-D clippy::type-complexity` implied by `-D warnings`
    = help: to override `-D warnings` add `#[allow(clippy::type_complexity)]`

error: could not compile `craftcrew-recipes` (test "recipes") due to 1 previous error
warning: build failed, waiting for other jobs to finish...
error: cargo clippy --workspace --all-targets -- -D warnings: exited with exit status: 101
```

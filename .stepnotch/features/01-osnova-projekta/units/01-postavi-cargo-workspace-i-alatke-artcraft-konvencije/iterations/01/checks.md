---
schema_version: 1
iteration: 1
ran_at: '2026-10-12T10:46:10.027Z'
all_passed: true
checks:
  - command: cargo xtask ci
    passed: true
    exit_code: 0
    duration_ms: 1110
---

## cargo xtask ci

_✓ passed · 1110 ms_

```text
Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.05s
     Running `target/debug/xtask ci`
$ cargo fmt --all --check
$ cargo clippy --workspace --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.14s
$ cargo test --workspace
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.08s
     Running unittests src/main.rs (target/debug/deps/ork-187849aa7885166c)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/cli.rs (target/debug/deps/cli-45075b4e6d041f63)

running 3 tests
test unknown_argument_fails ... ok
test version_prints_package_version ... ok
test help_is_in_serbian ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s

     Running unittests src/lib.rs (target/debug/deps/orkestar_core-91fa9c3818c32828)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/lib.rs (target/debug/deps/orkestar_craft-7523a06fe2178dec)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/lib.rs (target/debug/deps/orkestar_proto-62efef89c75c3720)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/lib.rs (target/debug/deps/orkestar_testkit-36f1dcc6c5f0e4f6)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running unittests src/main.rs (target/debug/deps/xtask-caff862d74d22fcc)

running 11 tests
test layers::tests::metadata_without_resolve_is_error ... ok
test layers::tests::dev_dependencies_of_dependencies_ignored ... ok
test layers::tests::direct_ui_dependency_flagged ... ok
test layers::tests::using_the_ui_crate_counts_as_using_egui ... ok
test layers::tests::cycles_terminate ... ok
test layers::tests::own_dev_and_build_dependencies_count ... ok
test layers::tests::transitive_ui_dependency_flagged_with_path ... ok
test layers::tests::rules_hold_before_ui_crates_exist ... ok
test layers::tests::architecture_graph_passes ... ok
test layers::tests::ui_egui_must_not_reach_core ... ok
test layers::tests::metadata_parsing ... ok

test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests orkestar_core

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests orkestar_craft

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests orkestar_proto

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests orkestar_testkit

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

$ cargo xtask layers
Slojevi (docs/ARHITEKTURA.md › Struktura repoa i slojevi)

crate                workspace zavisnosti
ork                  -
orkestar-core        -
orkestar-craft       -
orkestar-proto       -
orkestar-testkit     -
xtask                -

OK: 6 crate-ova, nema prekršaja slojeva.

ci: sve provere su prošle
```

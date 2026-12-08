---
schema_version: 1
iteration: 1
intent: initial
summary: cargo xtask ci now runs fmt, layers, no-api, clippy and tests to the end whatever fails, prints each step's time and the failed tests with the command to rerun them, takes -p for one crate, and a second whole run waits for the first on a machine-wide lock; macOS-only tests are marked in the code and the Linux script has no skip list.
created_at: 2026-12-08T01:19:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Linux was not run from here: .stepnotch/ci-linux.sh was only syntax-checked (bash -n). Two tests the old skip list hid by substring now run on Linux for the first time; see Not done."
  - "--locked inside ci is close to moot: `cargo xtask` is an alias for `cargo run --package xtask`, so the outer cargo may rewrite Cargo.lock before xtask starts."
  - "One whole `cargo xtask ci` was run in the worktree to validate the command itself (whole runs are normally the manager's)."
---

## What was done

- `xtask/src/ci.rs` is new and holds the whole command. Order: fmt, layers, no-api, clippy, tests. Every
  step runs even when an earlier one failed; the run ends with a summary and exits with 1 if any failed.
- Each step prints `ci: <step> ok|FAILED in N s`; the summary repeats all five with their times, the
  test counts (`passed, failed, ignored`) and the total.
- Tests run with `--no-fail-fast`. Failed tests are repeated at the end, each with the place of the
  panic (`file:line:col`) and the command that reruns just that one. Up to eight other `error` lines
  (a crate that did not compile) are kept and repeated too.
- clippy and tests run with `--locked`.
- `cargo xtask ci -p <crate>` (repeatable, also `--package`, `-p=`) limits clippy and tests to those
  crates; fmt, layers and no-api stay whole (each under 2 s). `--exclude <crate>` is new and does the
  opposite; giving both is an error. This is an addition to the brief: the Linux script needs it.
- A whole run takes a machine-wide lock, `/tmp/craftcrew-ci.lock` (the temp folder on Windows;
  `CRAFTCREW_CI_LOCK` overrides the path). A second whole run prints that it waits and starts no step
  until the first ends. A narrow `-p` run does not take the lock.
- cargo's stdout and stderr go through one pipe, so the output is one stream on stdout in the order
  cargo wrote it. Reading stops 500 ms after cargo exits even if a leftover process still holds the pipe.
- macOS-only tests carry `#[cfg_attr(not(target_os = "macos"), ignore = "macOS only: ...")]` (17 tests
  in 8 files), so `.stepnotch/ci-linux.sh` lost its skip list. Its `all` mode is now
  `cargo xtask ci --exclude craftcrew-app`; `lint` and `test` keep the same exclusion.
- `xtask/src/main.rs`: `ci` goes to the new module, `CI_STEPS` and `cmd_ci` are gone, the usage text
  describes the new options.

## Files

- `xtask/src/ci.rs` (new), `xtask/src/main.rs`, `.stepnotch/ci-linux.sh`
- One attribute line per test, no other change, in files of other areas:
  `apps/craftcrew/tests/approvals.rs` (1), `apps/craftcrew/tests/install.rs` (4),
  `crates/craft/tests/install.rs` (6), `crates/craft/tests/manage.rs` (1),
  `crates/agents/src/spawn.rs` (1), `crates/ui-egui/tests/prompt_bar.rs` (2),
  `crates/ui-egui/tests/folders.rs` (1), `crates/testkit/src/releases.rs` (1)

Commit `6ae9fa5` on `crew/quality`.

## How it was verified

All in the worktree, with `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`.

- `cargo test -p xtask`: 29 passed. Seven are new in `ci.rs`: option parsing, reading cargo's test
  output (failed test, panic place, counts, rerun command), a panic before any test line, compiler
  errors, the summary text, the lock path, and `a_second_whole_run_waits_for_the_first`.
- `cargo clippy -p xtask --all-targets -- -D warnings`: clean. `cargo fmt --all -- --check`: clean.
  `cargo xtask layers`: 14 crates, no violations. `cargo xtask no-api`: 513 packages, 360 files, clean.
- Criterion 1, a failing test: with a temporary test file in `crates/ipc/tests/` (removed afterwards,
  never committed), `cargo xtask ci -p craftcrew-ipc` exited 1 and ended with

      ci: summary
        fmt      FAILED      0.9 s
        layers   ok          0.3 s
        no-api   ok          0.3 s
        clippy   ok          0.2 s
        test     FAILED      0.9 s   9 passed, 1 failed, 0 ignored
        total                2.6 s
      ci: failed tests (1)
        badly_formatted_and_failing   at crates/ipc/tests/zz_ci_demo.rs:3:9
            again: cargo test -p craftcrew-ipc --test zz_ci_demo -- badly_formatted_and_failing
      ci: FAILED: fmt, test

  The file was badly formatted on purpose too, so this also shows that a failed first step does not
  stop the four after it. An earlier run with only the failing test gave `fmt ok` and `test FAILED`.
- Criterion 2, the lock: the unit test above, and with real processes: while a whole run held the
  lock, a second `xtask ci` printed `ci: another whole run holds /tmp/craftcrew-ci.lock; waiting for it
  to end` and started no step. I stopped that second process by hand rather than let it run a second
  whole pass, so "it continues once the first ends" rests on the unit test, not on this demonstration.
- Criterion 3: `cargo xtask ci -p craftcrew-core` ran clippy and tests of that crate only (148 passed,
  15.0 s in all) and ended with `ci: all checks passed`.
- Criterion 4: one whole `cargo xtask ci` on the finished change: fmt 0.9 s, layers 0.2 s, no-api
  0.3 s, clippy 13.6 s, test 317.4 s, `943 passed, 0 failed, 0 ignored`, total 332.5 s, exit 0. That
  covers clippy `-D warnings` and the tests of every crate that got an attribute line.
- `bash -n .stepnotch/ci-linux.sh`: no syntax error.

## Not done

- Nothing ran on Linux. The attributes are no-ops on macOS (0 ignored in the whole run), so whether
  the marked set is exactly the set that fails on Linux is unverified.
- The old skip list matched by substring, so `install_update_and_roll_back` also hid
  `install_update_and_roll_back_with_the_official_installer` (`crates/craft/tests/install_msi.rs`) and
  `install_update_and_roll_back_a_portable_package` (`crates/craft/tests/install_portable.rs`). They
  are not marked and will run on Linux now. If they fail there, they need the same attribute or a fix.
- `a_binary_named_codex_is_started_with_the_chatgpt_login` (`crates/agents/src/spawn.rs`) is marked
  macOS-only because the old script skipped it; why it fails on Linux is not recorded anywhere.
- The `craftcrew-app` exclusion on Linux is kept as it was and was not re-checked.
- No hosted CI (out of scope).

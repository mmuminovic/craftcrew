---
schema_version: 1
iteration: 1
intent: initial
summary: "Tests run in a closed environment: the sandbox passes on only listed variables, the stand-in curl reaches only this machine, installed agent CLIs start only with CRAFTCREW_TEST_REAL_CLI=1, ports are leased between processes, the UI tests share one wait, and there is one stand-in FFmpeg."
created_at: 2026-12-08T07:06:28Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "97 hard-coded wait limits in 43 integration test files (elapsed() < Duration::from_secs(N)) are not scaled by CRAFTCREW_TEST_TIMEOUT_SCALE; some are 'took at least' checks and each needs a look."
  - "references area: with the user's http_proxy set, fetch_file's curl sends the request to the proxy, where the addresses the daemon pinned with --resolve do not count. Seen only as a side effect of the proxy run, not tested further."
  - "ffmpeg-deps area: env_remove(CRAFTCREW_FFMPEG / CRAFTCREW_FFPROBE) in apps/craftcrew/tests/deps.rs:19 and media_engine.rs:76 now removes nothing (a sandbox sets neither) and can go."
  - "The old DMG cache $TMPDIR/craftcrew-testkit-dmg/ (53 files, 14 MB) and the lock folder $TMPDIR/craftcrew-test-ports/ are left in place: other worktrees may still use the first, the second is in use."
---

## What was done

- **The sandbox** (`apps/craftcrew/tests/common/mod.rs`): `Sandbox::command` clears the
  environment and passes on only `PASSED_ON` (`TMPDIR`, `TMP`, `TEMP`, `USER`, `LOGNAME`, `LANG`,
  `LC_ALL`, `LC_CTYPE`, `TZ`, `SystemRoot`, `LLVM_PROFILE_FILE`, `RUST_BACKTRACE`) and its own
  `env()`. `env()` also sets `NVM_DIR` and the six proxy variables to nothing (`EMPTIED`), for the
  callers that add `env()` to an inherited environment (`StdioClient::start`, `exit_codes.rs`,
  `approvals.rs`).
- **The stand-in curl** (`craftcrew_testkit::fake_curl`) refuses a URL whose host is not
  `127.0.0.1`, `localhost` or `[::1]` and that is not `file://`: exit `FAKE_CURL_REFUSED` (97), a
  sentence on stderr, `curl.refused` beside the script; it unsets the proxy variables before it
  runs `/usr/bin/curl`. The Edge narrator's unit tests use it. `fetch_file`'s unit test that runs
  the real curl against a server on this machine adds `--noproxy "*"` (test-only code path,
  `Net::connect_to`).
- **Installed CLIs**: `craftcrew_testkit::real_cli(name)` gives the path only with
  `CRAFTCREW_TEST_REAL_CLI` = `1`, `true` or `yes` and says why it skips. Every check that starts
  an installed `claude`, `codex` or `agy` uses it: six from before, and six that came with the
  agents merge (`crates/agents/tests/{claude,codex,drift,gemini}.rs`).
- **Ports** (`crates/testkit/src/ports.rs`): `unused_port` / `unused_ports` lease chunks of 40
  ports in 20000-39999 through lock files in `<temp>/craftcrew-test-ports/`, which the system
  releases when the test process ends; without the folder they fall back to a free port.
- **Waits**: `craftcrew_testkit::{wait_until, scaled, timeout_scale}` and, for the UI tests,
  `crates/ui-egui/tests/common/mod.rs` with `until` and `until_settled`; both read
  `CRAFTCREW_TEST_TIMEOUT_SCALE` (0.1-100). 25 of the 32 UI test files use the shared `until`;
  the other seven have no `until` of their own (`viewer.rs` keeps its generic `until_label`).
- **The DMG cache** is in the build folder (`target/<profile>/testkit-cache/dmg/`), a file named
  by app, version and a digest of the bundle's content.
- **One stand-in FFmpeg** (`craftcrew_testkit::FakeFfmpeg` in `fake_media.rs`): `ffmpeg` and
  `ffprobe` that answer the dependency registry's `-version`, `-filters` and `-encoders` (not
  recorded) and record every other run in `<name>.log` and tab-separated `<name>.calls`. The
  three earlier sets are wrappers of it: `media::fake_ffmpeg/fake_ffprobe`,
  `fake_media::fake_ffmpeg/fake_ffprobe` (files `fake-ffmpeg`, `fake-ffprobe`, output
  `Output::SeekMarker`), `fake_deps::fake_ffmpeg(dir, version, build)`. `fake_brew` stays the one
  installer.
- **`AGENTS.md` › Commands**, lines added: the `cargo xtask smoke [--generate codex|gemini]` item
  (6 lines) and the "`cargo test` variables" item (4 lines, 5 after the docs pass, which added the empty-prompt start).
- **The ci summary** (`xtask/src/ci.rs`) repeats the first four lines of what a failed test said
  (at most 300 characters each) under its name and place.

Decisions:
- A sandbox has no FFmpeg unless a test gives it one: `Sandbox::ffmpeg_env()` returns
  `CRAFTCREW_FFMPEG` / `CRAFTCREW_FFPROBE` for a daemon that should have it. With the stand-in
  now readable as a full FFmpeg 9.1, setting it for every sandbox changed the narrator's and the
  transcription tests of other areas (they expect a machine without FFmpeg), so the default is
  none. No other area's test was changed for this.
- The UI crate may depend only on `craftcrew-proto` and `craftcrew-ipc`, so its tests parse the
  scale themselves instead of using the test kit.
- `progress.rs` keeps its three settled frames through `until_settled`.
- `Sandbox::drop` (`ps` and `kill -9` by path prefix) is unchanged.
- The agents area's `eprintln!("… is not on PATH: test skipped")` lines went with the switch:
  `real_cli` prints the reason.

## Files

`apps/craftcrew/tests/common/mod.rs`, `apps/craftcrew/tests/media_kit.rs`,
`crates/testkit/src/{lib,bundle,fake_media,fake_deps,media,ports,releases,waits}.rs`,
`crates/agents/tests/{claude,codex,drift,gemini,permissions}.rs`, `crates/tts/src/edge.rs`
(tests), `crates/daemon/src/fetch.rs` (test-only argument), `crates/ui-egui/tests/common/mod.rs`,
`crates/ui-egui/tests/waits.rs` and 24 other files in `crates/ui-egui/tests/`, `xtask/src/ci.rs`,
`xtask/src/cli_versions.rs` (the text of two messages), `AGENTS.md`.
Commits on `crew/quality`: `d36f160`, `56088a9` (merge of media-studio a1be08a with the
follow-ups), `12087eb` (merge of media-studio 7d6c57e with the agents checks behind the switch).

## How it was verified

All with `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`, in the worktree.

- Criterion 1. A proxy that records the first line of every connection and answers 502
  (`/private/tmp/claude-501/s/181451958278/scratchpad/quality/hermetic/proxy.py`) on
  127.0.0.1:54073; `http_proxy`, `https_proxy`, `all_proxy` and their upper-case forms pointed at
  it. `cargo xtask ci` on the tree of `56088a9`: fmt, layers, no-api, clippy ok; tests 1636
  passed, 0 failed, 5 ignored (386.5 s); the proxy recorded nothing. The run before it recorded
  one line (`CONNECT 127.0.0.1:61073`, from `fetch::tests::the_real_curl_refuses_a_redirect_to_a_private_address`,
  which failed on the 502): fixed with `--noproxy`, then the clean run. Control: `curl -x` through
  the proxy is recorded (`GET http://example.invalid/control-after-restart`).
  On the final tree (`12087eb`) the whole set was not run again (the manager runs it after the
  merge): `cargo test --no-fail-fast -p craftcrew-testkit -p craftcrew-agents -p craftcrew-tts -p
  xtask -p craftcrew-daemon -p craftcrew-craft -p craftcrew-ui-egui -p craftcrew` under the same
  proxy: 139 test binaries, 1194 passed, 0 failed, 5 ignored; the proxy recorded nothing.
- Criterion 2. A watcher that polls `ps` for a `claude`, `codex` or `agy` process started from
  this worktree (`watch.py` beside the proxy) ran during all three runs. Its only records are
  `/bin/sh <temp folder>/bin/codex …` started by xtask's own test binary: the stand-in script of
  the smoke test, not the installed CLI. Control, before the merges:
  `CRAFTCREW_TEST_REAL_CLI=1 cargo test -p craftcrew-agents --test permissions` made it record the
  installed `agy --help`, `codex … exec --help` and `claude --help`. The six checks that came
  with the agents merge were not run with the switch on.
- Criterion 3. `grep -rn "fn until" crates/ui-egui/tests/`: `common/mod.rs` (`until`,
  `until_settled`), the wrapper in `progress.rs`, `until_label` in `viewer.rs`.
  `cargo test -p craftcrew-ui-egui` is part of the runs above.
- Criterion 4. On `12087eb`: `cargo fmt --all -- --check` clean; `cargo clippy --workspace
  --all-targets -- -D warnings` clean; `cargo xtask layers`: "OK: 14 crates, no layer
  violations."; `cargo xtask no-api`: "OK: 516 packages and 505 code files, no API dependencies.".
- New tests: `the_registry_reads_the_sandbox_s_ffmpeg_as_a_full_build` (no FFmpeg by default;
  with `ffmpeg_env` the registry says Ok, 9.1, nothing lacking, and its questions leave no
  record), `fake_curl_reaches_only_this_machine_and_files`, six in `ports.rs`, four in
  `waits.rs`, two in `crates/ui-egui/tests/waits.rs`, `one_stand_in_with_a_version_and_a_build`,
  two for the DMG cache, `what_a_failed_test_said_is_kept_in_a_few_lines`.

## Not done

- `cargo xtask check-windows` was not run (the manager runs it on the merged branch).
- The hard-coded wait limits of the integration tests are not scaled (follow-up).
- `Sandbox` callers that add `env()` to an inherited environment still inherit the rest of it;
  only `Sandbox::command` is closed.
- The second and third stand-in sets were kept as thin wrappers, not removed: removing them
  would change other areas' tests.

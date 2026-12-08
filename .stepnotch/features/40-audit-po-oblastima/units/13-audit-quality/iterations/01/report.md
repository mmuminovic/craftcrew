---
schema_version: 1
iteration: 1
intent: initial
summary: Baseline CI is red on a real save-order race; the suite spends 40 % of its time in 30 s dead waits; three more tests fail by timing or by an inherited ignored SIGINT; the test kit has nothing for media work yet.
created_at: 2026-12-08T00:16:00Z
criteria_met: [1, 2, 3, 4, 5, 6]
follow_ups:
  - The three known recipes flakes and `edge::tests::connection_failures` did not fail in any of my repetitions; their historical cause is a best guess (see "Flaky tests").
  - Port collisions between concurrent test processes are shown by reading the code, not observed.
  - Linux and Windows were not run; GitHub release contents were not read.
---

# Audit 13: build, CI, tests, test kit, packaging, self-update, documentation

Audited commit: `b565207` (branch `media-studio`, equal to tag `v0.9.0`). Machine: 11 cores,
18 GB RAM, 88 GB free, macOS, rustc 1.99.0. Twelve other auditors used the machine at the same
time, so every duration below is from a busy machine. Scratch files (scripts, logs) are in
`/private/tmp/claude-501/s/181451958278/scratchpad/quality/`.

## Summary

The baseline `cargo xtask ci` **failed after 7 min 27 s**: 901 tests passed and one,
`each_agent_s_default_model_and_effort`, failed on a real race in the app (two settings saves
sent on two threads arrive in either order). Because `xtask ci` stops at the first failure, five
test binaries, the doc-tests, `layers` and `no-api` never ran. The suite is mostly waiting, not
computing: 326 s of test time, of which about 130 s are 30-second app-stop timeouts that one
environment variable removes (measured: all binaries drop from 326 s to 188 s). I found three
more unstable tests the brief did not list: two fail every time the suite runs with SIGINT
ignored (any `cmd &` job in a script), one loses a race against a fixed 250 ms fake-agent delay
when the machine is busy. The three known recipes flakes and the TTS one did not fail in 100+
repetitions, alone or under load; I give the most likely cause for each. One test starts the real
`claude` CLI with the user's sign-in and it opens connections to `api.anthropic.com` (no prompt
is sent). The test kit has no stand-in for ffmpeg, for installing a dependency, or for an agent
that "generates" a file, so the media work of the next round cannot be tested hermetically yet.
For parallel worktrees: one `target` folder per worktree (5–7 GB each; 2.8 GB with a lean
profile), narrow checks locally, the full suite only by the manager, one at a time.

## What works well

- Tests are honest about the outside world: `fake-agent`, `fake-craft`, `FakeEdge`,
  `FakeElevenLabs`, stand-in `osascript`/`launchctl`/`curl`/`afconvert`/`afplay`/`cargo`, and
  `Sandbox` (`apps/craftcrew/tests/common/mod.rs`) with temporary `HOME`, `CRAFTCREW_HOME`,
  `CRAFTCREW_WORKSPACE`. Over 900 tests in 95 binaries; the daemon is covered through 184 CLI
  integration tests that start real processes.
- The panic ban is real: workspace lints deny `unwrap`/`expect`/`panic!`/`todo!`/`unreachable!`
  and `unsafe`; clippy passed with `-D warnings` (23.7 s).
- `cargo xtask layers` and `no-api` exist and are tested (22 xtask unit tests).
- Cold compile is short: `cargo test --workspace --no-run` took 76 s on the busy machine.
- `cargo xtask check-windows` passed (30 s, in a scratch copy of HEAD): the workspace still
  builds for Windows.
- Self-update on macOS is careful: exact version match, the old app set aside and put back on
  failure, checksum verified when the release has one, three integration tests.
- The installed `/Applications/CraftCrew.app` 0.9.0 is signed, notarized and stapled
  (`spctl -a -vv`: `accepted, source=Notarized Developer ID`; `stapler validate`: worked) and
  matches `Cargo.toml` 0.9.0 and tag `v0.9.0`.
- `.stepnotch/ci-linux.sh` already does what `xtask ci` should: `--no-fail-fast` and a list of
  failed tests at the end.

## Findings

### Baseline CI (log: `/private/tmp/claude-501/s/181451958278/scratchpad/baseline-ci.log`, `EXIT 1`)

| Step | Time | Result |
|---|---|---|
| build `xtask` | 8.6 s | ok |
| `cargo fmt --all --check` | not timed by xtask | ok |
| `cargo clippy --workspace --all-targets -- -D warnings` | 23.7 s | ok |
| `cargo test --workspace`: compile | 51.7 s | ok |
| `cargo test --workspace`: run | 326.2 s (sum of 90 binaries) | 901 passed, **1 failed** |
| ui-egui `task_screen`, `transfer_screen`, `updates_screen`, `window`; `xtask`; doc-tests | never ran | stopped at the first failing binary |
| `layers`, `no-api` | never ran | — |
| **Total** | **447 s (7 min 27 s)** | **failed** |

The only failure: `crates/ui-egui/tests/settings_screen.rs:41` in
`each_agent_s_default_model_and_effort` — `luna: {"agents.codex.effort": (true, "Saved: "),
"agents.codex.model": (true, "Saved: gpt-6-luna")}`. Slowest binaries: craftcrew `install`
35.0 s, `transfer` 33.8, `run` 32.8, `official_mcp` 31.6, craft `install` 29.5 (half of all test
time), then `settings_screen` 10.8 (its 10 s timeout). Per package (a later pass): craftcrew
236.6 s in 38 binaries, craft 35.7, ui-egui 27.2, everything else under 7 s each. The five
binaries the baseline never reached passed in three later passes.

### Flaky tests: cause per test

| Test | Repetitions | Cause |
|---|---|---|
| ui-egui `settings_screen::each_agent_s_default_model_and_effort` | failed in baseline; 1 of 30 alone, same message | **Found.** Picking a model that drops the effort pushes two saves in one frame (`crates/ui-egui/src/settings_screen.rs:785-794`); each save is its own thread (`crates/ui-egui/src/link.rs:170-182`), so the daemon gets them in either order. The test waits for the *last* `config.set` to be the model (`tests/settings_screen.rs:338`) and times out after 10 s when the effort arrives last. Also a product bug (QA-01). |
| agents `run::cancel_stops_the_whole_group`, `codex::too_many_steps_stop_the_process` (not in the brief) | 47 failures in 48 runs as `&` jobs; 15 of 15 pass in the foreground; `(trap '' INT; <binary> <test>)` fails every time with nothing else running | **Found.** A non-interactive shell starts `cmd &` with SIGINT ignored, and children inherit that. The runner's first stop signal is SIGINT (`crates/agents/src/run.rs:185-205`), which then does nothing: the first test sees `signal: Some(15)` where it asserts 2 (`tests/run.rs:244`), the second sees the fake agent finish with exit 0 (`tests/codex.rs:217`). |
| craftcrew `phases::improve_decline_and_a_failed_phase_in_an_app_lane` (not in the brief) | failed in one full pass (`phases.rs:391`, `left: Review, right: Failed`); 1 of 12 alone during a cold build (`phases.rs:356`, `report_file` is `None`) | **Found.** The fake agent answers after a fixed 250 ms (`phases.rs:337`); the test must write a file into a folder (`write_when_there`, `phases.rs:159-168`) or call `tasks.cancel` (`:389`) inside that window. On a busy machine the agent wins. |
| craftcrew `recipes::an_approval_holds_the_run_and_a_missing_app_is_skipped`, `the_recipes_screen_methods`, `raw_to_pdf_through_three_apps` | 0 failures: 12 alone, 12 with four copies at load 25–41 (19–22 s per run instead of 8 s), 6 during a cold build at load 28, 3 full passes | **Not found.** By reading: `wait_run` gives up after 20 s and a loaded run already takes 22 s for the whole binary; `raw_to_pdf…` asserts a timing order (`started_at < finished_at` with `FAKE_DELAY_MS=100`); the scheduler wakes every 300 ms (`crates/daemon/src/recipes.rs:612`). The approval order itself is safe (`crates/daemon/src/approvals.rs:60-90` inserts before it sets the state). Earlier reports (feature 38, units 03 and 04, 2026-11-14) saw the first one fail "on a clean HEAD too"; the test and the daemon code have not changed since (last commits 2026-11-07 and 2026-10-24), so it was load or timing, not a bug fixed since. |
| tts `edge::tests::connection_failures` | 0 failures: 40 alone, 90 with six copies | **Not found; one way to break it is proven.** The test runs the real `/usr/bin/curl` with the inherited environment against a closed loopback port (`crates/tts/src/edge.rs:917-931`). With `http_proxy=http://127.0.0.1:<live port>` it fails at `edge.rs:922`; adding `NO_PROXY=127.0.0.1` makes it pass. Ruled out by measurement: reuse of the closed port (macOS hands ports out in sequence, 0 reuses in 300 tries) and reset rate limiting (1500 refused connects in 0.05 s). Same pattern at `crates/tts/src/elevenlabs.rs:673`. |

### Findings table

| ID | Severity | Type | Where | What is wrong | Suggested fix | Size |
|---|---|---|---|---|---|---|
| QA-01 | high | bug | `crates/ui-egui/src/link.rs:170-182`, `settings_screen.rs:785-794`, `tests/settings_screen.rs:338` | Each save runs on a new thread, so two saves from one frame (or two quick edits of the same key) reach the daemon in any order. Baseline CI failed on it; for one key the older value can win. | One worker thread with a queue for saves in `DaemonLink`; the test checks the calls it expects, not "the last one". | S |
| QA-02 | high | perf | `crates/craft/src/manage.rs:25`, `crates/daemon/src/methods.rs:1000`, `apps/craftcrew/tests/common/mod.rs` | Tests pay the 30 s app-stop timeout: the test process sits at 0 % CPU. Only `apps_lifecycle.rs:76` shortens it. Measured with `CRAFTCREW_STOP_TIMEOUT_MS=1500`: `transfer` 33.8 → 5.3 s, `run` 33.0 → 4.3, `official_mcp` 31.8 → 3.8; all binaries 326 → 188 s. | Set a short stop timeout in `Sandbox::env`; tests that are about the timeout keep their own value. | S |
| QA-03 | high | bug | `crates/agents/tests/run.rs:228-245`, `tests/codex.rs:205-217`, `crates/agents/src/run.rs:69,185-205` | With SIGINT ignored on entry (`cmd &`, `nohup`), two tests fail every time. In the product the same start makes every cancel and every turn-limit stop wait the full `term_after` (5 s) before SIGTERM. | Tests: probe whether SIGINT is ignored and assert on `cancelled` plus "not a clean exit"; give the turn-limit stop injectable timings. Product: say so in the log when SIGINT had no effect. | S |
| QA-04 | medium | bug | `apps/craftcrew/tests/phases.rs:337,159-168,356,389-391` | Test races a fixed 250 ms fake-agent delay (see table above). Crew tests use the same style (700 ms per line). | A gate in `fake-agent` (`FAKE_WAIT_FILE`: answer only when the file exists) instead of fixed delays. | S |
| QA-05 | high | debt | `xtask/src/main.rs:50-51,106-118` | `xtask ci` stops at the first failure (`cargo test` without `--no-fail-fast`), runs the two cheapest checks last, prints no durations and no list of failed tests, does not pass `--locked`. One flaky test hides everything after it, as in the baseline. | Order fmt → layers → no-api → clippy → tests; `--no-fail-fast`; time per step; failed tests repeated at the end; `--locked`; a narrow mode for chosen crates. | M |
| QA-06 | medium | security | `crates/agents/tests/claude.rs:239-268`, `tests/codex.rs:228-256`, `tests/permissions.rs:44,63,95` | `cargo test` starts the installed `claude`, `codex` and `agy` when they are on `PATH`, with the user's real home and sign-in. Measured through a local logging proxy: `the_installed_claude_accepts_every_flag` alone made 6 connection attempts to `api.anthropic.com:443` and 1 to `http-intake.logs.us5.datadoghq.com:443`. No prompt is sent (empty stdin), but the test depends on the installed version (2.1.339 today), on the network, and goes against "Tests don't use the subscription". | Move these checks behind an opt-in (`CRAFTCREW_TEST_REAL_CLI=1` or `cargo xtask smoke`); default `cargo test` starts only `fake-agent`. | S |
| QA-07 | medium | debt | `apps/craftcrew/tests/common/mod.rs:108`, `crates/testkit/src/bundle.rs:169`, `crates/tts/src/edge.rs:917-931` | Test processes inherit the whole environment; `fake_curl` is `exec /usr/bin/curl "$@"`, so a URL that is not `file://` or loopback goes to the network; proxy variables change results (proven for the TTS test). | `Sandbox` passes an allowlist of variables; `fake_curl` refuses other hosts; TTS tests clear proxy variables. | M |
| QA-08 | medium | debt | `crates/testkit/src/lib.rs:69-72,93`, `common/mod.rs:156` | Ports come from a block of 100 chosen by `pid % 200`; one sandbox with apps takes 26, so `phases.rs` (14 tests) needs about 364 and spills into other processes' blocks; the "is it free" check is not atomic. Two worktrees testing at once can collide. Not observed. | Lease ports through lock files in a shared temp folder, or let the fakes bind port 0 and report it. | M |
| QA-09 | medium | debt | `crates/ui-egui/tests/*.rs` (17 copies of `until`, 10 s), `apps/craftcrew/tests/recipes.rs` (`wait_run`, 20 s) | Timeouts are hard-coded and copied; nothing can stretch them on a loaded machine. | One shared helper and `CRAFTCREW_TEST_TIMEOUT_SCALE`. | S |
| QA-10 | high | gap | `crates/testkit/src/bundle.rs:135-195`, `crates/testkit/src/fake_agent_run.rs` | Nothing for media work: no stand-in `ffmpeg`/`ffprobe` (`grep -rn ffmpeg --include='*.rs'` finds nothing in the workspace), no fake dependency installer, only `tiny_png` as a media fixture, and `fake-agent` cannot write an output file. | Testkit media pack (task T6). | M |
| QA-11 | medium | gap | `xtask/src/record.rs:20`, `crates/testkit/src/fake_agent_run.rs:18`, `crates/testkit/src/fake_agent.rs:39-41`, `crates/agents/tests/permissions.rs:92` | Antigravity is second-class in tests: its fixtures are "assembled from the documentation", `FAKE_MCP_CALLS` is "Not for `agy` yet", `record-fixtures` records only Claude and Codex, a comment says "`agy` is not installed here" (1.5.25 is). Fake versions 2.1.0 / 0.162.0 / 1.2.4 against installed 2.1.339 / 0.171.0 / 1.5.25. | Record real `agy` output (spends the subscription, so by the user), MCP calls for `agy` in the fake, refresh versions. | M |
| QA-12 | medium | security | `crates/daemon/src/self_update.rs:268` | The checksum is checked only `if let Some(sums) = &latest.sums`: a release without `SHA256SUMS.txt` is installed unverified. The signature or Team ID of the downloaded app is never checked. No test for missing sums, a version mismatch or a failed swap. | Refuse a release without sums; `codesign --verify` and the same Team ID as the running app; add the three tests. | M |
| QA-13 | medium | bug | `crates/daemon/src/self_update.rs:82-90,186`, `install.sh:63` | On Linux the update offers `curl … install.sh \| sh`, and `install.sh` exits with "CraftCrew runs on macOS"; `wanted()` is empty for Linux although `bundle --linux --dist` builds `CraftCrew-linux-x64.tar.gz`. | Take the Linux archive in `wanted()` and install it the way the portable `install.sh` does, or say plainly that Linux updates by hand. | M |
| QA-14 | high | docs | `AGENTS.md:26,30-31,37-38`, `apps/craftcrew-app/src/daemon_start.rs:1-6` | AGENTS.md tells every agent to run the app with `--control 7990`: without `--demo` or a temporary `CRAFTCREW_HOME` that app stops the user's running daemon, and parallel agents fight over one port. It also names app versions 0.9.0 / 0.7.0 (installed: 0.24.1 / 0.23.1) and only `claude` / `codex`. | Rewrite the UI line (`--demo`, temp home, own port), fix versions and agents, add the worktree rules below. | S |
| QA-15 | low | docs | `README.md:9,34,120`, `apps/craftcrew/src/lib.rs:124`, `xtask/src/portable.rs:59,67`, `install.sh:173-174`, `xtask/src/main.rs:37-46`, `Cargo.toml:92`, `clippy.toml:2`, `.stepnotch/ci-linux.sh:3`, `docs/ARCHITECTURE.md:895`, `.stepnotch/project.md:4` | Stale text: "Claude Code and Codex" without Antigravity in the README, CLI help, Linux README and menu entry, installer; "not yet signed and notarized" (it is); comments point at "AGENTS.md › Pravila" and "› Robustness" (the section is "Rules"); "notify-rust needs dbus" (the app uses the pure-Rust backend); `-msvc` where the check uses `-gnu`; project still named "Orkestar". | One docs pass. | S |
| QA-16 | medium | debt | `xtask/src/layers.rs:21-27`, `xtask/src/no_api.rs:34` | Guard rails cover only today's shape: `layers` knows only the UI rules (no L0–L4 order, nothing stops a shipped crate from depending on `craftcrew-testkit`, a new media crate is unchecked); `no-api` knows four hosts and five name parts, none for image or video generation services. `clippy::indexing_slicing` is off although the rule says "index external data with `.get()`": 231 warnings in shipped targets (107 in `apps/craftcrew`, 38 in `ui-egui`). | A layer table every crate must appear in; testkit as dev-dependency only; more hosts and an HTTP-client crate list; decide on the lint per crate. | M |
| QA-17 | low | perf | `Cargo.toml` (no `[profile.*]`) | One `target` after CI is 6.9 GB (test build alone 5.4 GB). With `debug = "line-tables-only"`, no debug info for dependencies and no incremental: 2.8 GB and 39 s instead of 76 s. Twelve worktrees: about 34 GB instead of 83 GB of the 88 GB free. | Lean `dev`/`test` profile in `Cargo.toml`. | S |
| QA-18 | low | debt | `Cargo.toml` (0.9.0), tag `v0.9.0` = HEAD | `--version` has no commit, so every build of the next round says 0.9.0 like the installed release; self-update compares versions only. | Add the short commit and "dirty" to `--version` and the About text. | S |
| QA-19 | low | gap | `xtask/src/smoke.rs:33,36`, `docs/SMOKE.md` | Smoke covers VectorCraft and PhotoCraft with Claude and Codex, plus command lists of eight apps; nothing for the film, sound and effects apps, nothing for `agy`. Last full smoke: 2026-10-16. | Extend smoke and the command fixtures to the media apps and `agy`. | M |
| QA-20 | low | debt | `.stepnotch/ci-linux.sh:3,16-33`, no `.github/` | Two CI definitions that drift: the Linux script skips 14 tests by name and leaves out `craftcrew-app` for a reason that no longer holds; `check-windows` is not part of `ci`; there is no hosted CI. | Mark macOS-only tests in the code, fold the script into `xtask ci`, run `check-windows` when the target is installed. | S |
| QA-21 | low | debt | `crates/testkit/src/releases.rs:230`, `crates/ui-egui/tests/self_update.rs:45`, `common/mod.rs` (`Drop`) | Leftovers and shared paths: the DMG cache in `$TMPDIR/craftcrew-testkit-dmg/` is keyed by the binary's path (one set per worktree, never removed); a fixed `/tmp/craftcrew-test/…` string in a UI test; `Sandbox` cleans up with `ps` + `kill -9` by path prefix. | Key the cache by content, keep it in `target/`; no fixed `/tmp` paths. | S |

## Gaps toward the goal

- **Media work cannot be tested hermetically.** No stand-in for ffmpeg/ffprobe, for installing a
  missing tool, or for an agent that produces an image, audio or video file (QA-10). Every media
  feature of the next round would either go untested or call real tools.
- **Antigravity is not proven against real output** (QA-11), yet the goal names it next to Claude
  and Codex for image and video creation.
- **CI cannot referee many agents.** It stops at the first failure, has four timing-dependent
  tests, and nothing keeps two full runs apart (QA-01, 03, 04, 05, 08).
- **No real-app check for the media apps** (QA-19).
- **Guard rails do not know new crates or new services** (QA-16); a media crate or a generation
  API host would pass `layers` and `no-api` today.
- **Linux has no working update path** (QA-13); Windows and Linux are built, never run.

### Recommendation: how agents in worktrees check their work

1. **One `target` per worktree** (cargo's default); never a shared `CARGO_TARGET_DIR`. Tests build
   `fake-agent` and `fake-craft` with `cargo build` inside the test process, so a shared folder
   makes every test wait on other agents' compiles. Cost: 5–7 GB and about 80 s cold per worktree
   (2.8 GB with QA-17). Remove the worktree and its `target` when the task is merged.
2. **Local loop, narrow:** `cargo fmt --all --check`, `cargo clippy -p <touched crates>
   --all-targets -- -D warnings`, `cargo test -p <crate> [test name]`, then `cargo xtask layers`
   and `cargo xtask no-api` (seconds). Until QA-02 is fixed, export
   `CRAFTCREW_STOP_TIMEOUT_MS=1500` for `cargo test -p craftcrew`.
3. **Run tests in the foreground** (or through the harness's background mode), never as `cmd &`
   or under `nohup`: SIGINT is then ignored and two agents tests fail (QA-03).
4. **The full `cargo xtask ci` belongs to the manager**, after each merge, one run at a time.
   Loaded machines make the timing tests fail, and port blocks can overlap (QA-08).
5. **UI screenshots:** `cargo run -p craftcrew-app -- --demo --control <own port>` with
   `CRAFTCREW_HOME` and `CRAFTCREW_WORKSPACE` in a temp folder; never port 7990 for everyone and
   never against the user's daemon (QA-14).
6. **Not in worktrees:** `cargo xtask bundle`, `smoke`, `record-fixtures`, anything in
   `/Applications`.
7. **The manager hands out** the next migration number (`crates/core/src/db.rs`, latest `020`)
   and one owner per hot file: `crates/core/src/skills.rs`, `crates/recipes/src/catalog.rs`,
   `crates/proto/src/ipc.rs`, `crates/daemon/src/methods.rs`, `apps/craftcrew/src/lib.rs`,
   `crates/core/src/config.rs`, `Cargo.toml`/`Cargo.lock`, `docs/GUIDE.md`,
   `docs/ARCHITECTURE.md`.
8. **Name the start commit in every brief** and keep `TMPDIR` short (the socket path limit is
   103 bytes; a sandbox socket path is about 89 today).

## Proposed tasks

Ordered by value. T1–T4 make CI trustworthy and should land before the parallel round starts.

**T1. Saves from the app reach the daemon in order** (S)
- Why: the only baseline failure, and a real bug (QA-01).
- What: one worker thread with a queue in `DaemonLink` for `save`; the settings test checks that
  both keys were set, in the order sent.
- Files: `crates/ui-egui/src/link.rs`, `crates/ui-egui/tests/settings_screen.rs`.
- Acceptance: a new test sends two saves of one key and the daemon sees them in order; the
  settings binary passes 100 runs in a row; `cargo xtask ci` green.
- Dependencies: none. Parallel with everything except other edits of `link.rs`.

**T2. No 30-second waits in tests** (S)
- Why: 40 % of test time (QA-02).
- What: `Sandbox::env` sets `CRAFTCREW_STOP_TIMEOUT_MS` to a short value; tests about the
  timeout override it.
- Files: `apps/craftcrew/tests/common/mod.rs`, `apps/craftcrew/tests/apps_lifecycle.rs`.
- Acceptance: `transfer`, `run`, `official_mcp` each under 8 s; no test binary sits idle for the
  stop timeout; all tests pass.
- Dependencies: none. Parallel with everything.

**T3. Tests that do not depend on timing or on inherited signals** (S)
- Why: three tests fail without a code change (QA-03, QA-04).
- What: `FAKE_WAIT_FILE` in `fake-agent` (answer only once the file exists) and use it in
  `phases.rs` in place of the 250 ms delay; a testkit probe "is SIGINT ignored" and assertions
  that hold both ways in the two agents tests; injectable stop timings for the turn limit; a log
  line when SIGINT had no effect.
- Files: `crates/testkit/src/fake_agent_run.rs`, `crates/testkit/src/lib.rs`,
  `apps/craftcrew/tests/phases.rs`, `crates/agents/tests/run.rs`, `crates/agents/tests/codex.rs`,
  `crates/agents/src/run.rs`.
- Acceptance: `(trap '' INT; cargo test -p craftcrew-agents)` passes; the phases test passes 30
  runs during a cold build in another folder.
- Dependencies: none. Parallel with T1, T2, T4.

**T4. `cargo xtask ci` that reports everything** (M)
- Why: one failure hides the rest; agents need a fast narrow check (QA-05, QA-20).
- What: order fmt → layers → no-api → clippy → tests; `--no-fail-fast`; time per step; failed
  tests listed at the end; `--locked`; `cargo xtask ci -p <crate>…` for a narrow run; a
  machine-wide lock file so two full runs queue; macOS-only tests marked in the code so
  `.stepnotch/ci-linux.sh` needs no skip list; `check-windows` when the target is installed.
- Files: `xtask/src/main.rs` (new `xtask/src/ci.rs`), `.stepnotch/ci-linux.sh`, `AGENTS.md`.
- Acceptance: with one failing test the run still reaches `layers`/`no-api` and ends with the
  failed test's name and each step's time; a second full run started meanwhile waits.
- Dependencies: none. Parallel with T1–T3.

**T5. Hermetic test environment** (M)
- Why: tests reach the real CLIs and the network, and collide across processes (QA-06–09, 21).
- What: `Sandbox` passes an allowlist of variables; `fake_curl` refuses hosts other than
  loopback and `file://`; TTS tests clear proxy variables; real-CLI checks only with
  `CRAFTCREW_TEST_REAL_CLI=1`; ports leased across processes; one `until` helper with
  `CRAFTCREW_TEST_TIMEOUT_SCALE`; DMG cache in `target/`.
- Files: `crates/testkit/src/{lib.rs,bundle.rs,releases.rs}`,
  `apps/craftcrew/tests/common/mod.rs`, `crates/tts/src/{edge.rs,elevenlabs.rs}` (tests),
  `crates/agents/tests/{claude.rs,codex.rs,permissions.rs}`, `crates/ui-egui/tests/*.rs`.
- Acceptance: the whole suite passes with `http_proxy` pointing at a logging proxy and the proxy
  logs nothing; two full suites side by side pass.
- Dependencies: after T2 and T3 (same files). Not parallel with UI test edits.

**T6. Testkit media pack** (M)
- Why: nothing in the next round's media work can be tested without it (QA-10).
- What: `fake_ffmpeg`/`fake_ffprobe` (log arguments, write a small valid output, scripted
  failures); fixtures (PNG, JPEG, WAV, a few-frame MP4); `FAKE_WRITE_FILES` so `fake-agent`
  "generates" files; a fake dependency installer; `Sandbox` hooks (`CRAFTCREW_FFMPEG`,
  `CRAFTCREW_FFPROBE`, names agreed with the media-tools task).
- Files: `crates/testkit/src/bundle.rs`, new `crates/testkit/src/media.rs`,
  `crates/testkit/src/fake_agent_run.rs`, `crates/testkit/fixtures/media/`,
  `apps/craftcrew/tests/common/mod.rs`.
- Acceptance: a sample test trims a clip through the fake and asserts the arguments and the
  output file with no ffmpeg installed; one test shows a "generated" image landing in the task
  folder.
- Dependencies: hook names from the media-tools task. Parallel with T1–T4.

**T7. AGENTS.md and docs say what is true** (S)
- Why: the current UI instruction can stop the user's daemon (QA-14, QA-15).
- What: safe UI line, real app versions, three agents, worktree rules from this report; README,
  CLI help, Linux README, installer text, stale comments, `ARCHITECTURE.md:895`.
- Files: `AGENTS.md`, `README.md`, `docs/ARCHITECTURE.md`, `apps/craftcrew/src/lib.rs`,
  `xtask/src/{main.rs,portable.rs}`, `install.sh`, `Cargo.toml`, `clippy.toml`,
  `.stepnotch/ci-linux.sh`, `crates/testkit/fixtures/README.md`.
- Acceptance: `grep -rn "Claude Code and Codex"` finds no user-facing line without Antigravity;
  AGENTS.md names `--demo` and a temporary home.
- Dependencies: none. Parallel with everything; merge it first.

**T8. Antigravity first-class in tests** (M)
- Why: QA-11.
- What: record real `agy` output (the user runs `cargo xtask record-fixtures`),
  `FAKE_MCP_CALLS` for `agy`, current versions in the fake.
- Files: `xtask/src/record.rs`, `crates/testkit/src/{fake_agent.rs,fake_agent_run.rs}`,
  `crates/testkit/fixtures/`, `crates/agents/tests/{gemini.rs,permissions.rs}`.
- Acceptance: the `agy` fixtures carry a recorded-on line; an MCP round trip test passes for
  `agy`.
- Dependencies: a recording by the user. Parallel with T1–T7.

**T9. Self-update refuses what it cannot verify** (M)
- Why: QA-12, QA-13.
- What: no install without sums; signature and Team ID check on macOS; Linux archive or a plain
  "by hand" message; tests for the three missing cases.
- Files: `crates/daemon/src/self_update.rs`, `apps/craftcrew/tests/self_update.rs`,
  `crates/testkit/src/releases.rs`, `install.sh`.
- Acceptance: a release without `SHA256SUMS.txt` is refused with a clear message; the Linux
  command no longer points at a script that exits.
- Dependencies: none. Parallel with everything.

**T10. Guard rails for new crates and services** (M)
- Why: QA-16.
- What: every workspace crate has a layer; testkit is dev-only; more API hosts and an
  HTTP-client crate list in `no-api`; a decision on `clippy::indexing_slicing`.
- Files: `xtask/src/{layers.rs,no_api.rs}`, `Cargo.toml`, `docs/ARCHITECTURE.md`.
- Acceptance: a crate missing from the table fails `layers`; a test file with a generation API
  host fails `no-api`.
- Dependencies: none; do it before new crates are added.

**T11. Lean build profile and a build identity** (S)
- Why: QA-17, QA-18.
- What: lean `dev`/`test` profile; commit in `--version` and About.
- Files: `Cargo.toml`, `apps/craftcrew/build.rs` (new), `apps/craftcrew/src/lib.rs`,
  `apps/craftcrew-app/src/main.rs`.
- Acceptance: a fresh `target` after the test build is under 3.5 GB; `craftcrew --version`
  prints `0.9.0 (<commit>)`.
- Dependencies: none. Touches `Cargo.toml`: merge early.

**T12. Smoke and command fixtures for the media apps and `agy`** (M)
- Why: QA-19.
- What: extend `smoke` and add `cargo xtask record-commands`.
- Files: `xtask/src/smoke.rs`, `crates/testkit/fixtures/craft/`, `docs/SMOKE.md`.
- Acceptance: `docs/SMOKE.md` has a dated row per media app.
- Dependencies: run by the user (it spends the subscription). Parallel with everything.

## Not verified

- The historical cause of the three recipes flakes and of `connection_failures`: none failed in
  my runs; the causes above are from reading and from one proven mechanism.
- A real port collision between concurrent test processes (QA-08): by reading only.
- Why exactly the 30 s is paid (which request waits for the fake app): the variable removes it,
  the path was not traced.
- Whether `codex` or `agy` open connections from their tests: none went through the proxy, but
  they may not honour proxy variables.
- Two full suites running side by side in the foreground: my concurrent runs were `&` jobs, so
  their two failures are the SIGINT finding, not proof about load.
- Linux and Windows behaviour (nothing was run there); `cargo xtask bundle` was not run.
- What the GitHub release of `v0.9.0` holds (assets, `SHA256SUMS.txt`): not read.
- Line coverage percentages: no coverage tool was run; only test counts per crate.
- Build numbers come from one run each on a busy machine.
- `cargo xtask smoke` and `record-fixtures` were not run, by the rules of this audit.

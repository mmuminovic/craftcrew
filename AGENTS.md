# CraftCrew — instructions for agents

Before any work, read `docs/ARCHITECTURE.md` (and `docs/APPS.md` when it exists). The work
plan is run by StepNotch (`.stepnotch/`, format in `.stepnotch/CLAUDE.md`).

## Commands

- `cargo xtask ci` — fmt, layers, check that there are no API dependencies, clippy
  `-D warnings` (incl. the panic ban), tests. Every step runs even after a failure; the end lists
  each step's time and the failed tests, each with where it failed and what it said. Must pass
  before a task is done.
  `cargo xtask ci -p <crate>` runs clippy and the tests of that crate only.
- `cargo xtask check-windows` — clippy `-D warnings` for `x86_64-pc-windows-gnu` (needs
  `rustup target add x86_64-pc-windows-gnu`): the workspace still builds for Windows. Not part
  of `ci`; it only checks, nothing runs on Windows from here.
- `cargo xtask bundle [--windows] [--linux] [--dist]` — both programs for Windows (cross-built
  with MinGW-w64, `x86_64-w64-mingw32-gcc`) and Linux x86_64 (cross-built with zig through
  `cargo-zigbuild`, glibc 2.31) into `target/<os>/CraftCrew/` (`--dist`:
  `dist/CraftCrew-windows-x64.zip`, `dist/CraftCrew-linux-x64.tar.gz`);
  `scripts/build-windows-linux.sh` checks the tools and does both.
- `cargo xtask smoke [--generate codex|gemini]` — by hand only, never part of `ci`: both forms
  use the real CLIs on the subscription and append their result to `docs/SMOKE.md`. Without an
  option: the whole chain with the real VectorCraft, PhotoCraft, Claude and Codex in a temporary
  folder (both apps must not be running). `--generate codex|gemini`: one prompt to the real
  `codex` or `agy` asking its own image tool for one picture; it spends a little of the plan's
  image allowance.
- `cargo xtask cli-versions [--probe]` — by hand, not part of `ci`: the version of each installed
  agent CLI against the versions CraftCrew was tested with (`craftcrew_agents::drift::tested`);
  `--probe` also starts each CLI with a task's arguments and an empty prompt. It fails when a CLI
  is outside its range or does not take the arguments.
- `cargo test` variables: `CRAFTCREW_TEST_REAL_CLI=1` also runs the checks that start the
  installed `claude`, `codex` and `agy` (their `--help`, their option parsers, a start with an
  empty prompt; no prompt is sent; without it no test starts them);
  `CRAFTCREW_TEST_TIMEOUT_SCALE=<n>` makes the waits of the UI tests and of
  `craftcrew_testkit::wait_until` n times longer.
- `cargo run -p craftcrew -- <arguments>` — CLI.
- `cargo run -p craftcrew-app -- --demo --control <port>` — desktop app with the control channel,
  on sample data and without a daemon. Without `--demo` the app stops the daemon of its
  `CRAFTCREW_HOME` when it opens and when it closes (by default the user's `~/.craftcrew`).

## Rules

- **The ArtCraft apps' code is never changed.** The repos in `~/Desktop/experiments/*craft`
  are documentation only: you may read them (`docs/control-protocol.md`, `docs/mcp.md`,
  `apps/*/src/main.rs`), never write to them, create branches or run `cargo` in them.
- **No API.** Agents run only as `claude` / `codex` / `agy` (Gemini, Google's Antigravity CLI)
  CLI processes through the monthly subscription. Never add crates for the
  Anthropic/OpenAI/Google API or API keys.
- **Tests don't use the subscription and don't touch the real apps.** Use `fake-agent` and
  `fake-craft` from `craftcrew-testkit`; point `CRAFTCREW_HOME` and `CRAFTCREW_WORKSPACE` at
  temporary folders. Use the installed apps in `/Applications` (on 2026-12-08: VectorCraft
  0.24.1, PhotoCraft 0.23.1) only in `cargo xtask smoke` and when a task explicitly asks for it; never
  quit them, reinstall them or change the user's documents.
- **Never panic in shipped code.** `unwrap`/`expect`/`panic!`/`todo!`/`unimplemented!`/
  `unreachable!` are forbidden by lints outside tests; use `Result`, `?`, `let … else`.
  Index external data with `.get()`. `unsafe` is forbidden (use `rustix`).
- **The UI is thin**: `craftcrew-ui-egui` depends only on `craftcrew-proto` and `craftcrew-ipc`.
  For UI work, look at the result: run the app with `--demo --control <own port>` and with
  `CRAFTCREW_HOME` and `CRAFTCREW_WORKSPACE` in a temporary folder (never against the user's
  `~/.craftcrew`: that stops the user's running daemon; 7990 may be another agent's), send
  `{"id":1,"method":"ui.screenshot","params":{"path":"/tmp/craftcrew.png"}}` and read the PNG;
  cover screens with `egui_kittest` tests. Design sketch: https://claude.ai/artifact/HN8PgRUxtcBiDSzCi9NHeB
- Code, identifiers, comments, and all UI and CLI text are in English.
- The "Dangerously skip permissions" mode is a feature the user wants — implement it
  fully, without hiding or locking it.
- Shell: `mv`/`cp` are interactive aliases on this machine — use `/bin/mv -f` and `/bin/cp -f`.

## Several agents at once (worktrees)

- One `target` folder for each worktree; never a shared `CARGO_TARGET_DIR`. Tests build
  `fake-agent` and `fake-craft` with `cargo build` inside the test process, so a shared folder
  makes every test wait for the other agents' builds. For the same reason, do not edit Rust files
  while a test run of yours is going.
- In a worktree check what you touched: `cargo fmt --all -- --check`, `cargo xtask ci -p <crate>`
  (or `cargo clippy -p <crate> --all-targets -- -D warnings` and `cargo test -p <crate>`),
  `cargo xtask layers`, `cargo xtask no-api`. The whole `cargo xtask ci` runs on the merged
  branch, one run at a time: a second whole run waits for the first (`/tmp/craftcrew-ci.lock`).
- Not in a worktree: `cargo xtask bundle`, `smoke`, `record-fixtures`, anything in
  `/Applications`.
- Files many tasks change (`crates/proto/src/ipc.rs`, `crates/daemon/src/methods.rs`,
  `crates/core/src/skills.rs`, `crates/core/src/config.rs`, `apps/craftcrew/src/lib.rs`,
  `Cargo.toml`, `docs/*.md`) and the next migration number (`crates/core/src/db.rs`) get one
  owner each before the work starts; the others only add where their task says.
- Remove a worktree and its `target` once its branch is merged: one `target` is about 12 GB
  after a whole test run (measured on 2026-12-08), so thirteen of them fill a disk.

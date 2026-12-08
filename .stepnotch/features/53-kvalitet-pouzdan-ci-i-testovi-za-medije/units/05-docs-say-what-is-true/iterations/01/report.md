---
schema_version: 1
iteration: 1
intent: initial
summary: AGENTS.md now names the safe way to run the app (--demo, a temporary home, an own port), the installed app versions, the third agent and the new ci command, and has a short section for work in worktrees; README, Linux README, menu entry, installer text, xtask usage, two stale comments, ARCHITECTURE.md and the project name are corrected. Every changed AGENTS.md line is listed below.
created_at: 2026-12-08T01:27:00Z
criteria_met: [1, 2, 3]
follow_ups:
  - "For the user to look at in AGENTS.md: the No API rule now also names Google beside Anthropic/OpenAI, and the new worktree section says the whole `cargo xtask ci` runs on the merged branch, next to the unchanged sentence that it must pass before a task is done."
  - "Still saying 'Claude Code and Codex' without Gemini, outside this unit's files: the package description in apps/craftcrew-app/Cargo.toml:8, the module comment in apps/craftcrew-app/src/main.rs:1, and the CLI help in apps/craftcrew/src/lib.rs (the platform area changes that one in this wave)."
  - "That the app on the GitHub release page is signed and notarized was not checked (no network request made); the README sentence rests on the installed /Applications/CraftCrew.app and on the build script's defaults."
---

## What was done

### AGENTS.md, every changed line (before -> after)

1. Commands, `cargo xtask ci` (the command changed in unit 03):

       - `cargo xtask ci` — fmt, clippy `-D warnings` (incl. the panic ban), tests, layers,
         check that there are no API dependencies. Must pass before a task is done.
   ->
       - `cargo xtask ci` — fmt, layers, check that there are no API dependencies, clippy
         `-D warnings` (incl. the panic ban), tests. Every step runs even after a failure; the end lists
         each step's time and the failed tests. Must pass before a task is done.
         `cargo xtask ci -p <crate>` runs clippy and the tests of that crate only.

2. Commands, the desktop app:

       - `cargo run -p craftcrew-app -- --control 7990` — desktop app with the control channel.
   ->
       - `cargo run -p craftcrew-app -- --demo --control <port>` — desktop app with the control channel,
         on sample data and without a daemon. Without `--demo` the app stops the daemon of its
         `CRAFTCREW_HOME` when it opens and when it closes (by default the user's `~/.craftcrew`).

3. Rules, No API:

       - **No API.** Agents run only as `claude` / `codex` CLI processes through the
         monthly subscription. Never add crates for the Anthropic/OpenAI API or API keys.
   ->
       - **No API.** Agents run only as `claude` / `codex` / `agy` (Gemini, Google's Antigravity CLI)
         CLI processes through the monthly subscription. Never add crates for the
         Anthropic/OpenAI/Google API or API keys.

4. Rules, the installed apps (only the versions in the brackets changed):

         temporary folders. Use the installed apps in `/Applications` (VectorCraft 0.9.0,
         PhotoCraft 0.7.0) only in `cargo xtask smoke` and when a task explicitly asks for it; never
   ->
         temporary folders. Use the installed apps in `/Applications` (on 2026-12-08: VectorCraft
         0.24.1, PhotoCraft 0.23.1) only in `cargo xtask smoke` and when a task explicitly asks for it; never

5. Rules, The UI is thin:

         For UI work, look at the result: run the app with `--control 7990`, send
   ->
         For UI work, look at the result: run the app with `--demo --control <own port>` and with
         `CRAFTCREW_HOME` and `CRAFTCREW_WORKSPACE` in a temporary folder (never against the user's
         `~/.craftcrew`: that stops the user's running daemon; 7990 may be another agent's), send

6. Added at the end, a new section (nothing before it moved):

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
       - Remove a worktree and its `target` once its branch is merged.

Notes on these lines:
- No existing rule was removed or reworded beyond the facts above. Two changes go a little past a
  plain fact and are named in follow_ups: "Google" in the No API rule (the `no-api` check already
  refuses packages named `gemini` / `genai`), and the worktree line about where the whole ci runs.
- The worktree section is the list from the audit report without two items that units 02 fixed
  (tests no longer need `CRAFTCREW_STOP_TIMEOUT_MS` set by hand, and no longer fail when SIGINT is
  ignored). "Do not edit Rust files while a test run is going" was not in the audit; it comes from
  this wave's work.

### Other files

- `README.md`: the intro names Claude Code, Codex and Gemini (Google's Antigravity CLI, `agy`); the
  paragraph "not yet signed and notarized" now says the app is signed and notarized and that a build
  made with `--no-sign` / `--no-notarize` is blocked the first time; the sign-in sentence adds `agy`;
  Development shows the new order of `cargo xtask ci` and `cargo xtask ci -p <crate>`; the licence
  paragraph adds Google's Antigravity CLI.
- `xtask/src/portable.rs`: the Linux README sentence and the menu entry's `Comment=` name Gemini too.
- `install.sh`: the closing text names the Google AI subscription and `agy`.
- `xtask/src/main.rs` (usage text only): `smoke` and `record-fixtures` say that agy is not in them
  yet; `no-api` names `gemini`/`genai` and `agy`, as the check does.
- `Cargo.toml` comment "AGENTS.md › Pravila" and `clippy.toml` comment "AGENTS.md › Robustness": both
  now "AGENTS.md › Rules".
- `docs/ARCHITECTURE.md`: "Checked on Windows only with `cargo check --target
  x86_64-pc-windows-msvc`" is now `cargo xtask check-windows` (clippy for `x86_64-pc-windows-gnu`);
  the quality-check line describes the new `cargo xtask ci`; `--control 7990` is `--control <port>`.
- `crates/testkit/fixtures/README.md`: the Gemini row and the note under `gemini/` no longer say
  `agy` is not installed (the `models/` files are from agy 1.4.3); a run is still not recorded.
- `.stepnotch/project.md`: `name: Orkestar` -> `name: CraftCrew`, the heading, and "Orkestar ... CLI
  ork, ork daemon" -> "CraftCrew ... CLI craftcrew, craftcrew daemon" in the description (twice).

## Files

`AGENTS.md`, `README.md`, `docs/ARCHITECTURE.md`, `xtask/src/main.rs`, `xtask/src/portable.rs`,
`install.sh`, `Cargo.toml`, `clippy.toml`, `crates/testkit/fixtures/README.md`,
`.stepnotch/project.md`. Commit `03cb247` on `crew/quality`.

## How it was verified

- Criterion 1: `grep -n "demo\|CRAFTCREW_HOME" AGENTS.md` finds the command line and the UI rule;
  the list above is `git diff` of the file, complete.
- Criterion 2: `grep -n "Claude Code and Codex" README.md install.sh xtask/src/portable.rs
  xtask/src/main.rs` finds nothing.
- Facts checked before writing them: `apps/craftcrew-app/src/daemon_start.rs` and `main.rs` (the app
  stops the daemon when it opens and closes; not with `--demo`); the installed apps' Info.plist
  (VectorCraft 0.24.1, PhotoCraft 0.23.1, read only); `xtask/src/no_api.rs` (`agy`, `gemini`,
  `genai`); `xtask/src/smoke.rs` has no mention of agy or Gemini; `scripts/build-macos.sh` (signs and
  notarizes by default, `--no-sign`, `--no-notarize`); `/Applications/CraftCrew.app` has a hardened
  runtime signature with a team identifier and a stapled ticket (`codesign -dv`, `stapler validate`).
- Criterion 3: `cargo fmt --all -- --check` clean; `cargo clippy -p xtask --all-targets -- -D
  warnings` clean; `cargo test -p xtask`: 29 passed; `sh -n install.sh` ok; `cargo xtask layers` and
  `cargo xtask no-api` OK. The only Rust touched is text in `xtask`.

## Not done

- The CLI help (`apps/craftcrew/src/lib.rs`): left to the platform area, as the brief says.
- `apps/craftcrew-app/Cargo.toml:8` and `apps/craftcrew-app/src/main.rs:1` still say "Claude Code and
  Codex"; they are outside this unit's file list.
- The audit's "notify-rust needs dbus" comment: no such text is in the tree any more (the Linux
  script's header was rewritten in unit 03), so there was nothing to change.
- `docs/GUIDE.md` was not reviewed in this unit (not in its file list).

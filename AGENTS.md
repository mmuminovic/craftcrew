# CraftCrew — instructions for agents

Before any work, read `docs/ARCHITECTURE.md` (and `docs/APPS.md` when it exists). The work
plan is run by StepNotch (`.stepnotch/`, format in `.stepnotch/CLAUDE.md`).

## Commands

- `cargo xtask ci` — fmt, clippy `-D warnings` (incl. the panic ban), tests, layers,
  check that there are no API dependencies. Must pass before a task is done.
- `cargo xtask check-windows` — clippy `-D warnings` for `x86_64-pc-windows-gnu` (needs
  `rustup target add x86_64-pc-windows-gnu`): the workspace still builds for Windows. Not part
  of `ci`; it only checks, nothing runs on Windows from here.
- `cargo xtask bundle [--windows] [--linux] [--dist]` — both programs for Windows (cross-built
  with MinGW-w64, `x86_64-w64-mingw32-gcc`) and Linux x86_64 (cross-built with zig through
  `cargo-zigbuild`, glibc 2.31) into `target/<os>/CraftCrew/` (`--dist`:
  `dist/CraftCrew-windows-x64.zip`, `dist/CraftCrew-linux-x64.tar.gz`);
  `scripts/build-windows-linux.sh` checks the tools and does both.
- `cargo run -p craftcrew -- <arguments>` — CLI.
- `cargo run -p craftcrew-app -- --control 7990` — desktop app with the control channel.

## Rules

- **The ArtCraft apps' code is never changed.** The repos in `~/Desktop/experiments/*craft`
  are documentation only: you may read them (`docs/control-protocol.md`, `docs/mcp.md`,
  `apps/*/src/main.rs`), never write to them, create branches or run `cargo` in them.
- **No API.** Agents run only as `claude` / `codex` CLI processes through the
  monthly subscription. Never add crates for the Anthropic/OpenAI API or API keys.
- **Tests don't use the subscription and don't touch the real apps.** Use `fake-agent` and
  `fake-craft` from `craftcrew-testkit`; point `CRAFTCREW_HOME` and `CRAFTCREW_WORKSPACE` at
  temporary folders. Use the installed apps in `/Applications` (VectorCraft 0.9.0,
  PhotoCraft 0.7.0) only in `cargo xtask smoke` and when a task explicitly asks for it; never
  quit them, reinstall them or change the user's documents.
- **Never panic in shipped code.** `unwrap`/`expect`/`panic!`/`todo!`/`unimplemented!`/
  `unreachable!` are forbidden by lints outside tests; use `Result`, `?`, `let … else`.
  Index external data with `.get()`. `unsafe` is forbidden (use `rustix`).
- **The UI is thin**: `craftcrew-ui-egui` depends only on `craftcrew-proto` and `craftcrew-ipc`.
  For UI work, look at the result: run the app with `--control 7990`, send
  `{"id":1,"method":"ui.screenshot","params":{"path":"/tmp/craftcrew.png"}}` and read the PNG;
  cover screens with `egui_kittest` tests. Design sketch: https://claude.ai/artifact/HN8PgRUxtcBiDSzCi9NHeB
- Code, identifiers, comments, and all UI and CLI text are in English.
- The "Dangerously skip permissions" mode is a feature the user wants — implement it
  fully, without hiding or locking it.
- Shell: `mv`/`cp` are interactive aliases on this machine — use `/bin/mv -f` and `/bin/cp -f`.

---
schema_version: 1
iteration: 1
intent: initial
summary: hello answers every version with the daemon's protocol, build id and method list; a version mismatch is IpcError::Protocol and leaves status and shutdown working; an overlong line is answered with an error and the connection stays
created_at: 2026-12-08T01:20:00Z
criteria_met: [1, 2, 3, 4]
follow_ups: ["HelloReply and DaemonStatus got new fields: a test in another branch that builds `HelloReply { protocol, version, pid }` without `..Default::default()` will not compile after the merge (the four existing places in craftcrew-ui-egui are updated).", "By the rule now written down, a new AgentEvent variant that older clients cannot parse (wave 1 adds AgentEvent::Progress) is a reason to bump PROTOCOL_VERSION at the release; nothing was bumped here.", "The window (crates/ui-egui/src/link.rs) shows the protocol error as text only; it could offer to stop the other daemon (unit 03 handles the window's start path)."]
---

# A protocol version that helps

Commit `cd4278a` on `crew/platform`.

## What was done

- **`hello` is never refused over the version.** The daemon answers with its own `protocol`, and the client
  compares (`Client::hello` → `IpcError::Protocol { daemon, client }`). A daemon from before this change refuses in
  words; the client then asks `status` (which answers every version) and still reports `IpcError::Protocol`.
- **`status` and `shutdown` work for every version.** `Ctx` (ipc server) now keeps what a connection said in `hello`
  (`ctx.protocol`); `Service::handle` in the daemon answers a connection of another version only `hello`, `status`
  and `shutdown` (`craftcrew_proto::ipc::ANY_VERSION_METHODS`) and refuses everything else with both numbers and
  what to do. Unit 10 (mandatory `hello`) can build on `ctx.protocol`.
- **`hello` returns `build` and `methods`.** `HelloReply { protocol, version, pid, build, methods }` (both new fields
  `#[serde(default)]`, `HelloReply::has_method`). The build id is `<version>+<16 hex>`: `crates/daemon/build.rs`
  hashes the source the daemon is built from (`src/`, `Cargo.toml`, `build.rs` of every crate but `ui-egui` and
  `testkit`; `skills/`, `templates/`, `recipes/`; `Cargo.lock`). `craftcrew_daemon::BUILD_ID` / `build_id()`
  (`CRAFTCREW_BUILD_ID` in the environment replaces it, for tests). `DaemonStatus` got `build` too, and
  `craftcrew daemon --status` prints it.
- **Overlong lines.** `frame::next_line` reads past an overlong line instead of ending the stream; the server
  answers it with an error under the request's id (`frame::id_of` reads it from how the line starts), logs
  "connection N: a request longer than 32 MiB was refused", and the connection goes on. `write_message` refuses a
  message over 32 MiB before sending anything (`IpcError::TooLong`); an answer that would be too long goes out as a
  short error for that id; an overlong push is sent to nobody and the subscribers stay (before, every subscriber
  would have been dropped). The client's reader does the same for an overlong answer from another daemon.
- **The CLI.** `daemon_client::find` returns `Found::Ours` or `Found::Other { client, daemon }`; `connect` turns the
  second into the protocol error and no longer starts a second daemon beside it; a `hello` refused for another
  reason is an error instead of "no daemon". `craftcrew daemon --status` shows a daemon of another version (pid,
  version, both protocol numbers), `craftcrew daemon --stop` stops it. "stop it by hand" became "holds its lock but
  does not answer on <socket>; end it with `kill <pid>`".
- **When the version goes up** is written on `PROTOCOL_VERSION` (doc comment) and in `docs/ARCHITECTURE.md`
  § The local protocol's version.
- Connection errors in the ipc server are logged at debug level instead of dropped; the stale "pipe" comment is fixed.

## Files

- `crates/proto/src/ipc.rs` — `PROTOCOL_VERSION` rules, `ANY_VERSION_METHODS`, `HelloReply` (+`build`, `methods`, `Default`, `has_method`), `DaemonStatus.build`.
- `crates/ipc/src/frame.rs` — `encode`, `write_line`, `Line`, `next_line`, `id_of`; `crates/ipc/src/client.rs` — `hello_as`, reader; `crates/ipc/src/server.rs` — `Ctx.protocol`, replies to overlong lines, push; `crates/ipc/src/lib.rs` — error texts; `crates/ipc/Cargo.toml` — `log`.
- `crates/daemon/build.rs` (new), `crates/daemon/src/lib.rs` (`BUILD_ID`, `build_id`, the gate in `Service::handle`), `crates/daemon/src/methods.rs` (`hello`, `status`).
- `apps/craftcrew/src/daemon_client.rs`, `apps/craftcrew/src/lib.rs` (`daemon_status`, `daemon_stop`).
- Outside my area, one line each because the struct grew: `crates/ui-egui/src/state.rs`, `crates/ui-egui/tests/{window,prompt_bar,sessions_screen}.rs` (`..Default::default()` in `HelloReply` literals).
- `docs/ARCHITECTURE.md`.

## How it was verified

`export CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`, in the worktree:

- `cargo fmt --all -- --check` — clean.
- `cargo clippy -p craftcrew-proto -p craftcrew-ipc -p craftcrew-daemon -p craftcrew -p craftcrew-ui-egui -p craftcrew-app --all-targets -- -D warnings` — clean.
- `cargo test -p craftcrew-proto -p craftcrew-ipc -p craftcrew-daemon -p craftcrew-ui-egui -p craftcrew-app` — all passed (ipc 17, daemon 34 + 11, the rest unchanged).
- `cargo test -p craftcrew` — 39 test binaries ok, 198 passed, 0 failed.
- `cargo xtask layers` — OK; `cargo xtask no-api` — OK.

Tests by criterion:

1. `daemon tests/daemon.rs::a_client_of_another_protocol_version_can_see_and_stop_the_daemon` (says protocol 2: `IpcError::Protocol` in under 5 s, `config.get` and `config.set` refused, `status` answers, `shutdown` stops the daemon and the lock is free); `ipc server::tests::the_protocol_a_connection_said_stays_with_it`, `a_refusal_in_words_is_a_protocol_error`; `craftcrew tests/daemon.rs::a_daemon_of_another_version_is_named_and_can_be_stopped` (a stand-in daemon that speaks protocol 2: the CLI names it in under 4 s, starts no second daemon, `--status` shows it, `--stop` stops it).
2. `daemon tests/daemon.rs::hello_names_the_build_and_the_methods`.
3. `daemon tests/daemon.rs::an_overlong_request_gets_an_error` (32 MiB + 16 bytes over a raw socket: error with id 5, then `status` on the same connection); `ipc server::tests::an_overlong_request_is_answered_and_the_connection_stays`, `overlong_messages_are_errors_on_both_sides`; `ipc frame::tests::{the_line_after_an_overlong_one_is_read, a_line_of_exactly_the_limit_passes_and_one_more_byte_does_not, the_writer_refuses_what_the_reader_would, ids_from_the_start_of_a_line}`.

## Not done

- `PROTOCOL_VERSION` stays 1: nothing here is incompatible (new optional fields; `hello` answers where it refused).
- `subscribe` is still accepted on a connection of another version (it is handled in the ipc server before the daemon's gate); such a client skips pushes it cannot read.
- Mandatory `hello` is unit 10 and is not part of this.
- Not run: `cargo xtask check-windows`.

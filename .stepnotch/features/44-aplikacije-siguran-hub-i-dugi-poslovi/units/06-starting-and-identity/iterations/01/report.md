---
schema_version: 1
iteration: 1
intent: initial
summary: "An app that still starts is waited for instead of failing its first call, a port answered by another program is no channel, and the daemon reads an app's status once per hub call."
created_at: 2026-12-08
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "The words of a starting app (\"<App> is still starting; send the request again\") were taken from the user's daemon.log (FilmCraft); other apps may word it differently, and then their refusal is passed on as before."
  - "Who listens on a port is asked with `lsof` (or `ss`, Windows `netstat`); the Windows and Linux paths are covered only by parser tests, nothing ran there."
  - "A status is kept for 1.5 s: an app the user quits by hand looks alive for that long; the request to it then fails as a transport error and drops the kept status."
---
## What was done

1. **Starting is not ready** (APP-06). `craftcrew_craft::probe`: `is_starting`, `Readiness {Ready, Starting, Not(ChannelState)}` and `readiness(port, auth, timeout)`; `probe` still answers `Responds` for a starting app (its channel exists). `manage::wait_for_channel` waits until the app answers `ui.inspect` for real (still starting when the channel timeout ends: it goes on with a warning, since the client waits further). `ControlClient::exchange` sends a request refused with "still starting; send the request again" again every 250 ms for up to 30 s (`STARTING_WAIT`, `with_starting_wait`): the app did not run it, so nothing is done twice. That covers the command list read after a start, the check after an install's restart and an agent's first call.
2. **Who answers on the port** (APP-12). `craftcrew_craft::process::listeners(port)` (`lsof -nP -iTCP:<port> -sTCP:LISTEN -Fp`; without `lsof`, `ss -H -ltnp`; Windows `netstat -ano -p tcp`; `None` when it cannot be told) with the parsers `parse_lsof`, `parse_ss`, `parse_netstat`. `scan::status`: when the app runs and the port answers, the listener must be the app's process (its pid, or any process started from its executable); otherwise the state is `RunningWithoutChannel`, the channel `NoAnswer`, and the problem says "port N is answered by another program (pid P, `Name`), not by <App>". Where no tool can say, the answer is trusted as before.
3. **One status per call** (APP-15). `Daemon.statuses` and `app_calls::status(d, app)`: an app's status is kept for 1.5 s and used by the hub's backend, the official tools (`cli`, `server`, `tools`, `ask_tools`), the control client and a transfer. `app_calls::forget_status` drops it after `apps start|stop|restart`, an install, `config set`, a request that did not reach the app and a client made anew.
4. **fake-craft**: `FAKE_STARTING_MS=<ms>` refuses every request with the apps' words for that long after the first one.
5. **Docs**: `docs/APPS.md` (two points under "A failed bind is not visible in the exit code"), `docs/ARCHITECTURE.md` ("An app's status is read once per call").

## Files

`crates/craft/src/{probe,manage,control,process,scan}.rs`, `crates/craft/tests/{scan,control}.rs`, `crates/daemon/src/{lib,app_calls,hub,official,transfer,methods,install}.rs`, `crates/testkit/src/fake_craft/{mod,server}.rs`, `apps/craftcrew/tests/starting.rs` (new), `docs/APPS.md`, `docs/ARCHITECTURE.md`. Commit `3f905b0`.

## How it was verified

In the worktree, with `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`.

- `cargo test -p craftcrew --test starting`: 2 passed. `a_slow_start_reads_the_commands_and_fails_no_first_call`: a fake FilmCraft that says "still starting" for 3 s is started by the hub's first call, `app_commands` answers with the list after at least 2.5 s, the next `app_execute` works, the list is stored, the daemon's log has no "commands were not read", and the command reached the app once. `one_process_list_per_hub_call`: with a `ps` stand-in that counts, an official tool call, `app_execute` and `app_tool` each ask once, `app_commands` (the stored list) not at all, three calls in a row share one, and `apps stop` is seen at once.
- `cargo test -p craftcrew-craft --test scan`: 4 passed, with `another_app_on_the_port_is_not_this_apps_channel` (a fake FigCraft listening on the port VectorCraft is configured for, VectorCraft running: `RunningWithoutChannel` with the problem text; on its own port `RunningWithChannel`).
- `cargo test -p craftcrew-craft --test control`: 20 passed, with `a_request_to_an_app_that_is_still_starting_is_sent_again` (a read and a change wait for the app and run once; an app that never gets ready ends with the app's own error).
- `cargo test -p craftcrew-craft -p craftcrew-testkit -p craftcrew-daemon`: exit 0, 289 passed (with `a_starting_app_is_not_ready` and `who_listens_on_a_port`).
- `cargo test -p craftcrew` (all CLI tests): exit 0, 269 passed.
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`: clean. `cargo xtask layers`, `cargo xtask no-api`: OK.

## Not done

- The restart of an app in the Dangerous mode is untouched (out of scope; the platform agent owns that branch).
- Nothing was checked against a real app.

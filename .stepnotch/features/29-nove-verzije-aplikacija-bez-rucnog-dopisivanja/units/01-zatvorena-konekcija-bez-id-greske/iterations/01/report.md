---
schema_version: 1
iteration: 1
intent: initial
summary: Before each request ControlClient drains what waits on the connection; an id-less error line or EOF means the app gave it up, so the request goes out on a new connection at once
created_at: 2026-10-24T12:00:00+02:00
criteria_met: [1, 2, 3, 4, 5]
follow_ups:
  - "Criterion 6: I did not run the full `cargo xtask ci` / `cargo xtask check-windows` (per the project rule, stepnotch's check runs ci). What passed: `cargo clippy -p craftcrew-craft -p craftcrew-testkit --all-targets -D warnings`, `cargo clippy --target x86_64-pc-windows-gnu -p craftcrew-craft -D warnings` (check-windows leaves testkit out), `cargo fmt --all`, `cargo test -p craftcrew-craft --test control` (13/13) and `cargo test -p craftcrew-testkit --test fake_craft idle`."
  - "Edge case left as is: if the reader's buffer holds half a line while the socket already has the rest plus EOF, the pre-send check says 'alive' (it does not read past a partial line, so nothing is lost); the request then fails as before (NotSent → daemon retry). Rare: the idle line is small and comes in one write."
---

## What changed

**`crates/craft/src/control.rs`**
- `peer_closed` (a 1-byte `peek` on the socket) is replaced by `given_up(&mut reader) -> Gone`:
  sets the reader's socket non-blocking, runs `drain`, and always sets it back to blocking (a
  failure to restore counts as closed).
- `drain` loops: complete lines already in `reader.buffer()` are consumed and checked first
  (bytes there are invisible to a socket `peek`); an `{"ok": false, …}` line without `id` / with
  `id: null` → `Gone::Said(error)`; any other line (late reply with another id, non-JSON) is
  skipped. With an empty buffer it calls `fill_buf()` non-blocking: `Ok([])` → `Gone::Closed`,
  `WouldBlock` → `Gone::No`, `Interrupted` → retry, any other error → closed. A partial line is
  left in the buffer; only a `peek` for EOF behind it is done.
- `connection()`: `Gone::Said` logs `log::info!("<App> closed the idle connection: <error>")` and
  drops the connection; `Gone::Closed` drops it; `Gone::No` still applies the `closes_idle` +
  `IDLE_RECONNECT` rule (unchanged, still used by PhotoCraft and FigCraft).
- `read_reply` / `exchange` unchanged: an id-less error *in reply to a sent request* (connection
  limit, line too long) still becomes `ControlError::NotSent`.
- Module doc comment rewritten for the new behaviour.

**`crates/testkit` (fake-craft)** — new `Profile::idle_close_says` (LightCraft): on the idle
timeout the fake sends `{"ok": false, "error": "control connection idle read timed out; closing
the connection"}` before closing, like LightCraft 0.12+. The other apps still close without a word.

**`crates/craft/tests/control.rs`** (the integration tests for this module live here, next to the
existing `Mock`), three new tests:
- `an_idle_close_announced_without_id_is_seen_before_sending` — fake LightCraft with `idle_ms(200)`:
  `call`, sleep, `call` succeeds (plain `call` does not retry, so a stale send would fail),
  2 commands executed, `connections() == 2` (criteria 1, 2).
- `an_idle_close_line_already_buffered_counts_before_the_socket_closes` — local `TcpListener`: the reply
  and the idle line come in one write and the socket stays open; the second call goes out on a new
  connection (detail 2: data held by `BufReader`).
- `a_late_reply_waiting_before_sending_keeps_the_connection` — the first request times out; a late reply
  `id: 1` and half a line wait on the socket; the second call succeeds on the same connection,
  `connections() == 1` (criterion 4, and the partial line).
- Existing `a_refusal_without_id_means_not_sent` still passes (criterion 3). I checked that the two
  idle-close tests fail with the old `control.rs` (git stash) and pass with the new one.

**`docs/APPS.md`** — § Connection limits table (LightCraft row), § Where the code differs point 2,
§ How CraftCrew sends requests (the "before sending it checks…" bullet, plus the idle-reconnect
bullet now names FigCraft too), and the LightCraft app section's Connection limits: LightCraft 0.12+
closes after 5 min and sends an id-less error line first. Source cited as `IDLE_TIMEOUT` in
`apps/lightcraft/src/control_server.rs` v0.13.0. The local `~/Desktop/experiments/lightcraft`
checkout predates it, so there are no line numbers.

`catalog.rs` was not touched (criterion 5).

---
schema_version: 1
iteration: 1
intent: initial
summary: Settings saves go through one queue and one thread, so the daemon gets them in the order the window made them; the settings binary passed 100 runs in a row.
created_at: 2026-12-08T00:27:00Z
criteria_met: [1, 2, 3]
follow_ups: []
---

## What was done

- `DaemonLink::save` no longer starts a thread per save. It puts the save in a queue; one thread
  (`craftcrew-daemon-saves`, started in `DaemonLink::spawn`) sends them to the daemon one after
  the other. Of two saves of one key the later one now always stays.
- The settings are read again once the queue is empty, not after every save, so a save in between
  does not show old values for a moment.
- If the save thread could not be started, a save answers `LinkEvent::Saved` with an error instead
  of being lost.
- The settings test now checks that the effort reset and the model were both set, in the order
  they were sent (it used to wait for "the last `config.set` is the model").
- New test `saves_of_one_key_reach_the_daemon_in_order`: 60 saves of one key; the daemon must see
  them in order, the last value must stay, and the window must hear the answers in that order.

Only the save path of `link.rs` changed; no public type or method signature changed.

## Files

- `crates/ui-egui/src/link.rs`
- `crates/ui-egui/tests/settings_screen.rs`

Commit `d07e822` on `crew/quality`.

## How it was verified

- The new test fails with the old code (`link.rs` reverted, test kept):
  `assertion left == right failed: the daemon got them in the order they were made`; it passes
  with the fix.
- `settings_screen` test binary 100 times in a row, in the foreground:
  `settings_screen x100: ok=100 bad=0 in 166 s` (load average 13–16 at the time).
- `cargo fmt --all -- --check`: ok.
- `cargo clippy -p craftcrew-ui-egui --all-targets -- -D warnings`: ok.
- `cargo test -p craftcrew-ui-egui`: 91 passed, 0 failed.
- `cargo xtask layers`: `OK: 14 crates, no layer violations.`
- `cargo xtask no-api`: `OK: 513 packages and 359 code files, no API dependencies.`

## Not done

Nothing left out. `request` and `call` in the same file still use a thread per call; the unit
limits the change to the save path.

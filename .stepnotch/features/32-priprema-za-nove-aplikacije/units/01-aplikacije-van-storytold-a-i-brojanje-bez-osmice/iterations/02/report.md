---
schema_version: 1
iteration: 2
intent: improve
summary: cargo fmt, the config test's default release URL, and a fix for a flaky idle-close race in the control client
created_at: '2026-11-07T14:45:00.000Z'
criteria_met: [1, 2, 3, 4, 5]
follow_ups: []
---

- `cargo fmt --all` (releases.rs).
- `apps/craftcrew/tests/config.rs`: the default `updates.release_url` is now `…/repos/{owner}/{app}/releases/latest`.
- Pre-existing flake (also on `main`, about 1 in 6 runs): `crates/craft/tests/control.rs`
  `an_idle_close_line_already_buffered_counts_before_the_socket_closes`. When LightCraft's id-less
  "idle … closing the connection" line reached the socket just after the client reused the connection, the
  second request was answered with that line and failed as `NotSent`. `ControlClient::exchange` now sends such a
  request once more on a new connection, but only when the connection was reused and the app's id-less answer
  says it closed it for being idle. The app never read the request, so this is not sending a change twice.
  The test passed 12 times in a row afterwards.
- `cargo xtask ci`: all checks passed.

---
schema_version: 1
iteration: 1
intent: initial
summary: Hub answers have a size - a screenshot comes back as a copy scaled to fit (1568 px, 400 KB) with the whole file on disk, a long reply is cut to 30 000 characters and saved whole, and base64 data in a reply goes into files.
created_at: 2026-12-08
criteria_met: [1, 2, 3]
follow_ups:
  - "The limits (HubLimits: reply_chars, shot_side, shot_bytes) are constants with a `Hub::with_limits` setter; they are wired to the settings in unit 03, where config.rs is in scope."
  - "The reduced copy is a PNG: a photographic screenshot that does not compress ends at a small pixel size to stay under 400 KB (a 2000 x 1200 noise picture ends near 400 px wide). A JPEG encoder is not in the workspace; adding one (with the image area) would keep more pixels for photos."
  - "`ControlClient::read_reply` still reads a reply of any length into memory before the hub cuts it (the apps cap their replies themselves); a limit there belongs with the client work."
  - "The transfer's own answer (`transfer`) and `app_commands` keep their own compaction; they were already short."
---

## What was done

- `app_screenshot {app, scale?, region?}`: the whole PNG is saved as before in `<task>/screenshots/NN-<app>.png` (and that path goes to the task's events); the answer carries a reduced copy and a `shown` object (`width`, `height`, and for a reduced or partial copy `x`, `y`, `scale` and a note on how a point maps back). `region` is `[x, y, width, height]` in the saved picture's pixels, `scale` a factor up to 1; both are checked before the app is asked. A region outside the picture is an error that names the saved file.
- New `HubBackend::reduce_png(full, view, limits)` with a default that returns the file as it is. The daemon implements it in the new `crates/daemon/src/shrink.rs` with the `png` crate (already a workspace dependency): decode to RGBA, crop, area-average downscale (alpha-weighted), encode as RGB when opaque, and shrink further until the byte limit holds. A picture that already fits is returned byte for byte.
- Replies of `app_execute`, `app_inspect`, `app_ui`, `app_call` are compact JSON (were pretty-printed). A reply over `reply_chars` becomes: `{truncated, chars, full, note, holds}` plus the beginning of the reply, together within the limit; the whole reply is saved (pretty-printed) as `<task>/replies/NN-<app>-<command>.json`. `holds` is an outline of the top-level keys.
- Long base64 strings in a reply (also `data:...;base64,`), wherever they are in the JSON, are written to `<task>/replies/NN-<app>-<command>-<key>.<ext>` (extension from the first bytes) and replaced by a line with the path and size; a PNG among them is also shown, reduced (at most two per reply, at most 16 files per reply). So `ui.screenshot` / `ui.render` without a path through `app_call` no longer returns megabytes of text.
- Results of official tools (`<app>__<tool>`) go through the same bound: texts are cut and saved, JSON texts get their base64 moved to files, an image over the limits is saved whole and replaced by a reduced copy with a note.
- The transfer's screenshot in its answer is reduced the same way. An error text is cut at the limit.
- fake-craft: `FAKE_SCREENSHOT_SIZE=<w>x<h>` sets the size of `ui.screenshot` PNGs.
- The hub's instructions and `docs/ARCHITECTURE.md` (new bullet "An answer has a size") describe the behaviour.

Differences from the brief: the brief lists `crates/daemon/src/app_calls.rs`; `shoot()` there is unchanged (it writes the whole file, which is what must stay on disk) and the reduction lives in a new module `crates/daemon/src/shrink.rs`, called from `crates/daemon/src/hub.rs`.

## Files

- `crates/core/src/hub.rs` - `HubLimits`, `ShotView`, `Reduced`, `HubBackend::reduce_png`, `Hub::with_limits` / `limits`, `HubCall::Screenshot { app, view }`, bounded replies and official results, `reserve_file`, tests.
- `crates/daemon/src/shrink.rs` (new), `crates/daemon/src/hub.rs`, `crates/daemon/src/lib.rs`, `crates/daemon/Cargo.toml` (`png`), `Cargo.lock`.
- `crates/testkit/src/fake_craft/{server,mod}.rs` - `FAKE_SCREENSHOT_SIZE`.
- `apps/craftcrew/tests/hub.rs` - `a_large_screenshot_stays_whole_on_disk_and_comes_back_small`.
- `docs/ARCHITECTURE.md`.

## How it was verified

All in the worktree, `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`:

- `cargo fmt --all -- --check`: clean.
- `cargo clippy -p craftcrew-core -p craftcrew-daemon -p craftcrew-testkit -p craftcrew --all-targets -- -D warnings`: clean.
- `cargo test -p craftcrew-core`: 152 + 6 pass (new: `a_long_reply_is_cut_and_saved_whole` - a reply over 1 MB gives at most 30 000 characters and a path whose file holds the whole reply; `data_in_a_reply_goes_into_a_file`; `a_screenshot_is_saved_whole_and_shown_as_the_backend_reduces_it`; `an_official_tools_result_is_bounded_too`).
- `cargo test -p craftcrew-daemon`: 34 + 8 pass (new `shrink::tests`: a 3024 x 1694 PNG of 20 MB comes back 1568 x 878 under 400 KB; an incompressible picture still fits the byte limit; region, scale, small picture untouched, transparency).
- `cargo test -p craftcrew-testkit`: pass.
- `cargo test -p craftcrew --test hub`: 6 pass, among them the end-to-end test: fake-craft with a 3024 x 1694 window, the file in the task folder is 3024 x 1694 and over 20 MB, the image in the answer is 1568 x 878 and under 400 KB; a region at scale 1 is 640 x 400; `ui.screenshot` without a path through `app_call` gives a file and a picture.
- `cargo test -p craftcrew --test <t>` for `apps_lifecycle`, `approvals`, `gemini`, `official_mcp`, `reviews`, `transfer`, `headless_app`, `permissions`, `run`, `runner`, `recipes`: pass. `mcp_control`: `a_task_handed_over_and_followed` failed once in the first run (the final state after a denied approval, line 113) and passed in six runs after it (three alone, three with the whole file); it does not go through the code changed here as far as I can tell, but I did not find the cause.
- `cargo xtask layers`, `cargo xtask no-api`: OK.

## Not done

- Nothing from the acceptance list is open. Not run: the real apps (by the rules), and the full `cargo xtask ci`.

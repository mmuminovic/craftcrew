---
schema_version: 1
iteration: 1
intent: initial
summary: "Thumbnails decode PNG, JPEG, WebP, GIF, TIFF and BMP on three workers, are keyed by path + width + (mtime, size), retry a failed read when the file changes, and stay under a 256 MB LRU cap; commit 00ba913 on crew/ui"
created_at: 2026-12-08T00:26:00Z
criteria_met: [1, 2, 3, 4, 5]
follow_ups:
  - "The zoom modal (tasks_screen::zoom) still says 'Could not read the screenshot.' for a failed file; the viewer is the image area's task (viewer.rs)"
  - "The Apps and Transfer screens keep their own loading/failed texts; only the chat's shot tile and the task's screenshot grid use the new placeholder"
  - "Not looked at in the running window (no screen changes for PNG, the only format the demo holds); covered by unit tests and the existing kittest suite"
---

## What was done

- `thumbs.rs` rewritten around the `image` crate (features `png`, `jpeg`, `webp`, `gif`, `tiff`, `bmp` only). The format is
  read from the file's first bytes, not its name; a GIF gives its first frame; a photo is turned as its EXIF orientation says.
- Cache key = path + width; each entry remembers the file's stamp (time of change + size). While a picture is shown, a worker
  looks at the file again at most once a second (`RECHECK`): a rewritten file gets its new texture, a deleted file stops
  showing the old one, and a read that failed (missing file, half-written file) is tried again as soon as the stamp changes.
  All file IO (stat and decode) is on the workers; the UI thread only drains answers.
- Three worker threads (`thumbnails-0..2`) share one queue instead of one thread per picture; they stop when the
  `Thumbnails` is dropped. A worker wakes the window only when a picture changed.
- LRU cap `MAX_BYTES` = 256 MB of textures (4 bytes a pixel): the textures asked for the longest ago are dropped first; the
  one just loaded stays. Pictures made in memory (the demo's) are not counted and never dropped.
- New public API besides the kept `get`, `get_sized`, `loaded`, `failed`, `failed_sized`, `insert`:
  `Thumbnails::with_limits(limit, recheck)`, `Thumbnails::preview(ctx, path, max_width) -> Preview {Ready, Loading, Failed}`,
  `Thumbnails::bytes()`, `thumbs::is_image(path)`, `thumbs::is_image_extension(ext)`, `thumbs::IMAGE_EXTENSIONS`,
  `thumbs::load(path, max_width)`, `thumbs::load_bytes(bytes, max_width)`, `thumbs::paint_placeholder(painter, rect, failed)`.
  Removed: `thumbs::decode_png` and the `ColorImage` form of `shrink` (nothing outside the module used them).
- "Cannot preview" is now different from loading: a crossed circle with "No preview" (failed) against a faint picture icon
  (loading), in the chat's `shot` tile and in the task's Screenshots grid.
- `task_detail::list_shots` and `kit::file_tile` use `thumbs::is_image*`, so `screenshots/` shows every supported format.

## Files

- `Cargo.toml`, `Cargo.lock` (workspace dependency `image` 0.25; new in the lock: `image-webp`, `gif`, `color_quant`)
- `crates/ui-egui/Cargo.toml`
- `crates/ui-egui/src/thumbs.rs`, `task_detail.rs`, `sessions_screen.rs` (`shot` only), `tasks_screen.rs` (one placeholder
  line in `side`), `kit.rs` (one match arm in `file_tile`)

## How it was verified

In `/Users/muhamedmuminovic/Desktop/mms/craftcrew-wt/ui`, with `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`:

- `cargo fmt --all -- --check`: clean.
- `cargo clippy -p craftcrew-ui-egui --all-targets -- -D warnings` and `cargo clippy -p craftcrew-app --all-targets -- -D warnings`: clean.
- `cargo test -p craftcrew-ui-egui`: all pass (43 unit tests, 53 integration tests in 19 files; no flaky test seen).
  The tests for this unit, in `thumbs.rs`: `every_still_format_is_decoded` (criterion 1: PNG, JPEG, WebP, GIF, TIFF, BMP),
  `a_rewritten_file_gets_its_new_picture` and `a_missing_file_fails_and_recovers_once_it_is_there` (criterion 2),
  `the_cache_stays_under_its_limit` (criterion 3), plus `the_format_is_read_from_the_file_not_its_name`,
  `a_wide_picture_comes_back_smaller`, `a_photo_is_turned_as_its_exif_says`, `a_file_is_not_looked_at_more_often_than_asked`;
  `task_detail::tests::the_folder_and_texts` now lists `.JPG` and `.webp` screenshots.
- `cargo xtask layers`: "OK: 14 crates, no layer violations" (criterion 4). `cargo xtask no-api`: "OK: 516 packages and 359
  code files, no API dependencies."

## Not done

- Video posters and durations: out of scope here (they come from the daemon, task 07).
- No screenshot of the running app was taken for this unit: nothing visible changes for the demo's in-memory pictures.
- `cargo xtask check-windows` was not run (not in this round's checks).

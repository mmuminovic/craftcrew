---
schema_version: 1
iteration: 1
intent: initial
summary: "New daemon methods media.info (ffprobe) and media.poster (one cached frame through ffmpeg), limited to the workspace and material folders, with stand-in tools for tests (commit 7f9b994 on crew/video)."
created_at: 2026-12-08T14:00:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Wave 2 (task 06): replace Tools::find in crates/daemon/src/media_info.rs with the dependency registry (craftcrew_core::deps)."
  - "The window does not call the two methods yet (UI agent, wave 2). Types for it: craftcrew_proto::media::{MediaInfo, MediaKind, MediaInfoRequest, MediaPosterRequest, MediaPoster}."
  - "The test sandbox (apps/craftcrew/tests/common/mod.rs) sets no CRAFTCREW_FFPROBE / CRAFTCREW_FFMPEG, so a daemon started by other tests would find a real FFmpeg in /opt/homebrew if a test called media.*; only tests/media.rs does, and it sets both."
  - "cargo xtask check-windows was not run."
---

## What was done

- **Types** in the new module `crates/proto/src/media.rs`: `MediaKind` (`video` | `audio` | `image`),
  `MediaInfoRequest {path}`, `MediaInfo {kind, width?, height?, duration_s?, fps?, video_codec?,
  audio_codec?, channels?, bytes}`, `MediaPosterRequest {path, max_px?}`, `MediaPoster {png_path}`,
  and the constants `POSTER_PX` 640, `POSTER_MIN_PX` 64, `POSTER_MAX_PX` 2048.
- **`crates/daemon/src/media_info.rs`** (new), registered in `methods.rs` right after `tts.preview_stop`:
  - `media.info {path}` runs `ffprobe -v error -print_format json -show_format -show_streams -i <path>`
    (20 s at most, killed after that) and reads the answer: a cover picture inside a sound file does
    not make it a video; a still picture is `image` with no length and no frame rate; width and
    height are swapped when the stream is stored on its side (`side_data_list[].rotation` or
    `tags.rotate` of ±90 / 270); fps from `avg_frame_rate`, then `r_frame_rate`.
  - `media.poster {path, max_px?}` takes one frame at 10 % of the duration (the first frame when
    seeking gives nothing), longer side at most `max_px` (clamped to 64–2048, never enlarged), into
    `~/.craftcrew/cache/posters/<key>.png`. The key is 128 bits of FNV-1a over the real path, the
    time of change in nanoseconds, the size and `max_px`. A cached poster is returned without running
    either program. The frame is written to a `.part.png` and renamed. At most 500 posters are kept.
    A sound file answers `no picture: <name> is a sound file`.
  - **Paths:** absolute only; the real path (links followed) must be inside the workspace or inside
    a folder, or be the file, that any task was given as material. For that list I added
    `repo::material_paths` (a `SELECT DISTINCT folders_json FROM tasks`) in
    `crates/core/src/repo/tasks.rs`.
  - **Programs:** `CRAFTCREW_FFPROBE` / `CRAFTCREW_FFMPEG`, then `/opt/homebrew/opt/ffmpeg-full/bin`,
    `/opt/homebrew/bin`, `/usr/local/bin`, then `PATH`. When the variable is set nothing else is
    tried, so a test can also say "not installed". Missing: `ffprobe was not found: install FFmpeg
    (macOS: \`brew install ffmpeg\`) so CraftCrew can read videos and sound`.
- **Test stand-ins** in the new `crates/testkit/src/fake_media.rs`: `fake_ffprobe` (prints
  `<file>.probe.json`, fails like the real one without it), `fake_ffmpeg` (writes `PNG at <-ss>` into
  its output; can be told to fail or to refuse seeking), `set_fake_probe`, `probe_video_with_sound`,
  `probe_sound`.
- `docs/ARCHITECTURE.md`: new section "Media info and posters" before "References from the web",
  and `cache/` with `posters/` in "Folders".

## Differences from the brief

- The brief names two shared files I had to touch beyond `methods.rs`: `crates/core/src/repo/tasks.rs`
  and `repo/mod.rs` (one new read-only query and its export), because the daemon has no other way to
  know the material folders. `crates/daemon/tests/daemon.rs` lists every method, so it got the two names.
- "Folders with material" is read as: everything any task was given with `--folder` (a folder, or a
  single file; for a single file only that file, not its neighbours).
- An `image` kind was added (a PNG or JPG probes as a "video" stream); the brief lists only the fields.

## Files

- New: `crates/proto/src/media.rs`, `crates/daemon/src/media_info.rs`,
  `crates/testkit/src/fake_media.rs`, `apps/craftcrew/tests/media.rs`.
- Changed: `crates/proto/src/lib.rs`, `crates/daemon/src/{lib,methods}.rs`,
  `crates/daemon/tests/daemon.rs`, `crates/core/src/repo/{mod,tasks}.rs`, `crates/testkit/src/lib.rs`,
  `docs/ARCHITECTURE.md`.

## How it was verified

In `/Users/muhamedmuminovic/Desktop/mms/craftcrew-wt/video`, `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`:

- `cargo fmt --all -- --check`: clean. `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test -p craftcrew-proto` (50 passed), `-p craftcrew-testkit` (36 + others, all ok),
  `-p craftcrew-core` (148 + 5), `-p craftcrew-daemon` (42 passed, 1 ignored; 8 integration),
  `cargo test -p craftcrew --no-fail-fast` (40 test binaries ok, none failed).
- `cargo xtask layers`: OK, 14 crates. `cargo xtask no-api`: OK.
- Criterion 1 (stand-in `ffprobe`): `media_info::tests::with_stand_ins::info_of_a_video_with_and_without_sound_a_sound_file_and_no_tool`
  (video with sound, video without sound, sound, a file that is no media, tools missing), and through
  the real daemon `apps/craftcrew/tests/media.rs`: `info_and_poster_of_files_in_the_workspace`,
  `without_ffmpeg_the_error_says_what_to_install`.
- Criterion 2: `a_poster_is_made_once_and_again_when_the_file_changes` (second call runs neither
  program; another size, a changed size and a changed time each give a new poster; no `.part` left),
  plus `sound_has_no_picture_and_failures_say_why`, `poster_names_follow_the_file`,
  `old_posters_go_when_there_are_too_many`.
- Criterion 3: `only_files_in_the_workspace_or_the_material_are_read` (unit: outside, `..`, relative,
  missing, a folder, a link pointing out) and `only_the_workspace_and_the_material_are_read` (through
  the daemon: refused, then allowed once a task has the folder or the file as material; the file
  beside a material file stays refused).
- With the real FFmpeg of this machine (ffmpeg-full 9.1), by hand:
  `cargo test -p craftcrew-daemon --lib -- --ignored real_ffmpeg` passed: a test video made by ffmpeg
  itself reads as 640×360, 30 fps, h264 + aac stereo, about 2 s; the poster is a real PNG of 320×180;
  the PNG reads back as `image`; the WAV has no picture. This test is `#[ignore]` and is not part of
  the normal run.

The full `craftcrew` test run was started in the background (it takes about six minutes); it ended
with exit code 0 and no failed test.

## Not done

- Showing the info and the poster in the window: out of scope (UI agent).
- Loudness and delivery checks: out of scope (media engine).
- `cargo xtask check-windows` not run; the module uses only `std` and `craftcrew_proto::process::command`,
  the stand-in tests are `#[cfg(unix)]`.

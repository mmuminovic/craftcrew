---
schema_version: 1
iteration: 1
intent: initial
summary: The test kit now has five small real media files (33 KB with their ffprobe data), stand-ins for ffmpeg and ffprobe that record arguments and answer with those files, and FAKE_WRITE_FILES so a fake agent "generates" files into its task folder; every CLI test sandbox sets CRAFTCREW_FFMPEG and CRAFTCREW_FFPROBE to the stand-ins.
created_at: 2026-12-08T01:24:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "No shipped code reads CRAFTCREW_FFMPEG / CRAFTCREW_FFPROBE yet (the dependency registry of the ffmpeg-deps area will). The sandbox sets them already; that they reach the registry is untested until it exists."
  - "The stand-in ffmpeg does no media work: its output is always the whole fixture of the output's kind, whatever the filters, codecs or times say. A test asserts the arguments, not the pixels."
---

## What was done

- **Fixtures**, `crates/testkit/fixtures/media/`: `image.png`, `image.jpg`, `image.webp` (one 96x64
  picture), `tone.wav` (0.5 s of 440 Hz, mono, 16 kHz, 16-bit PCM), `clip.mp4` (1 s: five 96x64 frames
  in H.264 at 5 fps with the tone in AAC). `media/probe/<file>.json` holds what the real ffprobe says
  about each, trimmed. Made once with ffmpeg 9.1; the exact commands are in
  `crates/testkit/fixtures/README.md` and the table of files in the docs of `src/media.rs`.
- **`crates/testkit/src/media.rs`** (new): `media_fixtures_dir()`, `media_fixture(name)`,
  `MEDIA_FIXTURES`, `IMAGE_SIZE`, `CLIP_SECONDS`, `CLIP_FRAMES`, `TONE_SECONDS`, `TONE_SAMPLE_RATE`;
  `MediaKind::{of_bytes, of_file}` tells PNG, JPEG, WebP, WAV and MP4 apart by the first bytes, so a
  test checks an output is a real file of its kind; `media_calls(log)` reads what a stand-in was asked;
  `fail_next(dir, tool, stderr)` scripts one failure.
- **Stand-ins**, `fake_ffmpeg(dir)` and `fake_ffprobe(dir)` in `crates/testkit/src/bundle.rs` beside
  the other stand-in programs (shell scripts, the same style):
  - both append every run's arguments to `dir/ffmpeg.log` / `dir/ffprobe.log` and answer `-version`;
  - `ffmpeg` copies the fixture of the output's kind to its last argument (`.png`, `.jpg`/`.jpeg`,
    `.webp`, `.wav`, `.mp4`/`.mov`/`.m4v`; another extension gets an empty file; `-` writes nothing).
    Like the real one it exits 1 for a missing input after `-i`, a missing output folder, and an
    existing output without `-y`;
  - `ffprobe` prints the stored JSON of the fixture of the input's kind with the asked file's own
    path as `format.filename`; `dir/ffprobe.out` replaces the answer with the test's own text;
  - `dir/ffmpeg.fail` / `dir/ffprobe.fail` make the next run (only that one) fail with that text.
- **`FAKE_WRITE_FILES`** in `crates/testkit/src/fake_agent_run.rs`: a JSON object
  `{"<path>": "<source>"}`. A path is taken from the folder the run started in (the task's folder)
  unless it is absolute; folders are made; `{run}` is the run's number as for `FAKE_WAIT_FILE`. A
  source is a media fixture's name, an absolute path to copy, or `text:<content>`. Files are written
  after the wait gate and before any output; a file that cannot be written ends the run with exit 4.
  The per-agent form (`FAKE_WRITE_FILES_CLAUDE`, ...) works like the other variables.
- **Sandbox**, `apps/craftcrew/tests/common/mod.rs`: `Sandbox::new` makes both stand-ins in
  `<tmp>/media-bin`, `env()` sets `CRAFTCREW_FFMPEG` and `CRAFTCREW_FFPROBE`; new `media_bin()`,
  `ffmpeg_calls()`, `ffprobe_calls()`.
- `crates/testkit/fixtures/README.md`: the `media/` folder with the commands, and rows for
  `FAKE_WRITE_FILES` and for `FAKE_WAIT_FILE` (added in unit 2, missing from the table).

Where this differs from the brief: the brief puts the stand-ins in `media.rs`; the two script writers
are in `bundle.rs` with the other stand-in programs (the brief's file list names both files), and
`media.rs` has the fixtures and the helpers that read and script them.

## Files

- New: `crates/testkit/src/media.rs`, `crates/testkit/tests/media.rs`,
  `apps/craftcrew/tests/media_kit.rs`, `crates/testkit/fixtures/media/` (5 media files, 5 JSON files)
- Changed: `crates/testkit/src/bundle.rs`, `crates/testkit/src/fake_agent_run.rs`,
  `crates/testkit/src/lib.rs`, `crates/testkit/fixtures/README.md`,
  `apps/craftcrew/tests/common/mod.rs`

Commit `aa9dfd7` on `crew/quality`.

## How it was verified

In the worktree, with `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`.

- Criterion 1: `crates/testkit/tests/media.rs`, test `a_clip_is_trimmed_through_the_stand_in_ffmpeg`
  runs `-y -ss 0.2 -t 0.5 -i <clip> -c copy <out dir/trimmed.mp4>` through the stand-in and asserts
  the recorded arguments exactly (a path with a space stays one argument) and that the output is an
  MP4. It also covers no overwrite without `-y`, a missing input, a missing folder, a scripted failure
  and an empty argument. The binary was also run with `env -i PATH=/usr/bin:/bin`, where
  `command -v ffmpeg ffprobe` finds nothing: 3 passed.
- Criterion 2: `apps/craftcrew/tests/media_kit.rs`, test
  `a_picture_the_agent_generated_arrives_in_the_task_folder`: `craftcrew run` through the daemon with
  `FAKE_WRITE_FILES_CLAUDE`; the folder the agent ran in equals `task_dir(task, workspace)`, and
  `poster.png` there is byte for byte the PNG fixture; a `text:` file in a subfolder arrives too.
  `every_sandbox_has_stand_ins_for_ffmpeg_and_ffprobe` in the same file covers the sandbox hooks.
- Criterion 3: the fixtures folder is 33,489 bytes (media 29,926 and probe data 3,563); the unit test
  `every_fixture_is_there_small_and_what_its_name_says` fails above 300 KB.
- Criterion 4: `cargo fmt --all -- --check` clean; `cargo clippy -p craftcrew-testkit -p craftcrew
  --all-targets -- -D warnings` clean; `cargo test -p craftcrew-testkit`: 72 passed (66 before);
  `cargo test -p craftcrew --no-fail-fast`: 199 passed, 0 failed (197 before; `Sandbox::new` changed
  for every test there); `cargo xtask layers` and `cargo xtask no-api` OK.

## Not done

- A fake dependency installer (out of scope, the ffmpeg-deps area has it).
- The stand-ins are shell scripts like the other stand-in programs of the test kit, so they do not
  run on Windows. Not checked with `cargo xtask check-windows`.
- `ffprobe` always answers in JSON, whatever output format the arguments ask for; a test that needs
  another format writes `ffprobe.out`.
- Nothing else in the workspace uses the pack yet; joining the stand-in scripts other areas write in
  wave 1 into this one is unit 06 of wave 2.

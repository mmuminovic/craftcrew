---
schema_version: 1
iteration: 1
intent: initial
summary: "The preview player is held as a process and never signalled after it ended; narrate writes and returns <name>.words.json; new hub tool captions_merge; subtitles hold at least 1 s with a 0.2 s linger; one Edge retry on a network error; one MP3-rate constant (commit b671d13 on crew/video)."
created_at: 2026-12-08T12:00:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "MP3 to WAV through ffmpeg instead of afconvert (VID-05) is wave 2, once the dependency registry exists; the narrator still makes a WAV only on macOS."
  - "The retry covers Edge TTS only. ElevenLabs calls are not tried again: a paid synthesis that failed half way could be charged twice."
  - "cargo xtask check-windows was not run for this unit."
  - "crates/ui-egui/src/tasks_screen.rs got one line (the step name of captions_merge); the UI agent may want its own wording."
---

## What was done

1. **Preview process id (VID-04).** `crates/daemon/src/narration.rs`: the daemon no longer keeps the
   player's process id. `State.preview` is a `PreviewSlot` (`Arc<Mutex<Option<Child>>>`) that owns the
   `afplay` process. `keep_player` puts the player in the slot and watches it every 200 ms: when it has
   ended it is reaped (`try_wait`) and the slot emptied, both under the slot's lock. `stop_player` takes
   the player out and signals its process group only when `try_wait` says it still runs; a player that
   ended is reaped and nothing is signalled. Because the process is reaped only by whoever holds it,
   an id kept in the slot always names the player, never a process that got the same id later.
   `stop_preview` (used by `tts.preview_stop`, before a new preview and when the daemon stops) now
   answers `false` after the preview ended.
2. **Words with timings (VID-06).** `write_files` writes `<name>.words.json` beside the `.srt`
   (`craftcrew_proto::captions::Words`: `{language?, duration_ms?, words: [{text, start_ms, end_ms}]}`)
   whenever the provider gave timings. `Said` has a new field `words: Option<PathBuf>`; the hub's
   `narrate` answers `words` and sends a `FileWritten` event for it; `craftcrew tts say` prints the path.
   A taken name counts the words file too (`intro-2.words.json`).
3. **`captions_merge {clips: [{srt, at_s}], name?}`.** New hub tool, defined and handled right after
   `narration_voices` in `crates/core/src/hub.rs`; the work is in the new `crates/core/src/captions.rs`.
   It reads each clip's `.srt` (absolute, or relative to the assets folder; only inside the task's own
   folders after resolving links; at most 200 files of 2 MiB), moves the cues by the clip's start, sorts
   them, ends a cue where the next one starts, numbers from 1 and writes a new `<assets>/<name>.srt`
   (default `captions`, never over a file). Answer: `{srt, subtitles, clips, end_s, shortened?, note?}`.
   Refused in read-only mode, like `narrate`. SRT reading, writing and merging is plain text code in the
   new `crates/proto/src/captions.rs` (shared by the narrator and the hub).
4. **Subtitles (VID-07).** `crates/tts/src/srt.rs`: `MIN_MS = 1000`, `LINGER_MS = 200` and `hold()`:
   each subtitle stays 0.2 s after its last word and at least 1 s, never past the start of the next one
   and never longer than `max_ms`; nothing is shortened. `cues_from_words` is the old grouping, unchanged.
5. **Retry.** `craftcrew_tts::retry_network`: one more try after 0.4 s when a turn fails with a network
   error within 20 s. Used for each Edge turn (the part is spoken again from its start, so no audio or
   word is doubled). A socket dropped without a close frame (`ResetWithoutClosingHandshake`,
   `HandshakeIncomplete`) now counts as a network error instead of a protocol error.
6. **One MP3 constant.** `craftcrew_tts::audio::MP3_BYTES_PER_MS` and `mp3_duration_ms()`; the copies
   in `edge.rs` and the daemon are gone.
7. `skills/voice-over/SKILL.md` tells the agent to use `captions_merge` instead of moving times by hand
   and names the words file; `docs/ARCHITECTURE.md` › Narration describes all of the above.

## Differences from the brief

- The brief lists `crates/proto`; I put the SRT code in a new module `craftcrew_proto::captions` so the
  narrator and the hub share one parser and writer, and the file work of the tool in a new
  `craftcrew_core::captions` so `hub.rs` got only the definition, the enum variant, the parse arm and
  the branch.
- Existing subtitle times change: every narration's `.srt` now ends 0.2 s later (or at 1 s). Three
  existing assertions were updated for that (`crates/tts/src/srt.rs`, `apps/craftcrew/tests/tts.rs`).

## Files

- New: `crates/proto/src/captions.rs`, `crates/core/src/captions.rs`.
- Changed: `crates/daemon/src/narration.rs`, `crates/tts/src/{srt,edge,audio,lib}.rs`,
  `crates/core/src/{hub,lib}.rs`, `crates/proto/src/{lib,ipc,text}.rs`,
  `crates/testkit/src/fake_tts.rs` (`FakeEdgeOptions.drop_first`), `crates/ui-egui/src/tasks_screen.rs`
  (one step name), `apps/craftcrew/src/tts_cmd.rs`, `apps/craftcrew/tests/{tts,hub}.rs`,
  `skills/voice-over/SKILL.md`, `docs/ARCHITECTURE.md`.

## How it was verified

All in `/Users/muhamedmuminovic/Desktop/mms/craftcrew-wt/video`, with `CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`:

- `cargo fmt --all -- --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test -p craftcrew-proto` (49 passed), `-p craftcrew-tts` (54), `-p craftcrew-testkit`,
  `-p craftcrew-core` (147 + 5), `-p craftcrew-daemon` (32 + 8), `-p craftcrew-ui-egui` (all 21 test
  binaries ok), `cargo test -p craftcrew --no-fail-fast` (39 test binaries ok, none failed).
- `cargo xtask layers`: "OK: 14 crates, no layer violations". `cargo xtask no-api`: OK.
- Criterion 1: `narration::tests::stopping_a_preview_signals_nothing_after_the_player_ended` (the player
  ends and the watch forgets it; and the player ends while the watch has not looked yet: in both cases
  the signal function is called 0 times) and `stopping_a_preview_that_plays_ends_its_process_group`.
  End to end through a real daemon: `previews_play_samples_and_stop_the_one_before` in
  `apps/craftcrew/tests/tts.rs` now ends with a player that exits at once, then `tts.preview_stop`
  answers `stopped: false` (run 3 times, passed each time).
- Criterion 2: `srt::tests::no_subtitle_is_shorter_than_a_second_unless_the_next_one_starts`, plus
  `a_subtitle_lingers_after_its_last_word_but_never_into_the_next` and
  `the_hold_never_passes_the_longest_time_or_shortens`.
- Criterion 3: `hub::tests::narrate_writes_into_the_task_folder_and_reports_it` (answer has `words`),
  `narration::tests::a_narration_writes_its_words_beside_the_subtitles`,
  `captions::tests::two_clips_become_one_file_numbered_again` (core),
  `hub::tests::captions_merge_makes_one_file_of_two_clips_in_the_assets_folder`, and through the real
  daemon and fake Edge `the_hub_narrates_into_the_task_folder` (two narrated clips merged into `cut.srt`).
- Retry: `tests::a_network_error_is_tried_once_more` and `edge::tests::a_dropped_connection_is_opened_once_more`.

The two long test runs (`craftcrew-ui-egui`, `craftcrew`) were moved to the background by the tool
after 180 s; they finished with exit code 0 and no failed test.

## Not done

- MP3 conversion through ffmpeg (VID-05): out of this unit by the brief (wave 2).
- No retry for ElevenLabs (see follow-ups).
- `cargo xtask check-windows` not run. The new code uses `std::process::Child` only; the two preview
  tests are `#[cfg(unix)]`.

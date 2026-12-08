---
schema_version: 1
iteration: 1
intent: initial
summary: "A video a session made is a card with its poster, its length and a play mark that plays in the system's player, a sound is a row that plays and stops through the daemon, and without FFmpeg the card stays a plain tile that leads to the Settings."
created_at: 2026-12-08T15:00:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Install media tools opens the Settings screen as a whole: the dependency registry (deps.*) and a Settings section for it were not in the tree at 449a930. Once merged, point media::install_hint at that section."
  - "The missing-FFmpeg state is recognised by the error's text (it names ffmpeg or ffprobe and says not found or install). If the deps area changes the wording, media::says_no_tools follows; a typed error would be better."
  - "Sounds play in the window only on macOS (afplay, as voice previews do); elsewhere the row opens the system's player. A player for Windows and Linux belongs to the daemon."
  - "cargo xtask check-windows was not run."
---
## What was done

- New module `crates/ui-egui/src/media.rs`. `Media` (in `UiState.media`) keeps what the daemon said about each video and sound, by path and size, and the one sound that plays. A screen asks while it draws (`info`, `duration`, `poster`); `CraftCrewApp::ask_media` sends what is wanted through the link (`media.info`, `media.poster {max_px: 640}`), four calls at a time, and the answers come back as `LinkEvent::Media`.
- `video_card`: 168 x 112, the poster (the same thumbnail cache as pictures), a play mark, the length bottom right as a label of its own, the name under it with the "Show in Finder" icon. A click sends `Action::Open(path)` (new), which hands the file to the system's opener. `video_tile` is the same in small for lists.
- `sound_row` and `sound_button`: play, the name, the length ("0:14"; while it plays "0:03 / 0:14"), stop. Play and stop go to the daemon; one sound at a time. A sound of a known length ends by itself, one of an unknown length when `media.playing` (asked every 500 ms while one plays) says nothing is heard.
- Where they are used: a message's results in the chat (videos beside the pictures, sounds as rows, the rest chips), the Files panel and the task's file list (poster or play button in place of the tile, the length before the size), a phase's report (its files and its previews: a preview may be a clip or a sound).
- Without FFmpeg: the first error that says so stops all asking for 20 s, every card is a plain tile by type that still plays, with "Install media tools" on it, which opens the Settings.
- Daemon: `media.play {path}`, `media.playing`, `media.stop` (`crates/daemon/src/media_play.rs`, types in the new `crates/proto/src/playback.rs`). They reuse the narrator's one player slot (`narration::play`, now `pub(crate)`; new `narration::preview_playing`), so a new sound stops the one before and `tts.preview_stop` stops it too. Only files `media.info` would read (`media_info::allowed_file`).
- Demo: the phased session has a draft clip (15 s, with a poster) and its voice-over (14.2 s).
- Docs: `docs/ARCHITECTURE.md` (the three methods and the window's part, added under the media section), `docs/GUIDE.md` ("Videos and sounds").

## Decisions taken without asking

- The brief says a sound plays "through the daemon as tts.preview works today", but the daemon had no method that plays a file, only one that speaks a text. I added `media.play`, `media.playing` and `media.stop` although the brief's Details names only UI files. They are in a module of their own and a proto module of their own; `methods.rs` got three lines before `shutdown`.
- On a platform without afplay the daemon answers with an error and the window opens the system's player for a sound instead (`media::PLAYS_HERE`).
- The cache is keyed by path and size, so a file that was written again is asked about again.
- A failed `media.play` is said as a notice ("Could not play <name>.") with the daemon's text as details.

## Files

- `crates/ui-egui/src/media.rs` (new), `crates/ui-egui/tests/media.rs` (new)
- `crates/ui-egui/src/lib.rs`, `state.rs`, `shell.rs`, `sessions_screen.rs`, `tasks_screen.rs`, `phases_view.rs`, `demo.rs`
- `crates/proto/src/playback.rs` (new), `crates/proto/src/lib.rs`
- `crates/daemon/src/media_play.rs` (new), `crates/daemon/src/lib.rs`, `methods.rs`, `narration.rs`, `media_info.rs`, `crates/daemon/tests/daemon.rs`
- `apps/craftcrew/tests/media_play.rs` (new)
- `docs/ARCHITECTURE.md`, `docs/GUIDE.md`

## How it was verified

- Criterion 1: `crates/ui-egui/tests/media.rs::a_video_shows_its_poster_and_length_and_plays_in_the_system_s_player`: a fake daemon answers `media.info` and `media.poster`; the card is there, "1:12" lies inside it, the poster was decoded, `media.poster` was asked once.
- Criterion 2: the same test clicks Play and reads the path in the opener's log, then the Reveal icon; `a_sound_plays_and_stops` clicks play (the daemon got `media.play {path}`), sees "Stop voice.wav" and the counting length, clicks stop (`media.stop`). End to end with the real daemon and the testkit's stand-in for afplay: `apps/craftcrew/tests/media_play.rs::a_sound_file_plays_is_heard_and_stops`.
- Criterion 3: `without_ffmpeg_the_tile_stays_and_leads_to_the_settings`: the card stays and plays, no length, the daemon is not asked again over 20 frames, "Install media tools" switches to the Settings.
- Unit tests in `media.rs` (5): lengths in words, asking once and again after a change, four at a time, the pause without FFmpeg, one sound at a time.
- `cargo fmt --all -- --check`: clean. `cargo clippy -p craftcrew-proto -p craftcrew-daemon -p craftcrew-ui-egui -p craftcrew-app -p craftcrew --all-targets -- -D warnings`: clean. `cargo test -p craftcrew-proto -p craftcrew-daemon -p craftcrew-ui-egui -p craftcrew-app`: 279 passed. `cargo test -p craftcrew --test media_play --test media --test tts`: 11 passed. `cargo xtask layers` and `cargo xtask no-api`: OK.
- Looked at in the demo (port 7991, temporary home): the Files panel's rows and the phase report's file row and clip card.

## Not done

- The other tests of `craftcrew` (the CLI) were not run, only the three named above.
- The state without FFmpeg was checked by the kittest test only, not by a screenshot: the demo has no such state.
- The sound row on Windows and Linux was not run (the test has that branch, it did not execute here).
- Playing a video inside the window: out of scope by the brief.

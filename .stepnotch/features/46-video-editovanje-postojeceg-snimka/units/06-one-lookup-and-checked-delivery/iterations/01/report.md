---
schema_version: 1
iteration: 1
intent: initial
summary: "media.info, media.poster and the narrator find FFmpeg only through the dependency registry, narration MP3 becomes a WAV through ffmpeg first, and 17 video skills and 150 templates name the media_run probe and check step (commit 7e9c117 on crew/video; media-studio with the image work merged after it as 0832870)."
created_at: 2026-12-08T12:00:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "ffprobe is now found only beside an FFmpeg the registry can use: with an FFmpeg that is too old or does not answer -filters and -encoders, media.info fails with the registry's reason where it used to read the file. That is the contract (one lookup); the Sandbox's default stand-in ffmpeg is such a program, so a test of media.info sets CRAFTCREW_FFMPEG and CRAFTCREW_FFPROBE to fake_media's stand-ins."
  - "The messages changed: 'ffprobe was not found: install FFmpeg (macOS: brew install ffmpeg)' is now 'FFmpeg is not ready: <the registry's reason>. Install it in Settings › Media tools, or with craftcrew deps install ffmpeg, …'. Nothing in the UI crate matched the old text."
  - "The check bullet is one sentence in 150 templates of every area (01 to 06, 10 to 12, 14 to 17) and one checklist item in 16 skills of other areas: a later merge of those files may conflict on that line. The scripts that wrote them are in the scratchpad (video/u6/checks.py, video/u6/skills.py) and can be run again on a clean copy."
  - "Seven narrator templates of 11-voice-music deliver a WAV and ask for nothing measured, so they did not get the bullet."
  - "The real tool pack used for the manual check is the user's own copy in ~/.claude/skills/ffmpeg-skill (4.40.11, the pinned version), read only, named through CRAFTCREW_FFMPEG_SKILL; CraftCrew's own copy in ~/.craftcrew/tools is not installed on this machine."
  - "check always warns that a file has no subtitle track, and warns that an overlay or a silent loop has no sound: the skills say a WARN is fixed or explained."
  - "Voice previews still play only with afplay (macOS); that was not part of this unit."
  - "After the second merge the tests of the UI crate and long_jobs were not run again (clippy for the whole workspace is clean); media-studio has moved once more since (the sessions work), and it merges into this branch without a conflict (tried, not committed)."
---

## What was done

### 1. One lookup

- `crates/daemon/src/media_info.rs`: `Tools::find(d)` asks the registry (`deps::find(d,
  DepId::Ffmpeg)`, `deps::ffprobe(d)`); `TOOL_DIRS` and `find_tool` are gone. Without a usable
  FFmpeg the answer is the registry's own sentence and how to install; an FFmpeg without its
  `ffprobe` is named as that.
- `crates/tts/src/audio.rs`: `to_wav_with_ffmpeg(ffmpeg, mp3, wav)` (`ffmpeg -n -i <mp3> -vn
  -c:a pcm_s16le -f wav <wav>`: same rate and channels, never over a file).
- `crates/daemon/src/narration.rs`: an MP3 goes through the FFmpeg the registry found, then
  through `afconvert` when there is none or it failed, and stays an MP3 with a note when neither
  can (the note asks for FFmpeg only when there was none). FFmpeg is asked for only when there
  is an MP3. `craftcrew doctor` says so on its `afconvert` line.
- No other module of the daemon, `tts` or `core` looks for these programs (searched for fixed
  folders, `PATH` and the variables outside `deps`).

### 2. The check step, by name

- 16 skills got a checklist item (`ai-commercial`, `broll-cutaways`, `captions`, `lower-thirds`,
  `data-video`, `logo-sting`, `explainer-video`, `photo-slideshow`, `product-demo-video`,
  `promo-video`, `spec-ad`, `shorts-cutdowns`, `talking-head-edit`, `ugc-video`, `voice-over`;
  `music-for-video` in the form for sound files): `media_run` with `probe` and with `check`
  (`platform`, or `custom` with the planned `lufs`; `content: true`). `video-editing` names the
  arguments in "Export and check" and in its checklist, and its reference › Platforms says which
  `platform` value each delivery has and what `custom` takes. `delivery-handoff`'s reference
  names the same step. Existing sentences were not reworded.
- 150 templates got one bullet in **Checks** (143 for videos, 7 for sound files): every template
  whose deliverables name an exported video or sound file and which asks for something measured.
  `templates/README.md` has the rule.
- Two tests hold it: `skills::tests::a_skill_with_a_loudness_target_names_the_media_check` and
  `templates::tests::a_builtin_that_asks_for_measured_sound_names_the_check`.
- The names are the real ones: `probe` takes `inputs`, `check` takes `input`, `platform`
  (youtube, shorts, reels, tiktok, x, linkedin, facebook, podcast, broadcast, custom), `lufs`,
  `tp`, `aspect`, `max_duration`, `max_mb`, `content` (read from `media_tools` of the real pack).

### 3. Manual check with the real tools

`apps/craftcrew/tests/delivery_check.rs` (ignored; a sandbox home and workspace, a task without
apps, the hub over `craftcrew mcp --task`), run with FFmpeg 9.1 (ffmpeg-full), Python 3.15.1 and
ffmpeg-skill 4.40.11. Two clips made by ffmpeg in the task's folder.

```
craftcrew deps
  FFmpeg (full build)             ✓ 9.1  /opt/homebrew/opt/ffmpeg-full/bin/ffmpeg
  Python                          ✓ 3.15.1  /opt/homebrew/bin/python3
  Media tool pack (ffmpeg-skill)  ✓ 4.40.11  ~/.claude/skills/ffmpeg-skill

media.info delivery.mp4
  {"kind":"video","width":1920,"height":1080,"duration_s":6.0,"fps":30.0,"video_codec":"h264","audio_codec":"aac","channels":2,"bytes":4829089}

media_run {"tool":"probe","arguments":{"inputs":["delivery.mp4"]}}      ok, 470 ms
  h264 High 1920x1080 16:9, 30 fps constant, yuv420p 8 bit, 180 frames, 6.0 s; aac stereo 48000 Hz

media_run {"tool":"check","arguments":{"input":"delivery.mp4","platform":"youtube","content":true}}   ok, 1495 ms
  duration PASS 6.00s | aspect PASS 16:9 | resolution PASS 1920x1080 | fps PASS 30 | vfr PASS constant
  video codec PASS h264 | colour PASS untagged | file size PASS 4.6 MB | audio PASS aac 2ch 48000Hz
  subtitles WARN none | loudness PASS -14.1 LUFS (-14 ± 2) | true peak PASS -13.0 dBTP (<= -1)
  black PASS 0% | frozen PASS 0.0s | first frame PASS | flashes PASS 0 | frame timing PASS
  silence PASS 0% | dropouts PASS 0            failed 0, warnings 1, ok true

media_run {"tool":"check","arguments":{"input":"faulty.mp4","platform":"youtube","content":true}}     ERROR (the tool's own answer), 1768 ms
  loudness FAIL -33.4 LUFS (-14 ± 2) | black WARN 38% black: 0.00-3.00s
  frozen WARN longest 5.0s: 0.00-3.00s, 3.00-8.00s | first frame WARN luma 0, spread 0.0
  silence PASS 38% silent: 0.00-3.00s | subtitles WARN none      failed 1, warnings 4, ok false
```

Also with the real FFmpeg: `media_info::tests::real_ffmpeg_reads_and_pictures_a_video` (now
named by `CRAFTCREW_FFMPEG` / `CRAFTCREW_FFPROBE`) passes, and
`audio::tests::real_ffmpeg_makes_an_mp3_a_wav`: "12621 bytes of MP3 -> 97136 bytes of WAV,
2022 ms, 24 kHz mono 16-bit", and a second run over the WAV is refused ("File exists"). The
check tool was also tried directly on a sound-only WAV (`custom` with `lufs: -14`: no FAIL), a
silent video and a ProRes 4444 overlay (`custom`: no FAIL, two WARNs). No app, no subscription.

## Acceptance

1. No video module has its own lookup: `media_info.rs`, `narration.rs` and `transcribe.rs` ask
   `crate::deps`; test `the_programs_are_the_ones_the_registry_found`.
2. Every video skill with a checklist names `media_run` with `probe` and `check`, and so do the
   templates; two tests hold it, and the names were read from the real pack.
3. The output is above.
4. Checks below; committed on `crew/video`.

## Checks

- `cargo fmt --all -- --check`: clean. `cargo clippy --workspace --all-targets -- -D warnings`:
  clean (after the second merge).
- Tests after the second merge: proto 66, core 272 and its integration tests, daemon 88
  (2 ignored), testkit, tts 55 (1 ignored), and every test file of `apps/craftcrew/tests` but
  `long_jobs` in three groups: all pass. `long_jobs` and the UI crate passed before this unit
  (unit 05) and nothing they test changed.
- New tests: `with_ffmpeg_the_mp3_becomes_a_wav_without_afconvert`,
  `when_ffmpeg_fails_afconvert_makes_the_wav`, `an_mp3_becomes_a_wav_through_ffmpeg_when_there_is_one`,
  `to_wav_with_ffmpeg_runs_the_program_it_is_given`, `what_is_said_when_ffmpeg_cannot_be_used`,
  `without_ffmpeg_the_error_says_what_to_install` (rewritten).
- `cargo xtask layers`: OK, 14 crates. `cargo xtask no-api`: OK.

## Decisions made without asking

- FFmpeg first, `afconvert` second (also on macOS), so the narrator works the same on every
  system; when FFmpeg fails, `afconvert` is still tried.
- The check is one added line everywhere, in the same words, instead of rewording each
  template's own line about loudness.
- A template gets the line when its deliverables name a file the job exports (takes the user
  brings back do not count) and it asks for something measured.
- `media-studio` was merged a second time (the image work), because both sides changed the list
  of tools a task without apps has; the list is now `apps_list`, `workspace_info`, `transcribe`,
  `image_info`, `images_batch`, `media_tools`, `media_run`.

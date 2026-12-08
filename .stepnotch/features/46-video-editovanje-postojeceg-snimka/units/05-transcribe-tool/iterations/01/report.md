---
schema_version: 1
iteration: 1
intent: initial
summary: "The hub has transcribe: ffmpeg and whisper-cli write a recording's speech as an .srt, a .words.json and a .txt in the assets folder, and FilmCraft's transcript.set takes such a words file in ticks (commits c145bb9 and f09a4c3 on crew/video, media-studio merged in between as b13bc48)."
created_at: 2026-12-08T09:00:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Real speech was not transcribed: this machine has whisper-cli 1.9.6 but no speech model (only whisper.cpp's for-tests-ggml-tiny.bin, which hears nothing). Downloading the model (about 150 MB) is an install the user decides on. The real program's JSON shape and its progress lines were confirmed with the test model; the first run with a real model should be watched (word splitting with -ml 1 -sow, the percent lines)."
  - "skills/talking-head-edit, skills/captions and skills/shorts-cutdowns (ext-skills-media) still describe getting the words inside FilmCraft only; they would gain from the same sentence about transcribe and transcript.set with the path of the .words.json."
  - "The Sandbox's default stand-in ffmpeg (craftcrew_testkit::fake_ffmpeg, quality's) answers only -version, so the dependency registry calls it unknown and deps::find(Ffmpeg) is None in a plain sandbox. Tests that go through the registry set CRAFTCREW_FFMPEG and CRAFTCREW_FFPROBE to fake_media::fake_ffmpeg / fake_ffprobe, which now answer -version, -filters and -encoders. The two sets of stand-ins are still two (quality's wave-2 decision)."
  - "A risky transcribe does not exist (it only writes new files in the assets folder), so the missing approvals for tools without an app do not touch it; a recording outside the readable folders is refused in every mode but Dangerous, like a media tool's input."
  - "The agents' own MCP tool deadlines (agents area, wave 2) must reach the hub's job time, or an agent gives up on a long transcription before the hub answers."
  - "The window shows transcribe as the step 'Wrote down what is said in a recording' (one line in crates/ui-egui/src/tasks_screen.rs, the ui area's file)."
---

## What was done

### The tool

- `crates/proto/src/transcript.rs` (new): `Transcribed` (the three paths, language, length,
  word count, model) and `film_transcript(&Words) -> FilmTranscript`, the words in FilmCraft's
  ticks (254 016 000 per millisecond), one speaker "Speaker 1", empty words dropped, `en-US`
  given as `en`.
- `crates/core/src/transcript.rs` (new): the arguments (`path` absolute or relative to the task
  folder, then the assets folder; links followed; `language` two or three letters, `auto` or
  nothing means detect; `name` letters, digits, `-`, `_`, by default from the file's name),
  `inside` (is the recording in the folders the task may read) and `film_import`, which replaces
  a `transcript` given as the path of a `.words.json` with the words in ticks.
- `crates/core/src/hub.rs`: tool `transcribe {path, language?, name?}` after `captions_merge`,
  also for a task without apps; `HubBackend::transcribe`, `HubCall::Transcribe`. It is decided
  like a media tool (`Policy::media` with the mode of `media_scope`): `MediaEffect::Write`, so
  refused in Read only and run without asking in Standard and Auto; a recording outside the
  readable folders is `MediaEffect::Fenced`, refused in every mode but Dangerous. Three
  `FileWritten` events; the answer names the files, the language, the word count, the length,
  the model, and, when the task has FilmCraft, how to hand the words over.
- In the app-call branch, after the policy decided on the call as written: FilmCraft's
  `transcript.set` whose `transcript` is a string gets the words of that file in ticks
  (`with_words`). An agent cannot write thousands of words as arguments; it names the file.
- `crates/daemon/src/transcribe.rs` (new): programs and model only through the registry
  (`deps::find` of `Ffmpeg`, `Whisper`, `WhisperModel`). ffmpeg makes a 16 kHz mono WAV in
  `cache/transcribe/<run>`, `whisper-cli` runs with `-ml 1 -sow -oj -pp -np`, both stopped when
  the task is cancelled or the time is over. The time is the hub's `[hub] job_minutes` (an hour;
  `CRAFTCREW_TRANSCRIBE_TIMEOUT_MS` for tests). whisper's percent becomes
  `AgentEvent::Progress` of the task through `official::report_progress`, at most every 3 s
  ("transcribe: 40% (talk.mp4)"). The three files are written with `create_new` under the first
  name none of the three has (`talk`, `talk-2`, …). Audit record `transcribe` with the task, the
  source, the three files, language, length, word count, model and seconds.
- Missing program or model: the agent reads "Speech to text is not ready on this computer:
  … Nothing was transcribed. Tell the user: Settings › Media tools (or `craftcrew deps install
  whisper whisper-model`) installs it; the speech model is a download of about 150 MB that the
  user decides on. Do not install anything yourself.", and the user gets one error event per
  task with the same way to install.
- `crates/daemon/src/doctor.rs` was not changed: `craftcrew doctor` already prints the
  registry's `whisper` and `whisper-model` rows with "To install: …".

### Skills and documents

- `skills/video-editing` (step "The words"), `skills/broll-cutaways`, `skills/ugc-video`,
  `skills/voice-over`: `transcribe`, then `transcript.set` with the item id from
  `project.inspect` and the path of the `.words.json`, then `transcript.removePauses` /
  `transcript.createCaptions`.
- `docs/ARCHITECTURE.md`: new section "Speech to text". `docs/GUIDE.md`: a troubleshooting row
  for "Speech to text is not ready".
- Coordinator's extras after the merge: `skills/video-editing` says CraftCrew follows the
  export, to send no `wait`, and to wait on with `app_wait`; `docs/APPS.md` says for FilmCraft,
  EffectCraft and SoundCraft what the hub does (starts and follows, `[hub] job_minutes`) in my
  three refreshed sections, and the fonts chapter no longer says FilmCraft captions are always
  SemiBold (`captions.setStyle` takes `fontStyle` in 0.20.1; SemiBold is the default). No skill
  and no template of mine told agents to send `wait: false`; the three `APP_NOTES` are the
  apps-core agent's text and my test of them passes.

### Stand-ins (testkit)

`fake_media::fake_whisper(dir)` (log, `--help`, a fail switch, a sleep switch, the transcript
to write, progress lines), `set_fake_transcript`, `whisper_transcript`; `fake_ffmpeg` and
`fake_ffprobe` now answer the registry's three questions and `fake_ffmpeg` writes a real WAV.

## Acceptance

1. Tests with a stand-in `whisper-cli`: `apps/craftcrew/tests/transcribe.rs`
   (`speech_becomes_three_files_beside_older_ones_and_an_audit_record`,
   `a_missing_model_says_how_to_install_it_and_tells_the_user_once`,
   `a_missing_program_says_how_to_install_it`, `read_only_and_files_of_others_are_refused`) and
   five tests in `crates/daemon/src/transcribe.rs`.
2. Three files, never over older ones (second run writes `talk-2.*`, the first stay as they
   were), and the audit has the `transcribe` record: the first of the tests above.
3. Words into `transcript.set`: `proto::transcript` tests, `core::transcript` tests, and
   `hub::tests::filmcraft_gets_the_words_of_a_words_file_in_ticks`.
4. Checks below; committed on `crew/video`.

## Checked with the real programs (no app window, no subscription)

FilmCraft 0.20.1, headless (`~/.craftcrew/bin/filmcraft/current/filmcraft-cli`, config and data
in the scratchpad), with a transcript in the shape `film_transcript` makes:

```
file.import                      -> item 1
transcript.set                   -> {"item":1,"words":3}
transcript.inspect               -> the three words, "speaker":"Speaker 1", "source":"imported"
transcript.createCaptions {maxChars:32, lines:1}
                                 -> {"captions":1,"track":8}   ("Hello world. Again", Inter, fontStyle "SemiBold")
transcript.removePauses {minSeconds:0.5, keepSeconds:0.2}
                                 -> {"removed":1,"seconds":0.3,"ticks":76204800000}
```

whisper-cli 1.9.6 with the only model on this machine (the bundled test model) on whisper.cpp's
`jfk.wav`: the JSON has `result.language` and `transcription[]` with `offsets.from/to` in
milliseconds and `text`, and stderr has `whisper_print_progress_callback: progress = …%`, which
is what the daemon reads. That model returns no words, so no real transcript was made.

## Checks

- `cargo fmt --all -- --check`: clean.
- `cargo clippy --all-targets -- -D warnings` for proto, core, daemon, testkit, craftcrew,
  ui-egui: clean.
- Tests: proto 63, core 270 (+ its integration tests), testkit, daemon 80 (2 ignored), ui-egui
  all suites, and every test file of `apps/craftcrew/tests` in five groups (long_jobs included):
  all pass.
- `cargo xtask layers`: OK, 14 crates. `cargo xtask no-api`: OK.

## Decisions made without asking

- The hub expands `transcript.set` from a path; the policy sees the call as the agent wrote it.
- Every task has the tool, also one without apps; relative paths are tried in the task folder,
  then the assets folder.
- One speaker ("Speaker 1"); whisper's notes that are not speech (`[MUSIC]`, `(applause)`, `♪`)
  are dropped; a lone punctuation mark joins the word before it.
- No words heard is an error and nothing is written.
- The time limit is the hub's job time (first ten minutes; changed after the merge).
- `doctor.rs` unchanged (the registry rows already say how to install).
- The missing-tools notice to the user is an error event once per task (a `State` on `Daemon`).

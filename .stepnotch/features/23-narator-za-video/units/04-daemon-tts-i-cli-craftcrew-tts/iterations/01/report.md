---
schema_version: 1
iteration: 1
intent: initial
summary: Daemon tts.* methods (status, voices, languages, models, set/clear key, say, preview) with synthesize_to, CLI `craftcrew tts`, and a Narrator section in `craftcrew doctor`
created_at: 2026-10-18T11:17:36Z
criteria_met: [1, 2, 3, 4, 5, 6, 7]
follow_ups:
  - "Tests were written but not run, per the repo rule (the user runs them). cargo fmt, cargo clippy --workspace --all-targets -D warnings, cargo xtask layers and cargo xtask no-api all pass."
  - "Not caused by this unit: the checks of units 2 and 3 failed in `crates/core/tests/policy.rs::the_table`. A SoundCraft `session.save_as` over another session is Allowed in standard mode, but the test expects otherwise. The failure is in policy code no narrator unit touched, and it stops `cargo test --workspace` early, so the narrator tests may not have run in those checks yet."
  - "`craftcrew tts` has no `preview` command; the brief lists only the daemon methods `tts.preview` and `tts.preview_stop`, which the desktop app (unit 7) will use."
  - "`tts.set_key` refuses to save a key it could not check, for example while offline, not only a key ElevenLabs refused (401). The message says which of the two happened."
---

## What was done

**Proto** (`crates/proto/src/ipc.rs`): new types `SayRequest`, `Said`, `TtsStatus` (with `EdgeStatus` and `ElevenLabsStatus`), `TtsPreview` and `NarrationHealth`.
- `DoctorReport.narration` uses `serde(default)`, so the answer of an older daemon still reads; there is a test for this.
- A round-trip test covers the new messages.

**Daemon** (`crates/daemon/src/narration.rs`, registered in `methods.rs`):
- `State` lives in `Daemon.narration` and holds the credits cache (10 min), the result of the last Edge call, and the preview's process group. The preview is stopped when the daemon shuts down.
- Clients are made from `[narration]` on every call. `curl` comes from `crate::updates::curl()` (`CRAFTCREW_CURL`); `afconvert` and `afplay` come from `CRAFTCREW_AFCONVERT` and `CRAFTCREW_AFPLAY`, defaulting to `/usr/bin/…`.
- `synthesize_to(d, &SayRequest, out_dir, name)` checks the text (empty, or over `max_chars`) and picks provider, voice and language: the request first, then the settings.
  - Edge: a language given without a voice picks the configured voice if it speaks that language, otherwise the first voice of that language from the cached list. The language defaults to the voice's locale.
  - ElevenLabs: the voice comes from the request or `narration.elevenlabs.voice` (an error points to Settings when neither is set). `model_languages` comes from the cached models, so the client does not ask `/v1/models` again. A synthesis invalidates the cached credits.
- How files are written:
  - The file name is cleaned of path characters and extensions.
  - The first free stem (`name`, `name-2`, …) is one where none of `.wav`, `.mp3` or `.srt` exists, and files are opened with `create_new`.
  - PCM is wrapped with `wav_from_pcm16`.
  - MP3 is written as `<stem>.mp3` and converted with `to_wav`. On success the MP3 is removed; on failure the MP3 stays, `note` says why, and the duration is estimated at 6 bytes per ms.
  - `<stem>.srt` is written from the word timings when there are any.
- `tts.status {refresh}`: the key appears only as `key_masked`. Credits are asked with `refresh`, or when none were fetched in the last 10 minutes. Edge's last problem is included.
- `tts.voices {provider?, language?, refresh?}`: cached in `cache/tts/<provider>-voices.json` for 24 h. `refresh` forces a fetch. A failed fetch falls back to the stale copy, unless `refresh` was given.
  - Edge filter: the locale starts with the language.
  - ElevenLabs filter: the voice lists the language (matching on the primary subtag) or lists no languages.
- `tts.languages {provider?}`: Edge's come from the voice catalog; ElevenLabs' are those of `narration.elevenlabs.model`, from `elevenlabs-models.json` (24 h). `tts.models {refresh?}`.
- `tts.set_key {key}`:
  - The key is checked with `subscription()` first. A 401 gives "ElevenLabs refused the key: it was not saved", and nothing is written.
  - On success: `write_key` (0600), the credits are cached, the ElevenLabs voice and model caches are dropped, and the audit gets `tts_key {"action":"set","masked"}`.
  - The log line does not contain the key. Bad params get a fixed message rather than serde's error, which could echo the value.
- `tts.clear_key`: deletes the key, the cached credits and the ElevenLabs lists, and audits `{"action":"clear"}`.
- `tts.say {text, provider?, voice?, language?, out?, name?}` writes to `~/CraftCrew/narration/` by default (`out` accepts `~`), returns `Said`, and audits `narrate {provider, voice, chars, file}`.
- `tts.preview {provider?, voice?, language?, text?}`: it first stops the preview that is playing.
  - An ElevenLabs voice without text: its `preview_url` is downloaded with `curl` into `cache/tts/preview/sample.mp3`, with no synthesis and no credits.
  - Otherwise: the text, or the default sentence ("Zdravo, ja ću biti narator vašeg videa." for bs/sr/hr, else the English one), cut to 300 characters, is spoken into `cache/tts/preview/`.
  - It plays with `afplay` in its own process group, and a thread reaps it. `tts.preview_stop` sends SIGTERM to the group with `rustix` and returns `{"stopped"}`.
- `doctor`: `narration::health` reports the last Edge result, whether the key is set, and whether `afconvert` and `afplay` exist. No service is contacted.

**CLI** (`apps/craftcrew/src/tts_cmd.rs` and `Tts`/`TtsCommand`/`TtsKeyCommand` in `main.rs`, using the same help template as the other commands):
- `status [--refresh] [--json]`, `voices [--provider] [--language] [--refresh] [--json]` (a table of ID, NAME, LANGUAGE, GENDER), `languages [--provider] [--json]`, `models [--refresh] [--json]`.
- `key set` reads the key from stdin, or prompts with echo off (`stty -echo`) in a terminal. It takes no argument, so clap refuses one. `key clear [--yes]` asks for confirmation through the existing `confirm`.
- `say <TEXT|-> [--provider] [--voice] [--language] [--out DIR] [--name] [--json]` prints the audio path with its duration, the SRT path and any note. It uses a 5-minute client timeout.
- `craftcrew doctor` has a "Narrator" section between Apps and Updates:
  - Edge TTS: ✓ worked last time / ✗ the problem / not used yet
  - ElevenLabs: key set or not
  - afconvert and afplay: found or not, and what is lost without each

**Testkit**:
- `fake_afconvert` copies its input to its output and logs its arguments.
- `fake_afplay` logs `<pid> <file>` and runs `exec sleep 5`.
- `FakeElevenLabs` serves `/samples/…` without a key, as voice samples are public.
- The CLI test sandbox points `CRAFTCREW_AFCONVERT` and `CRAFTCREW_AFPLAY` at these stand-ins, so no test plays a sound.

**Tests** (`apps/craftcrew/tests/tts.rs`, against `FakeEdge` and `FakeElevenLabs`):
- Edge `say`:
  - WAV and SRT content, and the MP3 removed after conversion.
  - `narration-2` instead of overwriting.
  - A language without a voice picks a voice of that language; `--out` works.
  - The `narrate` audit, and the too-long-text error.
- Without `afconvert`, the MP3 stays with a note and the 100 ms estimate.
- The key:
  - A wrong key is not saved and not audited. The right key is saved with mode 0600 and shown masked; credits appear in the status.
  - ElevenLabs `say` produces a RIFF WAV of 1 ms with an SRT.
  - No CLI answer, audit record, `daemon.log` line or curl argument contains the key.
  - `key clear` asks first, and `--yes` clears it; `key set <KEY>` as an argument is refused.
- Voices:
  - The Edge and ElevenLabs filters work.
  - The cache saves requests, and `--refresh` asks again.
  - A new key drops the ElevenLabs cache.
  - The table layout, `languages` for both providers, and `models`.
- Previews:
  - An ElevenLabs sample plays without any text-to-speech request.
  - A new preview kills the old `afplay`, and `preview_stop` kills the current one.
  - The default English and Bosnian sentences.
- Doctor: the JSON fields, the ✓ lines, and the ✗ lines after a failed Edge call and a missing `afplay`.

There are also unit tests in `narration.rs` (clean names, free stems, language matching, preview text, cache TTL/refresh/stale fallback) and `tts_cmd.rs` (voice table, status text, provider parsing). The daemon's method-list test includes the nine `tts.*` methods. The `DoctorReport` literals in the ui-egui tests got `narration: Default::default()`.

**Docs**: ARCHITECTURE.md › Narration describes the daemon methods, caches, environment overrides, CLI and doctor. § Folders lists `~/CraftCrew/narration/`.

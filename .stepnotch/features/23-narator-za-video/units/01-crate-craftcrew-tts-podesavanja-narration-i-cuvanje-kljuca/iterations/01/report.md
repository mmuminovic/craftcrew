---
schema_version: 1
iteration: 1
intent: initial
summary: New craftcrew-tts crate (Synthesis, AudioFormat, TtsError, WAV/SRT/key modules), TTS types in proto, [narration] settings, ElevenLabs vars removed from agent env, ARCHITECTURE.md Narration section
created_at: 2026-10-18T10:38:34Z
criteria_met: [1, 2, 3, 4, 5, 6, 7]
follow_ups:
  - "Tests were written but not run, per the repo rule (the user runs them). cargo fmt, cargo clippy --workspace --all-targets -D warnings, cargo xtask layers and cargo xtask no-api all pass."
  - "srt_from_words: a single word longer than max_chars stands alone in its own cue, and a punctuation-only word (Edge reports some) is joined to the word before it, so that cue can be one character over max_chars. Both cases are documented on the function."
  - "narration.edge.rate / pitch are plain text settings with no format check yet; the Edge client (unit 3) should validate them or refuse bad values."
---

## What was done

**`craftcrew-proto`**: new module `crates/proto/src/tts.rs`, re-exported from the crate root (it is declared after `named_enum!`, which it uses):
- `TtsProvider { Edge, ElevenLabs }` is built with `named_enum!`, so it gets `as_str`, `Display`, `FromStr`, serde `edge`/`elevenlabs` and `NAMES`. It also has `display_name` ("Edge TTS", "ElevenLabs") and defaults to `Edge`.
- `TtsVoice`, `TtsLanguage`, `Narrator` and `WordTiming` use `serde(default)`, and their optional fields are skipped when empty. Each has a round-trip test, including partial JSON and an unknown provider.

**`crates/tts` (`craftcrew-tts`, L1)**: depends on proto, serde, serde_json, thiserror and log (tempfile only for dev). It is in `[workspace.dependencies]` and uses `[lints] workspace = true`.
- `lib.rs`: `Synthesis`, `AudioFormat { Mp3, Pcm16 { sample_rate } }`, and `TtsError` with English messages for people. One variant was added beyond the brief: `EmptyKey`, so that writing an empty key has its own message.
- `audio.rs`:
  - `AudioTools { afconvert, afplay }`, defaulting to `/usr/bin/…`.
  - `wav_from_pcm16(samples, rate, channels)` writes the RIFF header by hand and drops a trailing half sample.
  - `wav_duration_ms` walks the chunks using `.get()` and checked arithmetic. It skips unknown chunks such as `LIST`, honours padding, clamps a streamed `data` size to the bytes actually present, and returns `None` for bad input.
  - `to_wav` runs `afconvert -f WAVE -d LEI16 <mp3> <wav>`. Tests use stand-in shell scripts for success, failure with stderr, no output file, and a missing tool.
- `srt.rs`: `srt_from_words(words, max_chars, max_ms)` plus the `MAX_CHARS = 42` and `MAX_MS = 3500` constants.
  - A cue ends at `.?!…` (closing quotes and brackets are ignored), at `, ; : —` once the line is at least half of `max_chars`, and before the next word would pass `max_chars` or `max_ms`.
  - Timestamps use the `HH:MM:SS,mmm` format.
  - Tests cover empty input, one word, hours, punctuation, quotes, punctuation-only words, long text (no line over 42 characters, no cue over 3.5 s, no lost word, sequential numbering), slow speech and an overlong word.
- `key.rs`: `key_file`, `read_key`, `write_key`, `delete_key` (returns `true` if there was a key) and `masked` (`sk_…a1b2`; counts characters, not bytes).
  - The key is written atomically: a temp file opened with `OpenOptions::mode(0o600)` and explicitly re-chmodded, then renamed. If the tokens folder is missing it is created with 0700.
  - The key is trimmed; an empty key is an error. The key is never logged.
  - Tests check that the file mode is 0600 and the folder 0700, that a 0644 file and a leftover temp file are tightened, that no temp file remains, and that empty keys and empty files are handled.

**`crates/core/src/config.rs`**:
- `Config.narration: Narration` with `EdgeNarration` and `ElevenLabsNarration`, defaults exactly as in the brief, and the commented `[narration]`, `[narration.edge]` and `[narration.elevenlabs]` sections in `DEFAULT_TOML`.
- New `Kind::Float { min, max }` for `speed` (0.7–1.2), `stability` and `similarity` (0–1). A hand-written integer such as `speed = 1` is accepted too.
- `narration.provider` is a `Choice(TtsProvider::NAMES)`, so an unknown provider is refused by both `config set` and `load`. `max_chars` accepts 1–100000.
- All 17 keys are added to `KEYS`; the existing `keys_match_the_config_struct` test covers that they match the struct. The new `narration_settings` test covers set/get through the nested tables, kept comments, invalid values (file unchanged), an unknown key, a hand-edited bad provider and an integer float.

**`crates/agents/src/env.rs`**: `NARRATION_VARS = ["ELEVENLABS_API_KEY", "XI_API_KEY"]` are removed from every agent's environment, and `extra` cannot bring them back (tested).
- `is_removed` is now `is_billing(name) || NARRATION_VARS`.
- `doctor` (`crates/daemon/src/doctor.rs`) now uses `is_billing`, so an ElevenLabs key in the user's shell is not reported as a variable that "would bill an API instead of the subscription". Its test covers this.

**`docs/ARCHITECTURE.md`**:
- New `## Narration` section: providers, settings, where the key lives and that an agent never sees it, the hub tools `narrate` and `narration_voices`, and the files produced (WAV/SRT, with the `.mp3` kept as a fallback).
- § Stack now names the `wss` exception (`tungstenite` + `native-tls`) and `afconvert`.
- New `tts/ craftcrew-tts L1` row in the repo structure table.
- `tokens/` in § Folders now mentions the key, and `TtsProvider` is listed under Key types.

No HTTP or TLS crate was added.

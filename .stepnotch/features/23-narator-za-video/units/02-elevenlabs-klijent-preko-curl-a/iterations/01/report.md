---
schema_version: 1
iteration: 1
intent: initial
summary: ElevenLabs client over curl (voices, models, subscription, with-timestamps synthesis) with the key only on curl's stdin, TtsModel/TtsCredits in proto, FakeElevenLabs and fixtures in testkit
created_at: 2026-10-18T10:47:51Z
criteria_met: [1, 2, 3, 4, 5, 6]
follow_ups:
  - "Tests were written but not run, per the repo rule (the user runs them). cargo fmt, cargo clippy --workspace --all-targets -D warnings, cargo xtask layers and cargo xtask no-api all pass."
  - "Synthesis uses --max-time 180 instead of 60, because a 5000-character text can take ElevenLabs longer than a minute. Listing requests use 60 as the brief says."
  - "ElevenLabs has a struct field beyond the brief: `tmp_dir` (~/.craftcrew/cache/tts), where the POST body file goes. The daemon (unit 4) passes Paths::dir(Dir::Cache)/tts."
  - "When ElevenOpts::model_languages is None and a language is set, synthesize asks /v1/models first. The daemon's model cache (unit 4) should fill model_languages to save that request."
---

## What was done

**`craftcrew-proto`**: `TtsModel { id, name, languages: Vec<TtsLanguage> }` and `TtsCredits { used, limit, resets_at_ms }` are in `tts.rs`, re-exported from the crate root and from `craftcrew-tts`, with a round-trip test.

**`crates/tts/src/elevenlabs.rs`**:
- `ElevenLabs::new(curl, base_url, key, tmp_dir)`. A custom `Debug` hides the key.
- `ElevenOpts` holds `model`, `language`, `stability`, `similarity`, `speed`, `max_chars` and `model_languages`. Its defaults match `[narration.elevenlabs]`.
- `voices()`: `GET /v2/voices?page_size=100`, then `&next_page_token=<percent-encoded>` while `has_more`, at most 10 pages.
  - `voice_id` → `id`. Entries without one are skipped.
  - `name` → `name`; `labels.gender` → `gender`.
  - `labels.accent` and `labels.description` are joined into `description`; the top-level `description` is the fallback.
  - `verified_languages[].language` plus `labels.language` → `languages`, deduplicated.
  - The first verified `locale` → `locale`; a non-empty `preview_url` → `preview_url`.
- `models()`: only entries with `can_do_text_to_speech: true`, with their `languages[].language_id` and `name`.
- `subscription()`: `character_count`, `character_limit` and `next_character_count_reset_unix` (converted to ms). Missing fields give 0 or `None` rather than an error.
- `synthesize(text, voice_id, opts)`:
  - Refuses before sending anything: an empty text (`Refused`), a text over `max_chars` characters (`TooLong`), an empty voice (`Refused`, pointing to Settings › Narrator).
  - `POST /v1/text-to-speech/{voice}/with-timestamps?output_format=pcm_24000` with `text`, `model_id` and `voice_settings {stability, similarity_boost, speed}`.
  - `language_code` is sent only when the model lists the language (from `model_languages`, or asked with `models()`). The match is case-insensitive and on the primary subtag, so `bs-BA` is sent as the model's `bs`.
  - The answer becomes `audio_base64` decoded, `Pcm16 { sample_rate: 24000 }`, and words built from the per-character `alignment`. A word is the run of characters up to a space, from its first character's start to its last character's end, in ms.
- **Transport**: `curl -sS --max-time N -K - -w '\n%{http_code}' [--data-binary @<file>] <url>`.
  - stdin carries `header = "xi-api-key: <key>"`, plus `header = "Content-Type: application/json"` for a POST. The key is escaped for curl's config syntax.
  - An empty key gives `NoKey` and a key with a control character gives `BadKey` (a line break could inject config lines); both return before curl starts.
  - The POST body is written to `cache/tts/elevenlabs-<pid>-<n>.json` (0600, folder 0700) and removed by a drop guard, also on errors.
  - The status is read from the end of stdout, so error bodies stay readable.
- **Errors**:
  - `quota_exceeded` (even on 401) or 402 → `Quota(detail.message)`.
  - 401 → `BadKey`.
  - 429, `too_many_concurrent_requests` or `system_busy` → `RateLimited`.
  - 400, 404 or 422 → `Refused(message)`. `detail` can be an object, a string or a FastAPI list of `msg`.
  - Other statuses → `Network("ElevenLabs answered with error N: …")`.
  - curl exit codes 6, 7, 28 and 35/60 get messages for people.
  - Every message goes through `redact`, which replaces the key if it appears. Log lines name only the method, path and status.

**`craftcrew-testkit`**:
- `fake_tts.rs` adds `FakeElevenLabs::start() -> (SocketAddr, FakeElevenLabs)`. It is a minimal HTTP/1.1 server on `127.0.0.1:0` that reads headers and the `Content-Length` body and answers `Expect: 100-continue`.
  - It serves the five fixtures by path. Page 2 is chosen by the encoded `next_page_token`.
  - It checks `xi-api-key` against `FakeElevenLabs::KEY` (otherwise 401 `invalid_api_key`), returns 404 for unknown paths, and supports `respond(prefix, status, body)` overrides.
  - It records every request (`FakeRequest` with `header()` and `json()`) and stops on drop.
- Fixtures are in `fixtures/tts/elevenlabs/` and documented in the fixtures README.

**Tests** (in `elevenlabs.rs`; all against the fake server through `fake_curl`, which logs curl's argv):
- Two voice pages with the field mapping and the exact page paths.
- Models filtering; subscription values and missing fields.
- The synthesize body (`model_id`, `language_code`, `voice_settings`), PCM bytes and word timings; the body file is removed.
- Language left out when unsupported or unset; `model_languages` saves the `/v1/models` request.
- Limits checked before sending: too long, empty text or voice, no key, a key with a line break.
- The curl argv never contains the key or `xi-api-key`; every call has `-K -`; the server got the key in a header; `{:?}` hides the key.
- 401, 402, quota on 401, 429, 422 (list detail), 500, and an error body that echoes the key (redacted).
- A captured `log` logger checks that no log line contains the key.
- Connection refused (exit 7), a missing curl, non-JSON answers and no audio.
- Helper tests.

**Docs**: the Narration section of ARCHITECTURE.md describes the client, how the key reaches curl, and the error mapping.

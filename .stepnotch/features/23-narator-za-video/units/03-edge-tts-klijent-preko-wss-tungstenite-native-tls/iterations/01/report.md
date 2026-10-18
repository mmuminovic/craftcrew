---
schema_version: 1
iteration: 1
intent: initial
summary: Edge TTS client (Sec-MS-GEC token, voice list over curl, wss synthesis with tungstenite + native-tls, chunking, 403 clock retry) and FakeEdge WebSocket server with fixtures
created_at: 2026-10-18T11:01:53Z
criteria_met: [1, 2, 3, 4, 5, 6]
follow_ups:
  - "Tests were written but not run, per the repo rule (the user runs them). cargo fmt, cargo clippy --workspace --all-targets -D warnings, cargo xtask layers and cargo xtask no-api all pass."
  - "Nothing was checked against the real Edge TTS service. The headers, the SSML shape, the long voice name and the token follow the edge-tts package; a manual `cargo xtask smoke` should confirm them when the user asks."
  - "Not caused by this unit: the unit 2 check (`cargo xtask ci`) failed in `crates/core/tests/policy.rs::the_table`. A SoundCraft `session.save_as` over another session is Allowed in standard mode, but the test expects otherwise. Neither narrator unit touched the policy code; it looks like it came in with the SoundCraft commits."
  - "tungstenite is also a normal dependency of craftcrew-testkit (plain ws, no TLS), because the brief puts the fake server there. The native-tls feature is enabled only by craftcrew-tts."
---

## What was done

**Dependencies**: `tungstenite 0.30`, `native-tls 0.2` and `sha2 0.11` are in `[workspace.dependencies]`, each with a comment explaining why.
- The workspace entry for tungstenite has `default-features = false, features = ["handshake"]`. `craftcrew-tts` adds `native-tls`.
- sha2 0.11 shares `digest 0.11` with tungstenite's sha1.
- `cargo tree -p craftcrew-tts` has no tokio and no OpenSSL. Everything is blocking and runs on `std::thread`.

**`crates/tts/src/edge.rs`**: `Edge::new(curl, url, voices_url, client_version)`.
- `sec_ms_gec(now_unix_s)` takes the seconds since 1601, rounds them down to 300 s, multiplies by 10⁷, appends `TRUSTED_CLIENT_TOKEN`, and returns the SHA-256 in upper-case hex. The test values were computed with Python's hashlib using the same formula.
- `catalog()` returns voices and languages from one request; `voices()` and `languages()` wrap it.
  - The request is `curl -fsS` to `<voices_url>?trustedclienttoken=…&Sec-MS-GEC=…&Sec-MS-GEC-Version=1-<v>` with Edge's User-Agent.
  - Voice fields: `ShortName` → id; `DisplayName`, else the name parsed from `FriendlyName` ("Aria") → name; `Locale` → `locale` and `languages`; `Gender`; `ContentCategories` and `VoicePersonalities` → description.
  - Languages are unique locales sorted by code, each named from `FriendlyName` ("Bosnian (Bosnia and Herzegovina)").
  - A 403 (curl exit 22) gives `Refused` pointing to `narration.edge.client_version`.
- `synthesize(text, voice, rate, pitch)`:
  - Checks `rate` (`[+-]` then 1–3 ASCII digits then `%`), `pitch` (same, ending in `Hz`) and the voice's characters by hand before connecting. Any mismatch is `Refused`.
  - Turns line breaks and tabs into spaces, drops other control characters, and escapes `& < > " '`.
  - Splits the text into pieces of at most 4000 escaped bytes. A piece is cut after a sentence end in its second half, else after the last whole word, else inside the word (never stuck).
  - Each piece is one turn on its own connection, as edge-tts does. The connection gets the query `TrustedClientToken`, `Sec-MS-GEC`, `Sec-MS-GEC-Version` and a 32-hex `ConnectionId`, plus the headers `Origin`, `User-Agent`, `Pragma`, `Cache-Control` and `Accept-Language`.
  - `client_tls_with_config` gets a `native-tls` connector only for `wss`. The `TcpStream` comes from `connect_timeout`; a clone of it sets the read and write timeouts to the time left of 60 s per turn.
  - Each turn sends `speech.config` and `ssml` with JavaScript-style `X-Timestamp` values (the ssml one ends with `Z`). The SSML uses the voice's long name, `Microsoft Server Speech Text to Speech Voice (en-US, AriaNeural)`, as edge-tts converts it; `xml:lang` comes from the voice.
  - Reading: `audio.metadata` WordBoundary entries become words (100 ns → ms). Binary messages carry a 2-byte big-endian header length; only `Path:audio` data is kept, and a malformed message is `Protocol`. `turn.end` ends the turn.
  - No audio before `turn.end` is `Protocol("no audio came …")`. Every WebSocket or IO error becomes `Network` or `Protocol`.
  - A later piece's words are moved by the earlier pieces' length: the last word's `Offset + Duration`, or the MP3 length at 48 kbit/s CBR (6 bytes per ms) when that is longer, since it includes the trailing silence. With the fake server the word end decides, as the brief describes.
- **403 at the handshake**: the code reads `Date`, stores the clock difference in an `AtomicI64` (kept for later calls and for the voice list), and tries exactly once more.
  - A second 403, or a 403 without `Date`, gives `Refused("Edge TTS refused the request; Microsoft may have changed it — check narration.edge.client_version")`.
- Dates are formatted and parsed without a date crate: the civil/days conversions are copied, because `craftcrew-tts` cannot depend on core. HTTP dates are parsed with bounds checks and never panic.
- `curl_failure` in `elevenlabs.rs` now takes the service name, and Edge reuses it.

**`craftcrew-testkit`**:
- `FakeEdge::start()` and `start_with(FakeEdgeOptions { refuse_first, refuse_always, date, no_audio })` run on `127.0.0.1:0` and use `tungstenite::accept_hdr` over plain `ws://`.
  - The handshake requires `TrustedClientToken`, `Sec-MS-GEC` and `Origin`, otherwise 403. A refusal carries the configured `Date`.
  - Every connection is recorded with its path, headers and text messages; `query()`, `header()` and `ssml()` read them.
  - Each `ssml` gets `turn.start`, two WordBoundary `audio.metadata` messages ("Hello" 100–500 ms, "world" 550–1050 ms), `hello.mp3` in two `Path:audio` messages plus an empty one, and `turn.end`.
- The voice list is served by a `FakeElevenLabs` HTTP server inside `FakeEdge`. `…/voices/list` needs no xi key: it returns `voices.json` when both tokens are present and 403 otherwise, and `respond` overrides still apply.
- Fixtures are in `fixtures/tts/edge/`: `voices.json` with the four required voices, `en-US-GuyNeural` and one entry without a ShortName, and `hello.mp3` with 600 fake bytes. They are documented in the fixtures README.

**Tests** (in `edge.rs`):
- A known token, including the 5-minute window.
- Voices and languages mapping, and the voice list's query and User-Agent.
- A refused voice list and a non-JSON voice list.
- Synthesis bytes and words, plus every query parameter, header and message of the handshake and turn, including the exact SSML.
- Escaping and cleaning, seen in the SSML.
- Long text: three or more pieces, each at most 4000 bytes and ending at a sentence; no text lost; audio repeated once per piece; words moved by 1050 ms per piece.
- A 403 retry with the token an hour ahead, kept for the next call.
- A second 403 gives the client_version error after exactly 2 connections; a 403 without `Date` is not retried.
- No audio.
- Bad rate, pitch, voice or text is refused with no connection made.
- Closed ports and bad URLs.
- Unit tests for `signed_amount`, `escape_xml`, `clean_text`, `split_text` (including multi-byte characters and the case where not even one character fits), voice names, message parsing (bad binary headers) and date round trips.

**Docs**: ARCHITECTURE.md › Narration describes the Edge protocol, the token, the 403 retry and the chunking. The `wss` exception in § Stack was already added in unit 1.

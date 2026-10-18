---
schema_version: 1
id: 17d8f02a-d244-4dc3-97a1-829707e32896
slug: crate-craftcrew-tts-podesavanja-narration-i-cuvanje-kljuca
title: 'Crate craftcrew-tts, podešavanja [narration] i čuvanje ključa'
order: 1
status: done
current_iteration: 1
unit_base: 7abf26d49c13461af4e179f3532904fd024aba47
git_base: 7abf26d49c13461af4e179f3532904fd024aba47
acceptance:
  - >-
    Crate `crates/tts` (`craftcrew-tts`) je u workspace-u, zavisi samo od proto
    + serde/ thiserror/log, i `cargo xtask layers` / `no-api` ga prihvataju
  - >-
    `TtsProvider`, `TtsVoice`, `TtsLanguage`, `Narrator`, `WordTiming` su u
    `craftcrew-proto` sa serde round-trip testovima (`edge`, `elevenlabs`)
  - >-
    `wav_from_pcm16`, `wav_duration_ms` (bez panike na lošem ulazu) i
    `srt_from_words` imaju unit testove; `to_wav` poziva zamjenjivi `afconvert`
  - >-
    Ključ se piše u `tokens/elevenlabs` sa pravima 0600 (test provjerava mode),
    čita i briše; `masked` pokazuje samo zadnja 4 znaka
  - >-
    `[narration]`, `[narration.edge]`, `[narration.elevenlabs]` su u `Config` i
    `DEFAULT_TOML` sa komentarima; `config set narration.edge.voice …` radi,
    nepoznat `provider` je greška
  - >-
    `ELEVENLABS_API_KEY` i `XI_API_KEY` se brišu iz okruženja agenata (test u
    `craftcrew-agents`)
  - >-
    ARCHITECTURE.md ima sekciju Narration, izuzetak za `wss` u § Stack i red za
    `craftcrew-tts`
priority: normal
tags:
  - narrator
estimate: null
depends_on: []
checks: []
---

## Context
Prva jedinica naratora. CraftCrew (Rust, edition 2024, bez tokio-a, sve kroz `std::thread`)
dobija text-to-speech preko dva provajdera: **ElevenLabs** (REST, plaćeno, API ključ) i
**Microsoft Edge TTS** (besplatni "Read aloud" endpoint preko `wss`). Ova jedinica postavlja
temelj na koji se kače provajderi (sljedeće dvije jedinice), daemon, hub i UI: novi crate,
zajednički tipovi, podešavanja, čuvanje ključa i pretvaranje zvuka. Pravila repoa koja važe:
bez `unwrap`/`expect`/`panic!`/`unreachable!` izvan testova (lintovi), bez `unsafe`, kod i
komentari na engleskom, eksterni podaci se indeksiraju sa `.get()`. "No API" pravilo
(ARCHITECTURE.md › Hard rules 2) se odnosi samo na Anthropic/OpenAI: ElevenLabs je dozvoljen,
ali ključ nikad ne smije stići do agenta.

## What to do
1. Napravi crate `crates/tts/` (`craftcrew-tts`, L1, zavisi samo od `craftcrew-proto`,
   `serde`, `serde_json`, `thiserror`, `log`; provajderi će dodati svoje zavisnosti). Dodaj
   ga u `[workspace.dependencies]` u root `Cargo.toml`, lintove `[lints] workspace = true`.
2. U `craftcrew-proto` (`crates/proto/src/lib.rs` ili novi modul `tts.rs`, re-export) dodaj
   tipove koje dijele daemon, CLI i UI:
   - `TtsProvider { Edge, ElevenLabs }`, serde `edge` / `elevenlabs`, `as_str`,
     `display_name` ("Edge TTS", "ElevenLabs"), `FromStr`.
   - `TtsVoice { id, name, locale: Option<String>, languages: Vec<String>, gender:
     Option<String>, description: Option<String>, preview_url: Option<String> }` — `id` je
     Edge `ShortName` (`en-US-AriaNeural`) ili ElevenLabs `voice_id`.
   - `TtsLanguage { code, name }` (Edge: locale `bs-BA`; ElevenLabs: ISO 639-1 `bs`/`en`).
   - `Narrator { provider: TtsProvider, voice: Option<String>, language: Option<String> }`
     (izbor sesije; `None` = podrazumijevano iz podešavanja).
   - `WordTiming { text, start_ms: u64, end_ms: u64 }`.
   Svi sa `serde(default)` gdje ima smisla i round-trip testom.
3. U `craftcrew-tts`: `pub struct Synthesis { pub audio: Vec<u8>, pub format: AudioFormat,
   pub words: Vec<WordTiming> }`, `pub enum AudioFormat { Mp3, Pcm16 { sample_rate: u32 } }`,
   `pub enum TtsError` (thiserror): `NoKey`, `BadKey`, `Quota(String)`, `RateLimited`,
   `Network(String)`, `Refused(String)`, `Protocol(String)`, `TooLong { max: usize }`,
   `Io(String)` — poruke na engleskom, za ljude ("ElevenLabs refused the key: check it in
   Settings › Narrator").
4. Modul `audio`: `wav_from_pcm16(samples: &[u8], rate, channels=1) -> Vec<u8>` (RIFF
   zaglavlje ručno), `wav_duration_ms(&[u8]) -> Option<u64>` (čita `fmt `/`data` chunk-ove
   sa `.get()`, nikad ne panikuje na lošem fajlu), i `to_wav(tools: &AudioTools, mp3: &Path,
   wav: &Path) -> Result<(), TtsError>` koji pokreće `afconvert -f WAVE -d LEI16 <mp3>
   <wav>`. `AudioTools { afconvert: PathBuf, afplay: PathBuf }` sa default `/usr/bin/…`,
   zamjenjivo u testovima (kao `Tools` u `crates/craft/src/install.rs`).
5. Modul `srt`: `srt_from_words(words, max_chars=42, max_ms=3500) -> String` — grupiše riječi
   u titlove (lomi na `.?!`, na zarezu kad je red dug, nikad preko `max_chars`), format
   `HH:MM:SS,mmm --> …`. Testovi: prazno, jedna riječ, interpunkcija, dugi tekst.
6. Modul `key`: `read_key(paths) -> Result<Option<String>>`, `write_key(paths, key)` (fajl
   `~/.craftcrew/tokens/elevenlabs`, kreiran sa `0600` preko `OpenOptions::mode`, folder
   `tokens/` već postoji kao `Dir::Tokens` sa 0700 u `crates/core/src/paths.rs`; prima putanju
   foldera da crate ne zavisi od core-a), `delete_key`. Ključ se trimuje, prazan je greška.
   `fn masked(key) -> String` ("sk_…a1b2", zadnja 4 znaka) za prikaz. Ključ se nikad ne
   loguje.
7. Podešavanja u `crates/core/src/config.rs`: nova sekcija `pub narration: Narration`
   (`#[serde(default)]`) i dopuna `DEFAULT_TOML` sa objašnjenjima:
   ```toml
   [narration]
   provider = "edge"            # edge | elevenlabs
   max_chars = 5000             # most characters in one narrate call

   [narration.edge]
   language = "en-US"
   voice = "en-US-AriaNeural"
   rate = "+0%"                 # -50%..+100%
   pitch = "+0Hz"
   url = "wss://speech.platform.bing.com/consumer/speech/synthesize/readaloud/edge/v1"
   voices_url = "https://speech.platform.bing.com/consumer/speech/synthesize/readaloud/voices/list"
   client_version = "130.0.2849.68"

   [narration.elevenlabs]
   model = "eleven_multilingual_v2"
   voice = ""                   # voice_id
   voice_name = ""              # shown in the app
   language = ""                # ISO 639-1; empty: the model detects it
   speed = 1.0
   stability = 0.5
   similarity = 0.75
   url = "https://api.elevenlabs.io"
   ```
   `craftcrew config get/set narration.edge.voice …` mora raditi kao za ostale ključeve
   (provjeri kako `config::set` hoda kroz ugniježđene tabele i da validira `provider`).
8. `crates/agents/src/env.rs`: dodaj `ELEVENLABS_API_KEY` i `XI_API_KEY` u listu varijabli
   koje se brišu iz okruženja svakog agenta (pored `ANTHROPIC_API_KEY` …), sa testom.
9. `docs/ARCHITECTURE.md`: nova sekcija `## Narration` (provajderi, gdje je ključ, alati
   huba, fajlovi koje pravi, da agent nikad ne vidi ključ) i u § Stack: "Network: … the
   system `curl` (no TLS crates), except Edge TTS synthesis over `wss`: `tungstenite` +
   `native-tls` (macOS Security.framework)". U tabeli "Repo structure and layers" red
   `tts/ craftcrew-tts L1 text to speech: ElevenLabs (curl) and Edge TTS (wss), WAV, SRT`.

## Details
- `AudioFormat::Pcm16` je za ElevenLabs `pcm_24000` (sirovi s16le mono), koji se umota u WAV
  bez spoljnih alata; Edge vraća MP3 i ide kroz `afconvert`. Kad `afconvert` ne postoji ili
  padne, pozivalac zadržava `.mp3` i to kaže (to rješava jedinica 5).
- `wav_duration_ms` = `data_len / (rate * channels * bytes_per_sample)`.
- Nemoj dodavati nikakav HTTP/TLS crate u ovoj jedinici.
- Pravilo repoa: piši testove, ali ne pokreći test suite; `cargo fmt` i `cargo clippy` smiju.
- Shell: `mv`/`cp` su interaktivni aliasi — koristi `/bin/mv -f`, `/bin/cp -f`.

## Out of scope
ElevenLabs klijent (jedinica 2), Edge klijent i `tungstenite` (jedinica 3), metode daemona i
CLI (jedinica 4), alat huba (jedinica 5), izbor po sesiji (jedinica 6), UI (jedinice 7 i 8),
skillovi (jedinica 9).

---
schema_version: 1
id: 6961d118-75e9-4663-8b04-0d3adad2a3ff
slug: elevenlabs-klijent-preko-curl-a
title: ElevenLabs klijent preko curl-a
order: 2
status: done
current_iteration: 1
unit_base: 4c036579f1c43f3dc0907567d0daa5a336c6711a
git_base: 4c036579f1c43f3dc0907567d0daa5a336c6711a
acceptance:
  - >-
    `ElevenLabs::voices` čita sve strane `/v2/voices` (test sa dvije strane
    lažnog servera) i mapira id, ime, pol, jezike i `preview_url`
  - >-
    `models` vraća samo TTS modele sa jezicima; `subscription` vraća
    iskorištene/ukupne znakove i vrijeme resetovanja
  - >-
    `synthesize` šalje `model_id`, `voice_settings` i `language_code` (samo kad
    ga model podržava) i vraća PCM 24 kHz + vremena riječi iz `alignment`
  - >-
    Ključ ide curl-u samo kroz stdin (`-K -`), nikad u argv; nijedna greška ni
    log ne sadrži ključ (test)
  - >-
    401/402/429/422 daju `BadKey`/`Quota`/`RateLimited`/`Refused` sa porukom za
    ljude
  - >-
    `FakeElevenLabs` u `craftcrew-testkit` sa fiksturama u
    `fixtures/tts/elevenlabs/`; testovi ne zovu pravi servis
priority: normal
tags:
  - narrator
estimate: null
depends_on: []
checks: []
---

## Context
Druga jedinica naratora. Crate `craftcrew-tts` (iz prve jedinice) već ima tipove
`TtsVoice`, `TtsLanguage`, `WordTiming` (u `craftcrew-proto`), `Synthesis { audio, format,
words }`, `AudioFormat::{Mp3, Pcm16 { sample_rate }}`, `TtsError` i podešavanja
`[narration.elevenlabs]` (`model`, `voice`, `language`, `speed`, `stability`, `similarity`,
`url` = `https://api.elevenlabs.io`). Mreža u CraftCrew-u ide preko sistemskog `curl`-a, ne
TLS crate-ova (vidi `crates/craft/src/releases.rs::fetch` i `curl_failure`). Ključ je u
`~/.craftcrew/tokens/elevenlabs` i nikad ne smije biti u argumentima procesa, logu ili
poruci greške.

## What to do
1. Modul `crates/tts/src/elevenlabs.rs` sa `pub struct ElevenLabs { curl: PathBuf, base_url:
   String, key: String }` i metodama:
   - `voices() -> Result<Vec<TtsVoice>, TtsError>`: `GET /v2/voices?page_size=100` (sa
     `next_page_token` dok `has_more`), najviše 10 strana. Mapiranje: `voice_id` → `id`,
     `name`, `labels.gender`, `labels.accent`/`labels.description` → `description`,
     `verified_languages[].language` (+ `labels.language`) → `languages`, `preview_url`.
   - `models() -> Result<Vec<TtsModel>, TtsError>` (`GET /v1/models`): samo oni sa
     `can_do_text_to_speech`, `TtsModel { id, name, languages: Vec<TtsLanguage> }` iz
     `languages[].language_id` / `name`. `TtsModel` dodaj u proto.
   - `subscription() -> Result<TtsCredits, TtsError>` (`GET /v1/user/subscription`):
     `TtsCredits { used: u64, limit: u64, resets_at_ms: Option<i64> }` iz `character_count`,
     `character_limit`, `next_character_count_reset_unix` (sekunde → ms). U proto.
   - `synthesize(text, voice_id, opts: &ElevenOpts) -> Result<Synthesis, TtsError>`:
     `POST /v1/text-to-speech/{voice_id}/with-timestamps?output_format=pcm_24000`, tijelo
     `{"text", "model_id", "language_code"?, "voice_settings": {"stability",
     "similarity_boost", "speed"}}`. Odgovor `{audio_base64, alignment: {characters,
     character_start_times_seconds, character_end_times_seconds}}` → `audio` (base64
     dekodirano, `base64` crate iz workspace-a), `format: Pcm16 { sample_rate: 24000 }`,
     `words` sastavljene iz karaktera (riječ = niz karaktera do razmaka; start prvog, end
     zadnjeg karaktera, u ms).
2. Ključ curl-u preko stdin-a: `curl -sS --max-time 60 -K - <url>` i u stdin piši
   `header = "xi-api-key: <key>"` (+ `header = "Content-Type: application/json"`). Stdin je
   tada zauzet konfiguracijom, pa tijelo POST-a piši u privremeni fajl u `cache/tts/` sa
   0600, šalji ga kao `--data-binary @<file>` i obriši ga poslije poziva. Uz `-w
   "\n%{http_code}"` čitaj status sa kraja izlaza umjesto `-f`, da tijelo greške ostane
   dostupno.
3. Greške: 401 → `BadKey`; 402 ili `detail.status == "quota_exceeded"` → `Quota(detail.message)`;
   429 → `RateLimited`; 422 → `Refused(detail.message)`; ostalo → `Network(...)` po uzoru na
   `curl_failure` (kodovi 6, 7, 28, 35/60). Ni jedna poruka ne sadrži ključ (test).
4. `language_code` šalji samo kad je postavljen i model ga podržava (`models()` →
   `languages`); inače izostavi (multilingual modeli prepoznaju jezik sami). Tekst duži od
   `max_chars` → `TooLong`.
5. Lažni server u `crates/testkit/src/fake_tts.rs`: `FakeElevenLabs::start() -> (addr,
   handle)` nad `std::net::TcpListener` na `127.0.0.1:0`, minimalni HTTP/1.1 (čita zaglavlja i
   `Content-Length` tijelo), odgovara na putanje iznad fiksture-ima iz
   `crates/testkit/fixtures/tts/elevenlabs/*.json` (voices strana 1 i 2, models,
   subscription, with-timestamps sa kratkim PCM-om), provjerava `xi-api-key` (pogrešan → 401)
   i bilježi primljene zahtjeve da test vidi tijelo. `base_url` klijenta pokazuje na
   `http://127.0.0.1:<port>`.

## Details
- Proces se pravi sa `Command::new(curl)`, `stdin(Stdio::piped())`; nikad `-H "xi-api-key:
  …"` u argumentima. Test: argv curl-a (preko lažnog curl skripta ili provjerom `Command`
  argumenata) ne sadrži ključ.
- JSON parsiraj u `serde_json::Value` i čitaj sa `.get()`; nepoznata polja se ignorišu,
  nedostajuća daju prazne vrijednosti, ne grešku (osim `audio_base64`).
- Prave ElevenLabs servise testovi nikad ne zovu.
- Pravilo repoa: piši testove, ali ne pokreći test suite; `cargo fmt` i `cargo clippy` smiju.

## Out of scope
Edge TTS (jedinica 3), keš glasova i metode daemona (jedinica 4), pretvaranje u WAV i
pisanje fajlova (jedinica 5), UI (jedinica 7).

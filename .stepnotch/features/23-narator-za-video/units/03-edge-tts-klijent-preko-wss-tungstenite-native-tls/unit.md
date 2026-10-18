---
schema_version: 1
id: 581fd38e-7889-4437-b876-669598585733
slug: edge-tts-klijent-preko-wss-tungstenite-native-tls
title: Edge TTS klijent preko wss (tungstenite + native-tls)
order: 3
status: done
current_iteration: 1
unit_base: 0ce02730b39faf72394d765a9372e5ca593a9aee
git_base: 0ce02730b39faf72394d765a9372e5ca593a9aee
acceptance:
  - >-
    `tungstenite` (native-tls), `native-tls` i `sha2` su dodati samo u
    `craftcrew-tts`, bez tokio-a; `no-api` i `layers` prolaze
  - '`sec_ms_gec` daje očekivani heks za poznato vrijeme (unit test)'
  - >-
    `Edge::voices` mapira ShortName, ime, locale i pol iz fiksture; `languages`
    daje jedinstvene locale-e sa imenima
  - >-
    `synthesize` protiv `FakeEdge` vraća spojene MP3 bajtove i vremena riječi u
    ms; dugi tekst se šalje u više dijelova sa pomjerenim vremenima
  - >-
    Prvi 403 sa `Date` daje jedan ponovni pokušaj sa ispravljenim tokenom; drugi
    daje grešku koja pominje `narration.edge.client_version`
  - >-
    XML escape i provjera `rate`/`pitch` su pokriveni testovima; nevažeći ulaz
    nikad ne panikuje
priority: normal
tags:
  - narrator
estimate: null
depends_on: []
checks: []
---

## Context
Treća jedinica naratora. Microsoft Edge "Read aloud" je besplatan, ali **nezvaničan**
endpoint: sinteza ide preko WebSocket-a na TLS-u (`wss`), a sistemski `curl` (8.7.1 na ovom
Mac-u) nema `ws`/`wss`. Korisnik je odlučio da se doda `tungstenite` sa `native-tls`
(Security.framework na macOS-u, bez OpenSSL-a); ARCHITECTURE.md § Stack već ima izuzetak iz
prve jedinice. Crate `craftcrew-tts` ima `Synthesis`, `AudioFormat::Mp3`, `WordTiming`,
`TtsError`, `TtsVoice`, a podešavanja `[narration.edge]`: `language`, `voice`, `rate`,
`pitch`, `url`, `voices_url`, `client_version`. Protokol ispod je onaj koji koristi Python
paket `edge-tts`; tačne vrijednosti treba potvrditi na pravom servisu samo u ručnom smoke-u.

## What to do
1. Zavisnosti u `crates/tts/Cargo.toml` (i `[workspace.dependencies]` sa komentarom zašto):
   `tungstenite` (najnovija stabilna, `default-features = false`, features `handshake`,
   `native-tls`), `native-tls`, `sha2`. Bez tokio-a; sve blokirajuće, sa read/write
   timeout-om na `TcpStream`-u (60 s ukupno po sintezi).
2. `crates/tts/src/edge.rs`, `pub struct Edge { curl, url, voices_url, client_version }`:
   - **Token** `sec_ms_gec(now_unix_s) -> String`: `ticks = (now + 11_644_473_600)`,
     zaokruži naniže na 300 s, pomnoži sa 10_000_000 (100-ns jedinice), SHA-256 od
     `format!("{ticks}{TRUSTED_CLIENT_TOKEN}")`, veliki hex. `TRUSTED_CLIENT_TOKEN =
     "6A5AA1D4EAFF4E9FB37E23D68491D6F4"`. Unit test sa poznatim vremenom.
   - **Glasovi** `voices()`: curl `GET <voices_url>?trustedclienttoken=<T>&Sec-MS-GEC=<g>&Sec-MS-GEC-Version=1-<client_version>`
     → JSON niz (`ShortName` → `id`, `FriendlyName`/`DisplayName` → `name`, `Locale` →
     `locale` i `languages`, `Gender`, `VoiceTag.ContentCategories` + `VoicePersonalities`
     → `description`). `languages()` = jedinstveni locale-i sa imenom iz `FriendlyName`
     (npr. "Bosnian (Bosnia and Herzegovina)").
   - **Sinteza** `synthesize(text, voice, rate, pitch) -> Result<Synthesis, TtsError>`:
     konekcija na `<url>?TrustedClientToken=<T>&Sec-MS-GEC=<g>&Sec-MS-GEC-Version=1-<v>&ConnectionId=<32 hex>`,
     zaglavlja `Origin: chrome-extension://jdiccldimpdaibmpdkjnbmckianbfold`, `User-Agent`
     Edge-a sa `client_version`, `Pragma: no-cache`, `Cache-Control: no-cache`. Pošalji tekstualnu
     poruku `X-Timestamp:<date>\r\nContent-Type:application/json; charset=utf-8\r\nPath:speech.config\r\n\r\n{"context":{"synthesis":{"audio":{"metadataoptions":{"sentenceBoundaryEnabled":"false","wordBoundaryEnabled":"true"},"outputFormat":"audio-24khz-48kbitrate-mono-mp3"}}}}`,
     pa SSML: `X-RequestId:<id>\r\nContent-Type:application/ssml+xml\r\nX-Timestamp:<date>Z\r\nPath:ssml\r\n\r\n<speak version='1.0' xmlns='http://www.w3.org/2001/10/synthesis' xml:lang='<locale>'><voice name='<voice>'><prosody pitch='<pitch>' rate='<rate>' volume='+0%'><escaped text></prosody></voice></speak>`.
     Čitaj: tekstualne poruke sa `Path:audio.metadata` (JSON `Metadata[]`, `Type ==
     "WordBoundary"`, `Data.Offset`/`Data.Duration` u 100 ns, `Data.text.Text`) → `words`;
     binarne poruke: prva 2 bajta big-endian dužina zaglavlja, zaglavlja sa `Path:audio`, ostatak
     su MP3 bajtovi → `audio`; `Path:turn.end` završava.
3. Tekst duži od ~4000 bajtova (poslije XML escape-a) dijeli se na rečenice/razmake i šalje
   kao više `ssml` zahtjeva jedan za drugim; vremena riječi kasnijih dijelova se pomjeraju za
   trajanje prethodnih (zadnji `Offset + Duration`). Escape `& < > " '`; ukloni kontrolne znakove.
4. 403 na handshake-u: pročitaj `Date` zaglavlje odgovora, izračunaj pomak sata i probaj
   tačno još jednom sa ispravljenim tokenom; drugi 403 → `Refused("Edge TTS refused the
   request; Microsoft may have changed it — check narration.edge.client_version")`. Bez
   audio bajtova do `turn.end` → `Protocol("no audio")`.
5. `rate` mora odgovarati `^[+-]\d{1,3}%$`, `pitch` `^[+-]\d{1,3}Hz$` (bez regex crate-a,
   ručna provjera); inače `Refused`.
6. Lažni server u `crates/testkit/src/fake_tts.rs`: `FakeEdge::start()` — `TcpListener` na
   `127.0.0.1:0`, `tungstenite::accept_hdr` (plain `ws://`), provjerava da postoje
   `TrustedClientToken`, `Sec-MS-GEC` i `Origin`, prima `speech.config` i `ssml`, vraća
   `turn.start`, dva `audio.metadata` sa WordBoundary, dvije binarne `Path:audio` poruke sa
   bajtovima iz `fixtures/tts/edge/hello.mp3` (mali stvarni MP3 ili lažni bajtovi — test
   samo poredi bajtove) i `turn.end`. Opcija `refuse_first: true` vraća 403 sa `Date` za test
   ponovnog pokušaja. Glasovi preko istog HTTP servera kao `FakeElevenLabs` (fikstura
   `fixtures/tts/edge/voices.json`, uključi `bs-BA-VesnaNeural`, `sr-RS-SophieNeural`,
   `hr-HR-GabrijelaNeural`, `en-US-AriaNeural`).

## Details
- Klijent mora raditi i sa `ws://` (testovi) i sa `wss://` (pravi servis):
  `tungstenite::client_tls_with_config` nad `TcpStream`-om, connector `native-tls` samo za
  `wss`.
- `X-Timestamp` je u JavaScript `Date().toString()` obliku (UTC); dovoljno je fiksno
  formatiranje bez date crate-a (vidi `crates/core/src/time.rs` za postojeće pomoćne
  funkcije).
- `ConnectionId`/`X-RequestId`: 32 hex znaka iz vremena i brojača ili `getrandom` (već u
  Cargo.lock-u); ne mora biti kriptografski slučajno.
- Bez panike: svaka greška WebSocket-a se pretvara u `TtsError::Network`/`Protocol`.
- `cargo xtask no-api` mora i dalje proći (nijedan paket sa `anthropic`/`openai`).
- Pravilo repoa: piši testove, ali ne pokreći test suite; `cargo fmt` i `cargo clippy` smiju.

## Out of scope
ElevenLabs (jedinica 2), MP3 → WAV i fajlovi (jedinica 5), keš glasova i preslušavanje
(jedinica 4), UI (jedinica 7). Ručna provjera na pravom servisu ide u `cargo xtask smoke` tek
kad korisnik to traži.

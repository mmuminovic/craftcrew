---
schema_version: 1
id: 7d422011-371c-4eea-b9db-8600eec8b229
slug: daemon-tts-i-cli-craftcrew-tts
title: Daemon tts.* i CLI craftcrew tts
order: 4
status: done
current_iteration: 1
unit_base: 30befbb6505946b1438fe3cd41f4db69d75aadfb
git_base: 30befbb6505946b1438fe3cd41f4db69d75aadfb
acceptance:
  - >-
    `tts.status`, `tts.voices`, `tts.languages`, `tts.models`, `tts.set_key`,
    `tts.clear_key`, `tts.say`, `tts.preview`, `tts.preview_stop` postoje, sa
    tipovima u `craftcrew-proto`
  - >-
    `tts.set_key` provjerava ključ prije upisa (loš ključ se ne zapisuje), oba
    ključna poziva idu u audit bez vrijednosti ključa; nijedan IPC odgovor ni
    log ne sadrži ključ (test)
  - >-
    `tts.say` piše WAV (i SRT kad ima vremena) bez pisanja preko postojećeg
    fajla; bez `afconvert`-a ostaje MP3 sa napomenom
  - >-
    Glasovi se keširaju 24 h po provajderu, `refresh` ih osvježava, filter po
    jeziku radi za oba provajdera
  - >-
    Preview ElevenLabs glasa bez teksta pušta `preview_url` bez sinteze; novi
    preview gasi prethodni
  - >-
    CLI `craftcrew tts status|voices|languages|models|key set|key clear|say`
    radi preko daemona; `key set` ne prima ključ kao argument
  - '`craftcrew doctor` pokazuje stanje naratora'
priority: normal
tags:
  - narrator
estimate: null
depends_on: []
checks: []
---

## Context
Četvrta jedinica naratora. Crate `craftcrew-tts` ima klijente `ElevenLabs` (curl; `voices`,
`models`, `subscription`, `synthesize`) i `Edge` (`voices`, `languages`, `synthesize` preko
wss), čuvanje ključa (`read_key`/`write_key`/`delete_key`/`masked` nad
`~/.craftcrew/tokens/elevenlabs`), `audio::{wav_from_pcm16, to_wav, wav_duration_ms}`,
`srt_from_words` i `AudioTools { afconvert, afplay }`. Podešavanja su u
`[narration]`/`[narration.edge]`/`[narration.elevenlabs]` (`crates/core/src/config.rs`).
Daemon (`crates/daemon`) izlaže sve preko IPC-a (`crates/daemon/src/methods.rs`,
`r.add("…", |d, _, p| …)`), a CLI (`apps/craftcrew/src/main.rs`, clap derive, `enum
Command`) i desktop aplikacija su njegovi klijenti. Ključ nikad ne ide preko IPC-a nazad.

## What to do
1. Modul `crates/daemon/src/narration.rs` sa zajedničkom funkcijom `synthesize_to(d, req:
   &SayRequest, out_dir: &Path, name: &str) -> Result<Said, String>` koju koriste `tts.say` i
   (u jedinici 5) hub: izabere provajdera/glas/jezik (zahtjev > podešavanja), pozove klijenta,
   zapiše `<name>.wav` (PCM → `wav_from_pcm16`; MP3 → privremeni `.mp3` pa `to_wav`; kad
   `afconvert` ne uspije, ostaje `<name>.mp3` i `Said.note` to kaže), `<name>.srt` iz
   `words` (kad ih ima), nikad preko postojećeg fajla (`-2`, `-3`… kao `reserve_numbered` u
   `crates/core/src/hub.rs`). `Said { audio: PathBuf, srt: Option<PathBuf>, duration_ms,
   provider, voice, language, chars, note: Option<String> }` u proto.
2. Metode (proto tipovi parametara i odgovora u `crates/proto/src/ipc.rs`):
   - `tts.status` → `TtsStatus { default_provider, edge: { voice, language }, elevenlabs: {
     key_set: bool, key_masked: Option<String>, voice, voice_name, model, language,
     credits: Option<TtsCredits>, problem: Option<String> } }`. Krediti se pitaju samo sa
     `{refresh: true}` ili kad nema keša starijeg od 10 min.
   - `tts.voices {provider, language?, refresh?}` → `Vec<TtsVoice>` filtrirano po jeziku
     (Edge: `locale` počinje sa jezikom; ElevenLabs: `languages` sadrži jezik ili je prazno).
     Keš u `~/.craftcrew/cache/tts/<provider>-voices.json` (24 h; `Dir::Cache`).
   - `tts.languages {provider}` → `Vec<TtsLanguage>` (Edge iz glasova; ElevenLabs iz modela u
     `narration.elevenlabs.model`), `tts.models` → `Vec<TtsModel>` (ElevenLabs).
   - `tts.set_key {key}`: provjeri ga sa `subscription()` (401 → greška, ništa se ne piše),
     zapiši, obriši keš glasova ElevenLabs-a, audit `tts_key` sa `{"action": "set", "masked":
     …}`; `tts.clear_key`: obriši, audit `{"action": "clear"}`. Log ne sadrži ključ.
   - `tts.say {text, provider?, voice?, language?, out?}` → `Said`; `out` je folder (podrazumijevano
     `~/CraftCrew/narration/`), audit `narrate` sa `{provider, voice, chars, file}`.
   - `tts.preview {provider, voice, language?, text?}`: bez `text` za ElevenLabs pušta
     `preview_url` glasa (curl u keš, bez trošenja kredita); inače sintetizuje kratki tekst
     (≤ 300 znakova, podrazumijevano "Hello, I will be the narrator of your video." ili na
     jeziku izbora ako je bs/sr/hr: "Zdravo, ja ću biti narator vašeg videa.") u
     `cache/tts/preview.*` i pusti ga sa `afplay` u pozadini; novi preview gasi stari
     (`process_group(0)` + kill grupe preko `rustix`, kao drugdje u daemonu). `tts.preview_stop`.
3. CLI `craftcrew tts`:
   - `status [--json]`, `voices [--provider edge|elevenlabs] [--language bs-BA] [--refresh]
     [--json]` (tabela: id, ime, jezik, pol), `languages [--provider]`, `models`,
   - `key set` (čita ključ sa stdin-a ili skrivenim unosom u terminalu, nikad kao argument),
     `key clear` (pita za potvrdu, `--yes`),
   - `say <text|-> [--provider] [--voice] [--language] [--out DIR]` → ispiše putanje WAV/SRT i
     trajanje.
4. `craftcrew doctor` dobija red za naratora: Edge (dostupan / poruka greške iz zadnjeg
   pokušaja), ElevenLabs (ključ postavljen / nije), `afconvert`/`afplay` pronađeni.

## Details
- Klijenti se prave iz podešavanja pri svakom pozivu (podešavanja se mogu promijeniti dok
  daemon radi). `curl` putanja i `AudioTools` dolaze iz istog mjesta kao kod instalacije, da ih
  testovi mogu zamijeniti.
- Testovi daemona koriste `FakeElevenLabs` i `FakeEdge` iz `craftcrew-testkit` (podešavanja
  `narration.elevenlabs.url` i `narration.edge.url`/`voices_url` pokazuju na njih), lažni
  `afconvert`/`afplay` (shell skripte u temp folderu koje kopiraju/zapišu fajl), i
  `CRAFTCREW_HOME`/`CRAFTCREW_WORKSPACE` na privremene foldere.
- Nijedan odgovor IPC-a ne sadrži ključ, samo `key_masked` (test).
- Pravilo repoa: piši testove, ali ne pokreći test suite; `cargo fmt` i `cargo clippy` smiju.

## Out of scope
Alat huba `narrate` i izbor po sesiji (jedinice 5 i 6), ekran Podešavanja (jedinica 7),
prompt bar (jedinica 8).

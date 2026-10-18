---
schema_version: 1
id: 7c3931d9-7361-4a41-a001-7aa967ed13d8
slug: podesavanja-narrator
title: Podešavanja › Narrator
order: 7
status: done
current_iteration: 1
unit_base: a793c0fa40f47f33bb52226bfc43823ef96c0da8
git_base: a793c0fa40f47f33bb52226bfc43823ef96c0da8
acceptance:
  - >-
    Podešavanja imaju sekciju "Narrator" sa podrazumijevanim provajderom i
    podsekcijama Edge TTS i ElevenLabs
  - >-
    Za oba provajdera bira se jezik pa glas (filtriran po jeziku) i to se čuva u
    `narration.*`
  - >-
    ElevenLabs ključ se unosi skrivenim poljem, provjerava pri čuvanju,
    prikazuje samo maskiran i može se ukloniti uz potvrdu; prikazani su
    preostali znakovi
  - >-
    Preview radi za oba provajdera (ElevenLabs uzorak bez teksta ne troši
    kredite)
  - >-
    `egui_kittest` testovi pokrivaju crtanje, filtriranje i čuvanje ključa;
    screenshot preko kontrolnog kanala je pregledan
priority: normal
tags:
  - narrator
  - ui
estimate: null
depends_on: []
checks: []
---

## Context
Sedma jedinica naratora. Ekran Podešavanja (`crates/ui-egui/src/settings_screen.rs`,
funkcije `section`, `number`, `result`; akcije `Action::SetConfig(key, value)` /
`UnsetConfig` u `crates/ui-egui/src/shell.rs`) dobija sekciju "Narrator". UI je tanak:
`craftcrew-ui-egui` zavisi samo od `craftcrew-proto` i `craftcrew-ipc`, sve ide kroz daemon
metode iz jedinice 4: `tts.status {refresh?}`, `tts.voices {provider, language?, refresh?}`,
`tts.languages {provider}`, `tts.models`, `tts.set_key {key}`, `tts.clear_key`, `tts.preview
{provider, voice, language?, text?}`, `tts.preview_stop`. Podešavanja su `narration.provider`,
`narration.edge.{language, voice, rate, pitch}`, `narration.elevenlabs.{model, voice,
voice_name, language, speed, stability, similarity}`. Skica dizajna:
https://claude.ai/artifact/HN8PgRUxtcBiDSzCi9NHeB. Sav tekst UI-ja na engleskom.

## What to do
1. Sekcija "Narrator" ispod "Skills" (ili gdje skica ima smisla), sa:
   - **Default narrator**: dva izbora "Edge TTS (free)" / "ElevenLabs" → `narration.provider`.
   - **Edge TTS** podsekcija: "Language" combo (iz `tts.languages {edge}`, prikaz "Bosnian
     (Bosnia and Herzegovina) · bs-BA", sa pretragom kucanjem), "Voice" combo filtriran po
     jeziku ("Vesna · female"), "Rate" i "Pitch" (slider -50..+100 % / -20..+20 Hz),
     "Preview" dugme i polje "Sample text". Kratka napomena sivo: "Free, through Microsoft
     Edge's read-aloud service; it is not an official API and may stop working."
   - **ElevenLabs** podsekcija: "API key" polje sa `password(true)`, "Save key" (šalje
     `tts.set_key`, poruka greške ispod kroz `result`), kad je ključ sačuvan prikaz
     "Key sk_…a1b2" + "Remove" (potvrda), "Characters: 12 345 of 100 000 left · resets in 6 d"
     (`TtsCredits`, `remaining` iz istog fajla), "Model" combo (`tts.models`), "Language" combo
     (jezici modela + "Detect automatically"), "Voice" combo (ime, pol, opis; filtriran po jeziku
     kad je izabran), "Speed"/"Stability"/"Similarity" slideri, "Preview" (bez teksta pušta
     uzorak glasa bez trošenja kredita; sa tekstom troši kredite — tooltip to kaže), link "Get a
     key" na elevenlabs.io (postojeći `link.rs`).
   - "Refresh voices" dugme (šalje `refresh: true`).
2. Stanje u `SettingsState` (ili novi `NarratorState` u `state.rs`): status, glasovi i jezici
   po provajderu, unos ključa (briše se iz memorije odmah po slanju), poruke. Učitava se kad se
   ekran otvori; mrežne greške se prikazuju u sekciji, ekran ostaje upotrebljiv.
3. Izbor glasa za ElevenLabs piše oba: `narration.elevenlabs.voice` (id) i `voice_name`.
4. `egui_kittest` testovi: sekcija se crta sa demo podacima (`demo.rs`), promjena jezika
   filtrira glasove, "Save key" šalje akciju i čisti polje, ključ se nikad ne crta (samo maska),
   Preview šalje `tts.preview`.
5. Pogledaj rezultat: pokreni `cargo run -p craftcrew-app -- --control 7990`, pošalji
   `{"id":1,"method":"ui.screenshot","params":{"path":"/tmp/craftcrew.png"}}` i pročitaj PNG;
   popravi raspored dok ne izgleda kao ostale sekcije.

## Details
- Nove akcije u `shell.rs` (npr. `Action::Tts(String /*method*/, serde_json::Value)` ili
  konkretne varijante — prati postojeći stil) i obrada odgovora u istom mjestu kao ostale IPC
  akcije.
- Combo sa stotinama Edge glasova: `egui::ComboBox` sa `ScrollArea` i poljem za filter na vrhu;
  nemoj crtati sve glasove svih jezika odjednom.
- Demo podaci (`crates/ui-egui/src/demo.rs`) dobijaju par glasova oba provajdera.
- Pravilo repoa: piši testove, ali ne pokreći test suite; `cargo fmt` i `cargo clippy` smiju.

## Out of scope
Izbor naratora po sesiji u prompt baru (jedinica 8); logika daemona (jedinica 4).

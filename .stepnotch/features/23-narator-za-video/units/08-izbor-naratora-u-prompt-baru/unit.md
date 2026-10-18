---
schema_version: 1
id: d5f6bd41-eb60-4c16-a377-7f4cfcaf8f66
slug: izbor-naratora-u-prompt-baru
title: Izbor naratora u prompt baru
order: 8
status: done
current_iteration: 1
unit_base: 2b0af076d1ffbe0f64bb803d373c99214611ded7
git_base: 2b0af076d1ffbe0f64bb803d373c99214611ded7
acceptance:
  - >-
    Prompt bar ima dugme "Narrator · …" koje otvara panel izbora provajdera,
    jezika i glasa (ili podrazumijevanog)
  - >-
    Promjena za otvorenu sesiju šalje `sessions.set_narrator`; za novu ide kao
    `narrator` u `sessions.send`
  - >-
    ElevenLabs je onemogućen sa objašnjenjem kad nema ključa; Preview radi iz
    panela
  - >-
    `egui_kittest` testovi pokrivaju dugme, panel i slanje; screenshot je
    pregledan
priority: normal
tags:
  - narrator
  - ui
estimate: null
depends_on: []
checks: []
---

## Context
Osma jedinica naratora. Sessions ekran (`crates/ui-egui/src/sessions_screen.rs`) ima jedini
prompt bar u aplikaciji; pored njega su dugmad kao "Skills · N" (`skills_button`,
`skills_panel` oko reda 1264) koja otvaraju panel izbora za sesiju. Daemon (jedinica 6) ima
`sessions.set_narrator {id, narrator | null}`, `narrator` u `sessions.send` i
`SessionSummary.narrator: Option<Narrator>`; glasovi i jezici dolaze iz `tts.voices`/
`tts.languages` (jedinica 4), a podrazumijevane vrijednosti iz `tts.status`. Akcije idu kroz
`crates/ui-egui/src/shell.rs` (`SendSession(Value)`, `SetSessionSkills`, …). UI tekst na
engleskom.

## What to do
1. Dugme "Narrator · Edge · Vesna" (ili "Narrator · default") pored "Skills · N"; hover:
   "The voice the agent uses for voice-overs in this session. A change counts from the next
   message."
2. Panel (isti stil kao `skills_panel`): "Use the default (<provider> · <voice>)" checkbox,
   provajder (Edge TTS / ElevenLabs; ElevenLabs onemogućen sa objašnjenjem kad nema ključa),
   "Language" i "Voice" combo kao u Podešavanjima (dijeli widget sa jedinicom 7 ako je tamo
   napravljen kao funkcija; ako nije, izdvoji ga u zajednički modul npr.
   `crates/ui-egui/src/voice_picker.rs`), "Preview".
3. Za otvorenu sesiju promjena šalje `Action::SetSessionNarrator(id, Option<Narrator>)` →
   `sessions.set_narrator`; za novu sesiju (još bez id-a) izbor se pamti u stanju prompt bara i
   šalje kao `narrator` u `sessions.send`, pa se briše.
4. U zaglavlju otvorene sesije (gdje se vide agenti/skillovi) kratko "Narrator: ElevenLabs ·
   Rachel" kad je izabran.
5. `egui_kittest` testovi: dugme pokazuje izbor sesije, promjena u panelu šalje akciju, nova
   sesija šalje `narrator` sa porukom, ElevenLabs bez ključa je onemogućen.
6. Pogledaj rezultat screenshot-om preko `--control 7990` (`ui.screenshot`) kao u AGENTS.md.

## Details
- Glasovi se učitavaju lijeno, tek kad se panel otvori, i keširaju u `UiState` za oba ekrana.
- Prompt bar mora ostati u jednom redu na uskom prozoru: dugme se skraćuje ("Narrator · Vesna").
- Pravilo repoa: piši testove, ali ne pokreći test suite; `cargo fmt` i `cargo clippy` smiju.

## Out of scope
Podešavanja (jedinica 7), logika sesija u daemonu (jedinica 6), skillovi (jedinica 9).

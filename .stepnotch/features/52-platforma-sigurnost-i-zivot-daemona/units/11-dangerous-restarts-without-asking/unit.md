---
schema_version: 1
id: bd070aba-53e9-4222-bc64-610093fb9d37
slug: dangerous-restarts-without-asking
title: Dangerous režim restartuje aplikaciju bez pitanja
order: 11
status: in_progress
current_iteration: 1
unit_base: c193cb9030adb4dea60fef1d2750fd8c1f9cff6f
git_base: c193cb9030adb4dea60fef1d2750fd8c1f9cff6f
acceptance:
  - >-
    Test huba za svaki režim: Dangerous restartuje bez odobrenja i piše audit
    red; Standard i Auto pitaju kao prije
  - S postavkom na `true` i Dangerous pita (test)
  - Tabela dozvola i Hard rule 4 u ARCHITECTURE govore isto što i kod
  - >-
    Provjere iz odjeljka "Kako se radi" prolaze za dirane crate-ove; izmjena je
    commitovana na grani `crew/platform`
priority: normal
tags:
  - platform
  - wave-2
estimate: null
depends_on: []
checks: []
---

## Context
PLT-23: aplikacija otvorena bez kontrolnog kanala uvijek traži odobrenje za restart, u svakom režimu: rad u Dangerous režimu bez
nadzora čeka `approval_timeout_s` i onda taj alat padne, iako tabela dozvola kaže "nothing is asked". Hard rule 4 kaže suprotno.
Odluka menadžera (korisnik je rekao da ne pita): važi pravilo projekta da je Dangerous režim potpun, bez zaključavanja.

## What to do
1. U Dangerous režimu hub sam restartuje aplikaciju otvorenu bez kanala: bez odobrenja, s audit redom i događajem taska koji kaže
   šta je urađeno. Gašenje ostaje ono obično (aplikacija sama pita za nesačuvane dokumente), nikad nasilno.
2. Ostali režimi ostaju kako jesu (pitaju).
3. Postavka `[apps] ask_before_restart_in_dangerous` (default `false`) za korisnika koji ipak želi pitanje.
4. `docs/ARCHITECTURE.md`: tabela dozvola, Hard rule 4 i kod govore isto.

## Details
Fajlovi: `crates/core/src/hub.rs` (grana restarta, oko linije 713 prije ovog kruga), `crates/core/src/config.rs`,
`docs/ARCHITECTURE.md`, `docs/GUIDE.md` (tabela postavki). Testovi samo s fake-craftom. Izvještaj: T14, PLT-23.

## Out of scope
Ostali tekstovi iz T14 (urađeni u talasu 1).

## Ugovori između oblasti (odlučio menadžer; imena su konačna)
Hub alati: `app_wait {app, job?, path?, timeout_s?}`, `app_tools {app, filter?}`, `app_tool {app, tool, arguments}` (apps-core, talas 1) ·
`image_info {paths[]}` (image, 1) · `media_tools {tool?}`, `media_run {tool, arguments}` (ffmpeg-deps, 1) · `captions_merge {clips, name}`
(video, 1) · `render_html {path, width, height, name?}` (ai-generation, 1) · `media_job {id, wait_seconds?}` (ffmpeg-deps, 2) ·
`transcribe {path, language?, name?}` (video, 2) · `images_batch` (image, 2) · `generate_image {prompt, references?, size?, name?}`
(ai-generation, 2). Hub sam prati duge poslove aplikacija (export, render): agent nikad ne šalje `wait: true`.
IPC: `sessions.results` (sessions, 1) · `media.info`, `media.poster` (video, 1) · `deps.list|check|prepare|install` (ffmpeg-deps, 1) ·
`agents.capabilities` (ai-generation, 1) · događaj `AgentEvent::Progress {text, done?, total?}` (apps-core, 1).
Programi za medije (ffmpeg, ffprobe, python, whisper) traže se samo kroz registar zavisnosti (`craftcrew_core::deps`, ffmpeg-deps).
Kategorije templatea: `13-photo` (image), `14-video-editing` (video), `15-youtube`, `16-explainers-demos`, `17-overlays` (media-skills).
Migracije baze (rezervisani brojevi): 021 sessions, 022 ffmpeg-deps, 023 i 024 platform, 025 ai-generation.

## Kako se radi (isto za sve taskove ovog kruga)
- **Worktree:** `/Users/muhamedmuminovic/Desktop/mms/craftcrew-wt/platform` na grani `crew/platform`. Kod mijenjaš samo tu (apsolutne putanje; `git -C`, `cd` u worktree prije
  `cargo`). Glavni checkout `/Users/muhamedmuminovic/Desktop/mms/craftcrew` ne diraš; u njemu se piše samo izvještaj i status ovog taska (to radi skripta ispod).
- **Početak:** `node /private/tmp/claude-501/s/181451958278/scratchpad/sn.js start .stepnotch/features/52-platforma-sigurnost-i-zivot-daemona/units/11-dangerous-restarts-without-asking`.
- **Kraj:** provjere prolaze → `git commit` na svojoj grani (poruka na engleskom, jedna rečenica, bez potpisa) → izvještaj kroz
  `node /private/tmp/claude-501/s/181451958278/scratchpad/sn.js report .stepnotch/features/52-platforma-sigurnost-i-zivot-daemona/units/11-dangerous-restarts-without-asking <<'REPORT' … REPORT` (upiše `iterations/01/report.md` i prebaci task u done). Write alat odbija to
  ime fajla; skripta je predviđeni put, jer korisnik traži da svaki agent sam upiše izvještaj i zatvori task.
- **Provjere:** `export CARGO_BUILD_JOBS=3 CRAFTCREW_STOP_TIMEOUT_MS=1500`; `cargo fmt --all -- --check`; `cargo clippy -p <crate>
  --all-targets -- -D warnings` i `cargo test -p <crate> [ime testa]` za svaki crate koji si dirao (i za one koji zavise od javnog
  tipa koji si promijenio); zatim `cargo xtask layers` i `cargo xtask no-api`. Testove puštaj u prvom planu, nikad kao `cmd &` ni
  pod `nohup` (SIGINT je tada ignorisan i dva testa agenata padaju). `target` je samo tvoj: ne postavljaj `CARGO_TARGET_DIR`.
  Puni `cargo xtask ci` pušta menadžer poslije spajanja grana, jedan po jedan. Poznati nestabilni testovi prije ovog rada:
  `craftcrew-ui-egui --test settings_screen` (`each_agent_s_default_model_and_effort`) i `craftcrew --test phases`
  (`improve_decline_and_a_failed_phase_in_an_app_lane`) pod opterećenjem; ako padne samo jedan od njih, pusti ga ponovo i zapiši.
- **Aplikacija za provjeru UI-ja:** samo `--demo`, s `CRAFTCREW_HOME` i `CRAFTCREW_WORKSPACE` u kratkom privremenom folderu i
  vlastitim portom za `--control` (naveden u Details; nikad 7990, nikad bez `--demo`: to bi ugasilo korisnikov daemon). Ugasi
  samo proces koji si ti pokrenuo.
- **Pravila iz `AGENTS.md`:** kod ArtCraft aplikacija se ne mijenja; nema API-ja ni API ključeva; testovi ne troše pretplatu i ne
  diraju prave aplikacije (`fake-agent`, `fake-craft`, `CRAFTCREW_HOME` i `CRAFTCREW_WORKSPACE` u privremenim folderima); bez
  `unwrap`/`expect`/`panic!` i `unsafe` van testova; UI crate zavisi samo od `craftcrew-proto` i `craftcrew-ipc`; sav kod, komentari
  i tekst u UI-ju i CLI-ju na engleskom; Dangerous režim ostaje potpun.
- **Dijeljeni fajlovi** (`hub.rs`, `policy.rs`, `proto`, `methods.rs`, liste u `skills.rs`, `docs/*.md`): svoje dodaj na mjestu koje
  kaže Details; ne preuređuj i ne formatiraj tuđe dijelove. Nove tipove za IPC stavi u novi modul u `crates/proto/src/` kad god može.
- **Izvještaj** (engleski): frontmatter `schema_version: 1`, `iteration: 1`, `intent: initial`, `summary`, `created_at`,
  `criteria_met: [..]`, `follow_ups: [..]`; zatim `## What was done`, `## Files`, `## How it was verified` (komande i ishod),
  `## Not done` (šta nije i zašto). Kriterij koji nije ispunjen ne ide u `criteria_met`; ne piši da radi ono što nisi pokrenuo.

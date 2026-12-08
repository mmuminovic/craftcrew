---
schema_version: 1
id: fb17dbeb-a01c-4bfb-a09c-210bc10391eb
slug: transfer-from-file-and-photocraft-placing
title: '`transfer` iz fajla i postavljanje u PhotoCraft'
order: 7
status: in_progress
current_iteration: 1
unit_base: b806d5e904cc7411844a7d4bef78aca3e2025678
git_base: b806d5e904cc7411844a7d4bef78aca3e2025678
acceptance:
  - >-
    PNG iz `assets/references/` se jednim pozivom postavlja u VectorCraft i
    FigCraft (test)
  - >-
    fake-craft test postavlja PNG u aktivni PhotoCraft dokument kroz `transfer`,
    bez taska agenta
  - '`tools/list` taska u prozoru nema `photocraft__doc_place`'
  - >-
    Provjere iz odjeljka "Kako se radi" prolaze za dirane crate-ove; izmjena je
    commitovana na grani `crew/apps-core`
priority: normal
tags:
  - apps-core
  - wave-2
estimate: null
depends_on: []
checks: []
---

## Context
APP-13 i IMG-01 (audit slika, critical): put za unos preuzetih i generisanih medija. `file.placeEmbedded` PhotoCraftova
automatizacija odbija (67 od 67 poziva `photocraft__doc_place` palo); radi `app.open {path}` → `layer.copyToDocument {document,
source, center|at}` → `file.close {document, save: "discard"}`. IMG-06: zvanični alati koji u prozoru ne rade zbunjuju agenta.

## What to do
1. `from_file` u hub alatu `transfer`, s provjerom foldera (workspace, folderi s materijalom).
2. `PhotoCraft::import_or_place` vraća plan otvori-kopiraj-zatvori (`Plan` dobija korak koji čita indeks dokumenta), pa
   `transfer --as place` u PhotoCraft radi bez AI-ja.
3. Alate koji rade samo headless izostavi iz `tools/list` za taskove u prozoru (`photocraft__doc_place` i slični iz nalaza IMG-06).

## Details
Fajlovi: `crates/core/src/{hub,transfer}.rs`, `crates/craft/src/adapters.rs`, `crates/daemon/src/official.rs`,
`crates/testkit/fixtures/craft/photocraft/`. Izvještaj: T7; audit slika (`05-audit-image`), task 1 (c) i (d). Bilješku i skillove
je u talasu 1 ispravio agent za slike.

## Out of scope
Batch obrada slika (image).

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
- **Worktree:** `/Users/muhamedmuminovic/Desktop/mms/craftcrew-wt/apps-core` na grani `crew/apps-core`. Kod mijenjaš samo tu (apsolutne putanje; `git -C`, `cd` u worktree prije
  `cargo`). Glavni checkout `/Users/muhamedmuminovic/Desktop/mms/craftcrew` ne diraš; u njemu se piše samo izvještaj i status ovog taska (to radi skripta ispod).
- **Početak:** `node /private/tmp/claude-501/s/181451958278/scratchpad/sn.js start .stepnotch/features/44-aplikacije-siguran-hub-i-dugi-poslovi/units/07-transfer-from-file-and-photocraft-placing`.
- **Kraj:** provjere prolaze → `git commit` na svojoj grani (poruka na engleskom, jedna rečenica, bez potpisa) → izvještaj kroz
  `node /private/tmp/claude-501/s/181451958278/scratchpad/sn.js report .stepnotch/features/44-aplikacije-siguran-hub-i-dugi-poslovi/units/07-transfer-from-file-and-photocraft-placing <<'REPORT' … REPORT` (upiše `iterations/01/report.md` i prebaci task u done). Write alat odbija to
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

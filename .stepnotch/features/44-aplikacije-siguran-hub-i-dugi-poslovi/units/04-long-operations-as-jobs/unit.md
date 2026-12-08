---
schema_version: 1
id: 63876530-f15d-4c1d-8de0-583592aac6a2
slug: long-operations-as-jobs
title: Dugi exporti i renderi kao poslovi koje hub prati
order: 4
status: in_progress
current_iteration: 1
unit_base: e0545bcb31693bb94053c497a25f267f82afc754
git_base: e0545bcb31693bb94053c497a25f267f82afc754
acceptance:
  - >-
    Lažni FilmCraft export od 70–90 s vraća svoj rezultat kroz `app_execute` i
    kroz `transfer`, ne `MaybeApplied` (test)
  - >-
    Isto za lažni EffectCraft render; otkazan posao je greška; nijedan zahtjev
    se ne šalje dvaput
  - Progress događaji stižu dok se posao prati (test)
  - 'Nijedan ugrađeni skill ne šalje `wait: true`'
  - >-
    Provjere iz odjeljka "Kako se radi" prolaze za dirane crate-ove; izmjena je
    commitovana na grani `crew/apps-core`
priority: high
tags:
  - apps-core
  - wave-1
estimate: null
depends_on: []
checks: []
---

## Context
APP-04, APP-14 i VID-01 (audit videa): CraftCrew čeka odgovor 55 s, a poslove prati samo za PhotoCraft. Svaki duži FilmCraft
export ili EffectCraft render vraća se kao "možda je izvršeno" dok još traje. Ovo je najvjerovatniji pad svakog pravog video posla.

## What to do
1. Katalog: opisi poslova po aplikaciji. FilmCraft (`file.exportMedia`, `export.queue.add`, `export.quick`, `media.createProxies`,
   `clip.sceneEditDetection`, `tts.render`): šalji `wait: false` i kad pozivalac pošalje `true`, pa prati `jobs.list`.
   EffectCraft: `renderQueue.render {wait: false}`, zatim `renderQueue.list`. SoundCraft bounce: dug rok odgovora.
2. `ControlClient` ih prati kao PhotoCraftove; granica posla iz postavki (default 1 h za video aplikacije).
3. Hub alat `app_wait {app, job?, path?, timeout_s?}`; `wait_for_file` vođen stanjem posla; posao preko granice kaže kako ga pratiti.
4. Događaj `AgentEvent::Progress {text, done?, total?}` pri svakom očitavanju (tip dodaj u `crates/proto/src/lib.rs`, uz tekst u `text.rs`).
5. Ukloni `wait: true` iz oba adaptera i iz skillova `promo-video`, `broll-cutaways`, `ai-commercial`, `ugc-video`, `spec-ad/reference.md`.

## Details
Fajlovi: `crates/craft/src/{catalog,control,adapters}.rs`, `crates/core/src/{hub,transfer}.rs`, `crates/testkit` (poslovi u
fake-craftu za tri aplikacije), `crates/proto/src/{lib,text}.rs`, pet fajlova skillova, `docs/APPS.md`. Izvještaj: T4; izvještaj
audita videa (`06-audit-video`), task 1. Bilješke aplikacija (`APP_NOTES` u `core/src/runner.rs`) piše agent za video.

## Out of scope
Napredak u prozoru (UI), media engine poslovi (ffmpeg-deps).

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
- **Početak:** `node /private/tmp/claude-501/s/181451958278/scratchpad/sn.js start .stepnotch/features/44-aplikacije-siguran-hub-i-dugi-poslovi/units/04-long-operations-as-jobs`.
- **Kraj:** provjere prolaze → `git commit` na svojoj grani (poruka na engleskom, jedna rečenica, bez potpisa) → izvještaj kroz
  `node /private/tmp/claude-501/s/181451958278/scratchpad/sn.js report .stepnotch/features/44-aplikacije-siguran-hub-i-dugi-poslovi/units/04-long-operations-as-jobs <<'REPORT' … REPORT` (upiše `iterations/01/report.md` i prebaci task u done). Write alat odbija to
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

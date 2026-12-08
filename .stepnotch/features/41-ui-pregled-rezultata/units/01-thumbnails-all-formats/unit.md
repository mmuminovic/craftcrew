---
schema_version: 1
id: 008f9664-0c5e-48f6-a99e-445c8b8ffdf5
slug: thumbnails-all-formats
title: Sličice za sve formate slika i uvijek trenutni fajl
order: 1
status: done
current_iteration: 1
unit_base: e0545bcb31693bb94053c497a25f267f82afc754
git_base: e0545bcb31693bb94053c497a25f267f82afc754
acceptance:
  - 'Unit testovi dekodiraju PNG, JPEG, WebP, GIF, TIFF i BMP'
  - >-
    Test prepiše fajl i dobije novu sliku; neuspjelo čitanje se oporavi kad se
    fajl promijeni
  - Keš ostaje ispod granice (test)
  - >-
    UI crate i dalje zavisi samo od `craftcrew-proto` i `craftcrew-ipc` iz
    workspacea
  - >-
    Provjere iz odjeljka "Kako se radi" prolaze za dirane crate-ove; izmjena je
    commitovana na grani `crew/ui`
priority: normal
tags:
  - ui
  - wave-1
estimate: null
depends_on: []
checks: []
---

## Context
Audit UI-ja (UI-02, UI-04): pregled dekodira samo PNG, keš je po putanji i puni se jednom, pa JPG/WebP nikad nemaju sličicu, a
fajl koji agent prepiše zadržava staru sliku. Sve vizuelno u ovom planu (rezultati u razgovoru, viewer, galerija) stoji na ovome.

## What to do
1. `thumbs.rs`: dekodiraj PNG, JPEG, WebP, GIF (prvi frame), TIFF i BMP (`image` crate samo s tim feature-ima).
2. Ključ keša = putanja + mtime + veličina; neuspjelo čitanje se ponavlja kad se fajl promijeni.
3. LRU granica za teksture (oko 256 MB), 2–4 niti za dekodiranje umjesto niti po slici, pločica "cannot preview" različita od
   učitavanja.
4. `list_shots` i sva mjesta koja biraju "šta je slika" primaju sve te ekstenzije.

## Details
- Fajlovi: `Cargo.toml` (workspace dep), `crates/ui-egui/Cargo.toml`, `crates/ui-egui/src/thumbs.rs`, `task_detail.rs`,
  `sessions_screen.rs` (samo `shot`).
- Tvoj izvještaj audita, T1, ima sve pojedinosti.
- Video poster i trajanje NE dekodiraš ovdje: dolaze od daemona (`media.info`, `media.poster`), task 07 ovog feature-a.

## Out of scope
Prikaz rezultata u razgovoru (task 06), viewer (radi ga agent za slike u `viewer.rs`).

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
- **Worktree:** `/Users/muhamedmuminovic/Desktop/mms/craftcrew-wt/ui` na grani `crew/ui`. Kod mijenjaš samo tu (apsolutne putanje; `git -C`, `cd` u worktree prije
  `cargo`). Glavni checkout `/Users/muhamedmuminovic/Desktop/mms/craftcrew` ne diraš; u njemu se piše samo izvještaj i status ovog taska (to radi skripta ispod).
- **Početak:** `node /private/tmp/claude-501/s/181451958278/scratchpad/sn.js start .stepnotch/features/41-ui-pregled-rezultata/units/01-thumbnails-all-formats`.
- **Kraj:** provjere prolaze → `git commit` na svojoj grani (poruka na engleskom, jedna rečenica, bez potpisa) → izvještaj kroz
  `node /private/tmp/claude-501/s/181451958278/scratchpad/sn.js report .stepnotch/features/41-ui-pregled-rezultata/units/01-thumbnails-all-formats <<'REPORT' … REPORT` (upiše `iterations/01/report.md` i prebaci task u done). Write alat odbija to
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

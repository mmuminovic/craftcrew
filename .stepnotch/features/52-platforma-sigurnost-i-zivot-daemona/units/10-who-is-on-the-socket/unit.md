---
schema_version: 1
id: d134c345-8f54-4e64-8546-b286669d326b
slug: who-is-on-the-socket
title: Ko je na socketu i ko je odlučio; audit koji pokazuje diranje
order: 10
status: in_progress
current_iteration: 1
unit_base: decccd962105769c705c9f1799824e6df4bb867a
git_base: decccd962105769c705c9f1799824e6df4bb867a
acceptance:
  - Sirova veza bez `hello` dobija grešku za `config.set` (test)
  - >-
    Audit pokazuje `craftcrew-mcp` za odluku donesenu kroz MCP alat; promjena
    postavke dozvola je u `craftcrew audit`
  - >-
    Brisanje reda nakon uklanjanja triggera čini da `--verify` padne i imenuje
    mjesto; stari redovi se čitaju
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
PLT-03, PLT-07, PLT-06: `hello` je opcion, pa sirova veza može odobriti vlastiti zahtjev ili postaviti `default_permission` na
`dangerous` bez audita; svako odobrenje se bilježi kao `by: "user"`; audit čuvaju dva triggera s porukama na srpskom koje svako
može obrisati.

## What to do
1. Nijedna metoda osim `hello` prije `hello`; veza pamti ime klijenta (`craftcrew`, `craftcrew-app`, `craftcrew-mcp`, `hub:<task>`);
   odobrenja se bilježe s tim imenom; promjene `default_permission`, `apps.*.default_permission` i `confirm_dangerous` dobijaju audit red.
2. Procesi agenata dobijaju `CRAFTCREW_TASK=<id>`; `approve`, `config set` i `permissions` odbijaju rad pod njim osim ako je taj
   task Dangerous. Sam Dangerous režim se ne dira.
3. Migracija: engleske poruke triggera i hash prethodnog reda u svakom novom; `craftcrew audit --verify` javlja prekinut lanac.

## Details
Migracija: broj **024**. Fajlovi: `crates/ipc/src/server.rs`, `crates/daemon/src/{methods,approvals}.rs`,
`crates/agents/src/spawn.rs` (samo varijabla), `crates/core/src/migrations/`, `crates/core/src/repo/audit.rs`,
`apps/craftcrew/src/lib.rs`. Svi klijenti u repou (CLI, prozor, MCP, hub most, testkit) moraju reći `hello`: provjeri svaki.
Izvještaj: T8, T12.

## Out of scope
Deny pravila za tokene (agents, urađeno u talasu 1); restart u Dangerous režimu bez pitanja (čeka odluku korisnika).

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
- **Početak:** `node /private/tmp/claude-501/s/181451958278/scratchpad/sn.js start .stepnotch/features/52-platforma-sigurnost-i-zivot-daemona/units/10-who-is-on-the-socket`.
- **Kraj:** provjere prolaze → `git commit` na svojoj grani (poruka na engleskom, jedna rečenica, bez potpisa) → izvještaj kroz
  `node /private/tmp/claude-501/s/181451958278/scratchpad/sn.js report .stepnotch/features/52-platforma-sigurnost-i-zivot-daemona/units/10-who-is-on-the-socket <<'REPORT' … REPORT` (upiše `iterations/01/report.md` i prebaci task u done). Write alat odbija to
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

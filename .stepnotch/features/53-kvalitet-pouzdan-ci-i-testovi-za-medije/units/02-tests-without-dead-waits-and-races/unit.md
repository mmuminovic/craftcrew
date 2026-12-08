---
schema_version: 1
id: 45b1bf2d-763e-4ee4-a084-536653ea15a9
slug: tests-without-dead-waits-and-races
title: 'Testovi bez mrtvog čekanja, tajminga i naslijeđenih signala'
order: 2
status: done
current_iteration: 1
unit_base: e0545bcb31693bb94053c497a25f267f82afc754
git_base: e0545bcb31693bb94053c497a25f267f82afc754
acceptance:
  - '`transfer`, `run` i `official_mcp` testovi traju svaki ispod 8 s'
  - '`(trap '''' INT; cargo test -p craftcrew-agents)` prolazi'
  - >-
    Test faza prolazi 30 puta dok u drugom folderu traje hladna gradnja, ili je
    navedeno koliko je puta pušten
  - >-
    Provjere iz odjeljka "Kako se radi" prolaze za dirane crate-ove; izmjena je
    commitovana na grani `crew/quality`
priority: high
tags:
  - quality
  - wave-1
estimate: null
depends_on: []
checks: []
---

## Context
QA-02: testovi plaćaju timeout od 30 s za gašenje aplikacije (40 % vremena; izmjereno 326 → 188 s s kratkim timeoutom). QA-03: dva
testa agenata padaju svaki put kad se pokrenu s ignorisanim SIGINT (`cmd &`). QA-04: test faza se utrkuje s fiksnih 250 ms lažnog agenta.

## What to do
1. `Sandbox::env` postavlja kratak timeout gašenja; testovi koji su o timeoutu zadržavaju svoj.
2. `FAKE_WAIT_FILE` u `fake-agent` (odgovara tek kad fajl postoji) umjesto fiksnog kašnjenja u `phases.rs`.
3. Proba "je li SIGINT ignorisan" u testkitu i tvrdnje koje važe u oba slučaja; ubrizgana vremena gašenja za granicu koraka;
   linija u logu kad SIGINT nije imao efekta.

## Details
Fajlovi: `apps/craftcrew/tests/common/mod.rs`, `apps/craftcrew/tests/{apps_lifecycle,phases}.rs`,
`crates/testkit/src/{fake_agent_run,lib}.rs`, `crates/agents/tests/{run,codex}.rs`, `crates/agents/src/run.rs` (samo linija u
logu i ubrizgana vremena; eskalaciju za Windows u istom fajlu mijenja agent za agente). Izvještaj: T2, T3.

## Out of scope
Hermetično okruženje (task 06).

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
- **Worktree:** `/Users/muhamedmuminovic/Desktop/mms/craftcrew-wt/quality` na grani `crew/quality`. Kod mijenjaš samo tu (apsolutne putanje; `git -C`, `cd` u worktree prije
  `cargo`). Glavni checkout `/Users/muhamedmuminovic/Desktop/mms/craftcrew` ne diraš; u njemu se piše samo izvještaj i status ovog taska (to radi skripta ispod).
- **Početak:** `node /private/tmp/claude-501/s/181451958278/scratchpad/sn.js start .stepnotch/features/53-kvalitet-pouzdan-ci-i-testovi-za-medije/units/02-tests-without-dead-waits-and-races`.
- **Kraj:** provjere prolaze → `git commit` na svojoj grani (poruka na engleskom, jedna rečenica, bez potpisa) → izvještaj kroz
  `node /private/tmp/claude-501/s/181451958278/scratchpad/sn.js report .stepnotch/features/53-kvalitet-pouzdan-ci-i-testovi-za-medije/units/02-tests-without-dead-waits-and-races <<'REPORT' … REPORT` (upiše `iterations/01/report.md` i prebaci task u done). Write alat odbija to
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

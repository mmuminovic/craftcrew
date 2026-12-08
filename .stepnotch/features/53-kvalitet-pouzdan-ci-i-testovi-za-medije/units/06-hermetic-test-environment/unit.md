---
schema_version: 1
id: d41180cd-cf09-4527-b30c-cf4dd9586300
slug: hermetic-test-environment
title: Hermetično testno okruženje i jedan skup zamjenskih alata
order: 6
status: in_progress
current_iteration: 1
unit_base: 449a9300c17fedd5738fb2ae44af712fe61f7d36
git_base: 449a9300c17fedd5738fb2ae44af712fe61f7d36
acceptance:
  - >-
    Cijeli skup testova prolazi s `http_proxy` usmjerenim na proxy koji bilježi,
    a proxy ne zabilježi ništa
  - >-
    Bez `CRAFTCREW_TEST_REAL_CLI` nijedan test ne pokreće instalirani `claude`,
    `codex` ni `agy`
  - Jedan `until` helper u UI testovima
  - >-
    Provjere iz odjeljka "Kako se radi" prolaze za dirane crate-ove; izmjena je
    commitovana na grani `crew/quality`
priority: high
tags:
  - quality
  - wave-2
estimate: null
depends_on: []
checks: []
---

## Context
QA-06 do QA-09, QA-21: `cargo test` pokreće instalirani `claude` s korisnikovom prijavom (izmjereno: 6 pokušaja veze na
`api.anthropic.com`, bez prompta); testovi nasljeđuju cijelo okruženje; `fake_curl` pušta svaki host na mrežu; portovi se mogu
sudariti između procesa; timeouti su tvrdo upisani i kopirani 17 puta. U talasu 1 je više agenata napisalo vlastite zamjenske
`ffmpeg`, `ffprobe`, `brew`, `whisper-cli`, preglednik i MCP server.

## What to do
1. `Sandbox` propušta listu dozvoljenih varijabli; `fake_curl` odbija hostove osim loopbacka i `file://`; TTS testovi čiste proxy varijable.
2. Provjere pravih CLI-jeva samo s `CRAFTCREW_TEST_REAL_CLI=1`.
3. Portovi iznajmljeni između procesa; jedan `until` helper s `CRAFTCREW_TEST_TIMEOUT_SCALE`; DMG keš u `target/`.
4. Zamjenski alati iz talasa 1 skupljeni u testkit (jedan `ffmpeg` / `ffprobe`, jedan lažni instalater), gdje to ne mijenja tuđe testove.

## Details
Fajlovi: `crates/testkit/src/{lib,bundle,releases,media}.rs`, `apps/craftcrew/tests/common/mod.rs`,
`crates/tts/src/{edge,elevenlabs}.rs` (testovi), `crates/agents/tests/{claude,codex,permissions}.rs`, `crates/ui-egui/tests/*.rs`
(samo helper `until`). Izvještaj: T5.

## Out of scope
Snimanje pravih `agy` tokova (traži korisnika).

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
- **Početak:** `node /private/tmp/claude-501/s/181451958278/scratchpad/sn.js start .stepnotch/features/53-kvalitet-pouzdan-ci-i-testovi-za-medije/units/06-hermetic-test-environment`.
- **Kraj:** provjere prolaze → `git commit` na svojoj grani (poruka na engleskom, jedna rečenica, bez potpisa) → izvještaj kroz
  `node /private/tmp/claude-501/s/181451958278/scratchpad/sn.js report .stepnotch/features/53-kvalitet-pouzdan-ci-i-testovi-za-medije/units/06-hermetic-test-environment <<'REPORT' … REPORT` (upiše `iterations/01/report.md` i prebaci task u done). Write alat odbija to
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

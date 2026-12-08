---
schema_version: 1
id: 904b9234-f3c3-4904-9bb3-55884bd5dad9
slug: generate-image-tool
title: Hub alat `generate_image` s Codex generatorom
order: 5
status: in_progress
current_iteration: 1
unit_base: 449a9300c17fedd5738fb2ae44af712fe61f7d36
git_base: 449a9300c17fedd5738fb2ae44af712fe61f7d36
acceptance:
  - >-
    S lažnim agentom Claudeov `generate_image` daje PNG u `assets/generated/`,
    zapis u logu, audit red i događaj
  - >-
    Bez generatora, na limitu, u `read` režimu i za fajl koji nije slika: svaka
    greška je svoja (testovi)
  - Deveta slika poruke traži odobrenje (test)
  - Običan Codex run nosi `--disable image_generation` (test argumenata)
  - >-
    Provjere iz odjeljka "Kako se radi" prolaze za dirane crate-ove; izmjena je
    commitovana na grani `crew/ai-generation`
priority: high
tags:
  - ai-generation
  - wave-2
estimate: null
depends_on: []
checks: []
---

## Context
GEN-01, 02, 03, 08, 10, 14: Codex agent već danas može generisati sliku bez traga (parser baca stavke), a Claude i Antigravity
agenti u CraftCrewu ne mogu nikako. Jedan hub alat daje svakom agentu isti put: daemon pušta kratak Codex pod-run koji napravi
sliku kroz ChatGPT pretplatu.

## What to do
1. `generate_image {prompt, references?, size?, name?}`: pod-run (`codex exec`, bez korisnikove konfiguracije, samo generisanje),
   provjera da je izlaz slika, fajl u `assets/generated/`, zapis u `GENERATED.md` (prompt, generator, vrijeme), audit red,
   događaj `Generated` + `FileWritten`.
2. Granica po poruci (default 8) s odobrenjem za devetu; odbijanje u `read` režimu; greške limita kroz `detect_limit`; jasna
   greška kad nijedan agent ne može (`agents.capabilities`).
3. `--disable image_generation` na običnim Codex runovima, da se slike prave samo kroz alat (s tragom i granicom).
4. Mjesta koja zavise od nepotvrđenih činjenica (vrsta događaja, putanja fajla) izdvoji u jednu funkciju i označi komentarom;
   smoke iz talasa 1 ih potvrđuje kad ga korisnik pusti.

## Details
Novi `crates/daemon/src/generate.rs`; `crates/core/src/{hub,layout,config}.rs` (alat iza `render_html`), `crates/daemon/src/hub.rs`,
`crates/agents/src/{codex,spawn}.rs`, `crates/proto`, `crates/testkit` (lažni codex koji piše PNG), `docs/ARCHITECTURE.md`.
Migracija, ako treba: **025**. Antigravity generator ostaje za kasnije (traži pravu provjeru). Izvještaj: task 3.

## Out of scope
Pravo generisanje u testovima; API ključevi (nikad).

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
- **Worktree:** `/Users/muhamedmuminovic/Desktop/mms/craftcrew-wt/ai-generation` na grani `crew/ai-generation`. Kod mijenjaš samo tu (apsolutne putanje; `git -C`, `cd` u worktree prije
  `cargo`). Glavni checkout `/Users/muhamedmuminovic/Desktop/mms/craftcrew` ne diraš; u njemu se piše samo izvještaj i status ovog taska (to radi skripta ispod).
- **Početak:** `node /private/tmp/claude-501/s/181451958278/scratchpad/sn.js start .stepnotch/features/47-ai-generisanje-slika-i-videa/units/05-generate-image-tool`.
- **Kraj:** provjere prolaze → `git commit` na svojoj grani (poruka na engleskom, jedna rečenica, bez potpisa) → izvještaj kroz
  `node /private/tmp/claude-501/s/181451958278/scratchpad/sn.js report .stepnotch/features/47-ai-generisanje-slika-i-videa/units/05-generate-image-tool <<'REPORT' … REPORT` (upiše `iterations/01/report.md` i prebaci task u done). Write alat odbija to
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

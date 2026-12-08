---
schema_version: 1
id: c6c92e9e-6fa7-4d5a-a75d-60a05660dc89
slug: dependency-registry-and-detection
title: 'Registar zavisnosti, otkrivanje, `deps.list` / `deps.check`, CLI i doctor'
order: 1
status: done
current_iteration: 1
unit_base: e0545bcb31693bb94053c497a25f267f82afc754
git_base: e0545bcb31693bb94053c497a25f267f82afc754
acceptance:
  - >-
    S lažnim programima: obična gradnja čita `incomplete` i imenuje `drawtext,
    subtitles, vidstabdetect`; puna `ok`; 5.1 `too_old`; Python 3.9 `too_old`
  - >-
    Daemon s `PATH=/usr/bin:/bin` i dalje nalazi `ffmpeg-full` pod lažnim
    Homebrew prefiksom (test)
  - '`doctor --json` nosi `deps`; odgovor starijeg daemona se i dalje parsira'
  - '`craftcrew deps` na ovoj mašini ispisuje stvarno stanje (izlaz u izvještaju)'
  - >-
    Provjere iz odjeljka "Kako se radi" prolaze za dirane crate-ove; izmjena je
    commitovana na grani `crew/ffmpeg-deps`
priority: urgent
tags:
  - ffmpeg-deps
  - wave-1
estimate: null
depends_on: []
checks: []
---

## Context
FFM-01, FFM-03, FFM-04: CraftCrew nema sloj zavisnosti. Daemon pokrenut iz Docka ne nalazi ni `ffmpeg`, ni `brew`, ni dovoljno nov
`python3`; `ffmpeg-full` je keg-only. "Je li ffmpeg instaliran" mora biti provjera mogućnosti: običan Homebrew `ffmpeg` nema
`subtitles`, `drawtext` ni `vidstab*`, pa tri alata skilla ne rade.

## What to do
1. Tabela od sedam redova iz tvog izvještaja kao podaci (`ffmpeg` s `ffprobe`, `python`, `ffmpeg-skill` 4.40.11, `whisper`,
   `whisper-model`, `caption-font`, `homebrew`): čemu služi, kako se otkriva, recept po OS-u, veličina, prava.
2. Otkrivanje: varijable (`CRAFTCREW_FFMPEG`, `CRAFTCREW_FFPROBE`, `CRAFTCREW_PYTHON`, `CRAFTCREW_BREW`…), `~/.craftcrew/tools`,
   `<brew prefix>/opt/ffmpeg-full/bin`, `PATH` login shella, uobičajeni folderi; parseri verzije i mogućnosti (`-version`,
   `-filters`, `-encoders`); stanja `ok`, `missing`, `too_old`, `incomplete` (imenuje šta fali), `unknown`; keš.
3. Javna funkcija za ostale oblasti: `craftcrew_core::deps` daje pravila i tipove, a daemon `deps::find(id) -> Option<Found {path,
   version}>` i `deps::media_path()` (PATH koji se predaje svakom medijskom procesu).
4. IPC `deps.list`, `deps.check {ids?, deep?}`; `craftcrew deps`, `deps check [ID…] [--json]`; odjeljak "Media tools" u `doctor`
   (`DoctorReport.deps`, `#[serde(default)]`).

## Details
Novi `crates/core/src/deps.rs` (pravila, bez I/O) i `crates/daemon/src/deps.rs`; tipovi u novom modulu `crates/proto/src/deps.rs`;
`crates/daemon/src/{methods,doctor}.rs`, `apps/craftcrew/src/` (`deps_cmd.rs`), `docs/ARCHITECTURE.md`. Testovi bez ffmpeg-a i
mreže: lažni programi (shell skripte) kroz varijable. Izvještaj: task 1 i odjeljak "Dependency registry".

## Out of scope
Instalacija (task 02).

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
- **Worktree:** `/Users/muhamedmuminovic/Desktop/mms/craftcrew-wt/ffmpeg-deps` na grani `crew/ffmpeg-deps`. Kod mijenjaš samo tu (apsolutne putanje; `git -C`, `cd` u worktree prije
  `cargo`). Glavni checkout `/Users/muhamedmuminovic/Desktop/mms/craftcrew` ne diraš; u njemu se piše samo izvještaj i status ovog taska (to radi skripta ispod).
- **Početak:** `node /private/tmp/claude-501/s/181451958278/scratchpad/sn.js start .stepnotch/features/51-ffmpeg-skill-i-zavisnosti/units/01-dependency-registry-and-detection`.
- **Kraj:** provjere prolaze → `git commit` na svojoj grani (poruka na engleskom, jedna rečenica, bez potpisa) → izvještaj kroz
  `node /private/tmp/claude-501/s/181451958278/scratchpad/sn.js report .stepnotch/features/51-ffmpeg-skill-i-zavisnosti/units/01-dependency-registry-and-detection <<'REPORT' … REPORT` (upiše `iterations/01/report.md` i prebaci task u done). Write alat odbija to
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

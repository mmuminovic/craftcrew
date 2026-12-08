---
schema_version: 1
id: 939b898b-43ff-4af4-8349-8d514f5d812b
slug: install-missing-dependencies
title: 'Instalacija onoga što nedostaje: `deps.prepare` / `deps.install`'
order: 2
status: done
current_iteration: 1
unit_base: e0545bcb31693bb94053c497a25f267f82afc754
git_base: e0545bcb31693bb94053c497a25f267f82afc754
acceptance:
  - >-
    Lažni `brew` prevodi `ffmpeg` iz `missing` u `ok` uz najmanje dva pusha
    napretka i jedan audit red (test)
  - >-
    Instalater koji padne ostavlja stanje nepromijenjeno i vraća zadnje linije
    loga; pogrešan kontrolni zbir ne raspakuje ništa (testovi)
  - >-
    Bez Homebrewa plan to kaže i ne otvara instalater sam; ništa se ne pokreće
    prije `deps.install`
  - >-
    S lažnim `whisper-cli` i bez modela red čita `missing`; poslije lažnog
    preuzimanja `ok`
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
FFM-01, FFM-08: korisnik traži da CraftCrew instalira zavisnosti koje nedostaju (`ffmpeg-full` i druge). Ništa se ne instalira iza
korisnikovih leđa: prvo plan, pa pristanak, pa rad s vidljivim napretkom.

## What to do
1. `deps.prepare {ids}` → `DepPlan {steps, commands, size, needs_admin, opens_terminal, warnings}`; ne mijenja ništa.
2. `deps.install {ids}`: četiri vrste recepta (komanda upravitelja paketa koju CraftCrew pušta sam: Homebrew, winget, scoop;
   komanda otvorena u terminalu koji korisnik vidi: sve sa `sudo` i Homebrewov instalater; preuzimanje s kontrolnim zbirom
   raspakovano pod `~/.craftcrew/tools/`; samo savjet). Redoslijed zavisnosti; `Push::Dep(DepProgress {id, step, done, total})` s
   trenutnom linijom instalatera; log `~/.craftcrew/logs/deps/<id>-install.log`; audit red `dep_install`; granica 60 min; ponovno
   otkrivanje na kraju.
3. Zakačen `ffmpeg-skill` 4.40.11: tarball s npm registra, SHA-256 `1c4d1d6813150b7ec678a292afab2ce3dd1378a755fe41451259ee4041cb5e30`,
   u `~/.craftcrew/tools/ffmpeg-skill/<version>/`; `[media] skill_dir` u `config.toml` pokazuje na korisnikovu kopiju umjesto toga.
4. Redovi `whisper` i `whisper-model` (`ggml-base.bin`, preuzimanje s kontrolnim zbirom, veličina prikazana prije pristanka).
5. `craftcrew deps install <ID…|--missing> [--yes]`: pokaže plan, pita jednom.

## Details
Fajlovi: `crates/daemon/src/deps.rs`, `crates/core/src/deps.rs`, `crates/proto/src/deps.rs`, `crates/daemon/src/methods.rs`,
`apps/craftcrew/src/deps_cmd.rs`; ponovo koristi `run_installer` iz `crates/agents/src/install.rs` i otvaranje terminala iz
`crates/daemon/src/agent_install.rs`. **Na ovoj mašini ništa ne instaliraj stvarno** (ffmpeg-full, python i whisper-cli već
postoje): testovi idu s lažnim `brew` i lažnim `curl`. Kontrolni zbir modela provjeri prije nego ga upišeš; ako ga ne možeš
potvrditi, red ostaje "advice" i to piše u Not done. Izvještaj: taskovi 2 i 8.

## Out of scope
Prozor (task 07). Linux i Windows recepti su napisani, ali neprovjereni: to piše u izvještaju.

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
- **Početak:** `node /private/tmp/claude-501/s/181451958278/scratchpad/sn.js start .stepnotch/features/51-ffmpeg-skill-i-zavisnosti/units/02-install-missing-dependencies`.
- **Kraj:** provjere prolaze → `git commit` na svojoj grani (poruka na engleskom, jedna rečenica, bez potpisa) → izvještaj kroz
  `node /private/tmp/claude-501/s/181451958278/scratchpad/sn.js report .stepnotch/features/51-ffmpeg-skill-i-zavisnosti/units/02-install-missing-dependencies <<'REPORT' … REPORT` (upiše `iterations/01/report.md` i prebaci task u done). Write alat odbija to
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

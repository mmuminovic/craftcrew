---
schema_version: 1
id: 5c6550fd-28be-4385-90cb-bb5461545b70
slug: video-editing-skill-and-templates
title: Skill `video-editing` i templatei `14-video-editing`
order: 3
status: done
current_iteration: 1
unit_base: e0545bcb31693bb94053c497a25f267f82afc754
git_base: e0545bcb31693bb94053c497a25f267f82afc754
acceptance:
  - 'Test skillova prolazi (frontmatter, alati, tabela faza)'
  - Svaki id komande postoji u instaliranim listama (provjera u izvještaju)
  - Birač templatea navodi najmanje 8 novih templatea u `14-video-editing`
  - >-
    Provjere iz odjeljka "Kako se radi" prolaze za dirane crate-ove; izmjena je
    commitovana na grani `crew/video`
priority: high
tags:
  - video
  - wave-1
estimate: null
depends_on: []
checks: []
---

## Context
VID-02, VID-16 i XSM-01 (audit medijskih skillova): svih devet video skillova pravi reklame; nijedan ne edituje postojeći snimak,
iako FilmCraft 0.20.1 ima `transcript.removePauses`, `transcript.createCaptions`, `clip.sceneEditDetection`,
`media.createProxies`, `essentialSound.*`. Ovo je glavni skill za "editovanje videa".

## What to do
1. `skills/video-editing/SKILL.md` i `reference.md`: recept po poslu (skrati i očisti snimak, titlovi, promjena formata, zvuk,
   poglavlja) s FilmCraft komandama i parametrima; vrste rezova i ritam, speed ramp, redoslijed gradinga (ispravi, uskladi, izgled);
   tabela platformi (veličina, fps, bitrate, glasnoća, dužina); faze `plan`, `rough-cut`, `fixes`, `finals`.
2. Kada medijski alati umjesto aplikacije: mehanički poslovi (rez bez ponovnog kodiranja, spajanje, reformat, glasnoća, GIF,
   kontakt-tabla) i svaka provjera gotovog fajla idu kroz `media_tools` / `media_run` (alati `probe`, `check`, `look` i ostali iz
   liste koju vraća `media_tools`). Export i render prati hub: skill nikad ne šalje `wait: true`.
3. `templates/14-video-editing/`: oko deset poslova (podcast u shortse, talking head skraćen i titlovan, reformat gotovog videa,
   čišćenje i nivelisanje zvuka, dug snimak u poglavlja…).
4. U postojećim skillovima imenuj `scale: 0.5`, `loudnessLufs` i `essentialSound.generateDucking` gdje ih samo opisuju.

## Details
- `crates/core/src/skills.rs`: unos u `BUILTIN` odmah iza `voice-over`; `WITH_PHASES`, `COMPANIONS`.
- Znanje o montaži: `.stepnotch/features/40-audit-po-oblastima/units/09-audit-ext-skills-media/iterations/01/report.md`, stavka 13
  (izvori bez licence: samo ideje i brojevi, svojim riječima). Uži skillovi `talking-head-edit`, `captions`, `shorts-cutdowns`
  su posao agenta za medijske skillove: uputi na njih po imenu, ne dupliraj ih.
- Svaki id komande mora postojati u instaliranim listama. Pravilo "no other programs" u `skills/README.md` preformuliše agent za zavisnosti.

## Out of scope
Uži skillovi i njihovi templatei (media-skills).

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
- **Worktree:** `/Users/muhamedmuminovic/Desktop/mms/craftcrew-wt/video` na grani `crew/video`. Kod mijenjaš samo tu (apsolutne putanje; `git -C`, `cd` u worktree prije
  `cargo`). Glavni checkout `/Users/muhamedmuminovic/Desktop/mms/craftcrew` ne diraš; u njemu se piše samo izvještaj i status ovog taska (to radi skripta ispod).
- **Početak:** `node /private/tmp/claude-501/s/181451958278/scratchpad/sn.js start .stepnotch/features/46-video-editovanje-postojeceg-snimka/units/03-video-editing-skill-and-templates`.
- **Kraj:** provjere prolaze → `git commit` na svojoj grani (poruka na engleskom, jedna rečenica, bez potpisa) → izvještaj kroz
  `node /private/tmp/claude-501/s/181451958278/scratchpad/sn.js report .stepnotch/features/46-video-editovanje-postojeceg-snimka/units/03-video-editing-skill-and-templates <<'REPORT' … REPORT` (upiše `iterations/01/report.md` i prebaci task u done). Write alat odbija to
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

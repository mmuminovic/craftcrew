---
schema_version: 1
id: 776d3fcf-ac8e-4f61-b695-745079ff6d08
slug: import-user-skills
title: 'Uvoz korisnikovih Claude skillova (samo tekst, po izboru sesije)'
order: 5
status: in_progress
current_iteration: 1
unit_base: 449a9300c17fedd5738fb2ae44af712fe61f7d36
git_base: 449a9300c17fedd5738fb2ae44af712fe61f7d36
acceptance:
  - >-
    S privremenim homeom koji ima oba izvora `skills.discover` navodi svaki
    skill jednom (linkovan par jednom), nijedan uključen po defaultu
  - >-
    Sesija koja izabere `claude:x` dobija kopiju bez `allowed-tools` i `hooks`;
    uklanjanje izbora uklanja kopiju, izvor ostaje netaknut
  - >-
    Skill sa skriptama je naveden kao nedostupan s razlogom; skill koji imenuje
    `ELEVENLABS_API_KEY` je označen
  - kittest pokriva listu i pretragu
  - >-
    Provjere iz odjeljka "Kako se radi" prolaze za dirane crate-ove; izmjena je
    commitovana na grani `crew/skills-engine`
priority: high
tags:
  - skills-engine
  - wave-2
estimate: null
depends_on: []
checks: []
---

## Context
SKL-03, SKL-08, SKL-20, XMP-05, XSM-06: korisnik ima 254 skilla u `~/.claude/skills` i 19 u `~/.agents/skills`; CraftCrew čita
samo `~/.craftcrew/skills` i nema uvoz. 23 korisna skilla su samo tekst i radila bi nepromijenjena. Kopija nazvana `ad-creative`
ili `promo-video` bi tiho zamijenila ugrađeni skill.

## What to do
1. `[skills] sources = ["~/.claude/skills", "~/.agents/skills"]` (isključeno po defaultu) i `skills.discover`: ime, opis, izvor,
   licenca, broj fajlova i **vrsta**: `text` (samo `.md`, `.json`, `.csv`, `.txt`) ili `needs programs` (sve ostalo, ili
   `allowed-tools: Bash`), plus zastavice: imenuje API ključ, nudi prijavu ili telemetriju.
2. Sesija može izabrati `text` skillove (id s izvorom: `claude:<name>`, `agents:<name>`; ugrađeni ostaju `builtin:`); kopiraju se u
   radni folder kao korisnikovi, nikad u repo, nikad uključeni po defaultu; `hooks:` i `allowed-tools` iz frontmattera se izostave
   i prijave; sudar imena s ugrađenim zadržava oba.
3. CLI `craftcrew skills list --all` i `skills import`; Settings › Skills: "Your Claude skills" s pretragom i oznakama.

## Details
Backend: `crates/core/src/{skills,config}.rs`, `crates/daemon/src/{runner,sessions,methods}.rs`, `crates/proto`. UI u novom modulu
`crates/ui-egui/src/skills_view.rs`; u `settings_screen.rs` i biraču skillova sesije samo pozivi. Provjera screenshotom:
`--demo --control 7996`. Pravi `~/.claude` se samo čita. Izvještaj: task 3; izvještaji `09` (XSM-06…08) i `10` (T3).

## Out of scope
Skillovi kojima trebaju programi: navode se kao nedostupni, s razlogom.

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
- **Worktree:** `/Users/muhamedmuminovic/Desktop/mms/craftcrew-wt/skills-engine` na grani `crew/skills-engine`. Kod mijenjaš samo tu (apsolutne putanje; `git -C`, `cd` u worktree prije
  `cargo`). Glavni checkout `/Users/muhamedmuminovic/Desktop/mms/craftcrew` ne diraš; u njemu se piše samo izvještaj i status ovog taska (to radi skripta ispod).
- **Početak:** `node /private/tmp/claude-501/s/181451958278/scratchpad/sn.js start .stepnotch/features/48-skillovi-uvoz-i-pravi-izbor/units/05-import-user-skills`.
- **Kraj:** provjere prolaze → `git commit` na svojoj grani (poruka na engleskom, jedna rečenica, bez potpisa) → izvještaj kroz
  `node /private/tmp/claude-501/s/181451958278/scratchpad/sn.js report .stepnotch/features/48-skillovi-uvoz-i-pravi-izbor/units/05-import-user-skills <<'REPORT' … REPORT` (upiše `iterations/01/report.md` i prebaci task u done). Write alat odbija to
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

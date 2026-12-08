---
schema_version: 1
id: 85e09ba8-5084-4f4d-9f6a-cfc4eca44e00
slug: overlays-data-and-slideshow
title: 'Skillovi `lower-thirds`, `logo-sting`, `data-video` i `photo-slideshow`'
order: 7
status: done
current_iteration: 1
unit_base: 449a9300c17fedd5738fb2ae44af712fe61f7d36
git_base: 449a9300c17fedd5738fb2ae44af712fe61f7d36
acceptance:
  - >-
    `lower-thirds`: test s najdužim imenom i prazni rubni frameovi su u
    kontrolnoj listi
  - '`data-video`: pravilo da je svaki broj u izvornim podacima'
  - >-
    Svaki imenovani id komande postoji u instaliranim listama; test skillova
    prolazi
  - >-
    Provjere iz odjeljka "Kako se radi" prolaze za dirane crate-ove; izmjena je
    commitovana na grani `crew/ext-skills-media`
priority: normal
tags:
  - ext-skills-media
  - wave-2
estimate: null
depends_on: []
checks: []
---

## Context
XSM-02: mali, ponovo upotrebljivi dijelovi koji se traže uz svaku montažu, i dva česta formata, nemaju skill.

## What to do
1. `lower-thirds` (EffectCraft): anatomija, tajming, sigurna zona, tabela imena, kompozicija po imenu, test s najdužim imenom,
   prvi i zadnji frame prazan, isporuka preko snimka u FilmCraftu. Prvo provjeri u listi komandi kako EffectCraft izvozi alfa
   kanal; ako ne može, skill to kaže i daje put bez alfe.
2. `logo-sting` (EffectCraft): draw-on, build-on, zvučni udar, 2–5 s, Lottie export (`file.exportLottie` ako postoji).
3. `data-video`: brojevi iz GridCrafta ili CSV-a, statičan frame odobren prvi, redoslijed otkrivanja, brojači, poštene ose; svaki
   broj na ekranu je u izvornim podacima.
4. `photo-slideshow`: redoslijed, spor pokret po fotografiji, promjene na beat, miješane orijentacije.

## Details
- Zajedničke provjere za svaki ugrađeni skill: frontmatter `name` i opis u jednoj liniji (najviše 300 znakova, okidač prvi);
  engleski; samo CraftCrewovi alati i komande aplikacija koje postoje u instaliranim listama; nijedan program, servis ni ključ po
  imenu (medijski poslovi idu kroz `media_tools` / `media_run`); tabela `## Phases` (3–6 redova) za veći rezultat, s jeftinim
  pregledom prije finala; skill u `BUILTIN` (i `WITH_PHASES`, `COMPANIONS` gdje treba) u `crates/core/src/skills.rs`: svoje unose
  ubaci odmah iza unosa `broll-cutaways`.
- Licence: iz MIT i Apache-2.0 izvora smiješ prilagoditi, uz unos u `skills/NOTICE.md` (svoj odjeljak na kraju); iz izvora bez
  licence samo ideje i brojevi, svojim riječima. Ništa iz skillova koji traže cloud ključ, prijavu ili telemetriju.
- U ovom talasu ne imenuj u backtickovima `app_wait`, `app_tools` ni `app_tool` (test skillova ih još ne poznaje u tvojoj grani);
  piši da hub sam prati export i render.
- Izvori su pod `~/.claude/skills/` (samo čitanje). Pojedinosti: tvoj izvještaj, "The best 15" i "Proposed tasks".

## Out of scope
Zvučni paket u repou.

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
- **Worktree:** `/Users/muhamedmuminovic/Desktop/mms/craftcrew-wt/ext-skills-media` na grani `crew/ext-skills-media`. Kod mijenjaš samo tu (apsolutne putanje; `git -C`, `cd` u worktree prije
  `cargo`). Glavni checkout `/Users/muhamedmuminovic/Desktop/mms/craftcrew` ne diraš; u njemu se piše samo izvještaj i status ovog taska (to radi skripta ispod).
- **Početak:** `node /private/tmp/claude-501/s/181451958278/scratchpad/sn.js start .stepnotch/features/49-medijski-skillovi-iz-korisnikove-biblioteke/units/07-overlays-data-and-slideshow`.
- **Kraj:** provjere prolaze → `git commit` na svojoj grani (poruka na engleskom, jedna rečenica, bez potpisa) → izvještaj kroz
  `node /private/tmp/claude-501/s/181451958278/scratchpad/sn.js report .stepnotch/features/49-medijski-skillovi-iz-korisnikove-biblioteke/units/07-overlays-data-and-slideshow <<'REPORT' … REPORT` (upiše `iterations/01/report.md` i prebaci task u done). Write alat odbija to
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

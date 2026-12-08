---
schema_version: 1
id: 5b6baacc-9549-4ea4-b378-518bd0474dc8
slug: polish-pass-and-brand-voice
title: 'Prolaz protiv generisanog izgleda, glas brenda i provjera prije objave'
order: 5
status: done
current_iteration: 1
unit_base: 449a9300c17fedd5738fb2ae44af712fe61f7d36
git_base: 449a9300c17fedd5738fb2ae44af712fe61f7d36
acceptance:
  - '`skills/NOTICE.md` ima `unslop` s licencom i izmjenama, i ostale izvore'
  - Test skillova prolazi
  - '`publishing.md` imenuje korake provjere koji postoje'
  - >-
    Provjere iz odjeljka "Kako se radi" prolaze za dirane crate-ove; izmjena je
    commitovana na grani `crew/ext-skills-marketing`
priority: normal
tags:
  - ext-skills-marketing
  - wave-2
estimate: null
depends_on: []
checks: []
---

## Context
Stavke 4, 9, 10 tvoje liste: UI i grafika koje agent napravi često izgledaju generisano; `tone` u `brand.json` se izmišlja umjesto
da se izvede; ništa ne provjerava fajl naspram granica platforme prije nego ga korisnik objavi.

## What to do
1. `ux-review/signs.md` (znaci po površini, tipografiji, ikonama, razmacima, tekstu, komponentama), tri nivoa (jako, lagano,
   ništa: "never change a good screen to make it different"), devet prolaza po redu u `ui-screens`, "one bright element, quiet
   chrome" u `graphic-design`. Izvor: `unslop` (CC-BY-4.0; atribucija i izmjene u NOTICE; skripte se ne uzimaju).
2. `brand-kit`: `tone` iz korisnikovih stvarnih tekstova; `creative-review`: provjera glasa brenda s težinom i primjerom prije / poslije.
3. `social-formats/publishing.md`: fajl provjeren naspram granica svake platforme (`media_run` s `probe` / `check` za video,
   `image_info` za slike), naslov i opis po platformi, `publish.md` iz kojeg korisnik kopira. CraftCrew nikad ne objavljuje.

## Details
- Zajedničke provjere za svaki ugrađeni skill: frontmatter `name` i opis u jednoj liniji (najviše 300 znakova, okidač prvi);
  engleski; samo CraftCrewovi alati i komande aplikacija koje postoje u instaliranim listama; nijedan program, servis ni ključ po
  imenu; skill u `BUILTIN` (i `COMPANIONS` gdje treba) u `crates/core/src/skills.rs`: svoje unose ubaci odmah iza unosa
  `ad-creative`.
- Licence: iz MIT, Apache-2.0 i CC-BY-4.0 izvora smiješ prilagoditi, uz unos u `skills/NOTICE.md` (svoj odjeljak na kraju; za
  CC-BY navedi i izmjene); iz izvora bez licence samo metoda, svojim riječima.
- U ovom talasu ne imenuj u backtickovima `app_wait`, `app_tools` ni `app_tool`.
- Izvori su pod `~/.claude/skills/` i `~/.claude/plugins/` (samo čitanje). Pojedinosti: tvoj izvještaj, "Top 10" i "Proposed tasks".

- `creative-review` je u talasu 1 dopunio agent za medijske skillove (video pragovi): dodaj svoj odjeljak, ne mijenjaj njegov.

## Out of scope
Objavljivanje.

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
- **Worktree:** `/Users/muhamedmuminovic/Desktop/mms/craftcrew-wt/ext-skills-marketing` na grani `crew/ext-skills-marketing`. Kod mijenjaš samo tu (apsolutne putanje; `git -C`, `cd` u worktree prije
  `cargo`). Glavni checkout `/Users/muhamedmuminovic/Desktop/mms/craftcrew` ne diraš; u njemu se piše samo izvještaj i status ovog taska (to radi skripta ispod).
- **Početak:** `node /private/tmp/claude-501/s/181451958278/scratchpad/sn.js start .stepnotch/features/50-marketinski-skillovi-i-plugini/units/05-polish-pass-and-brand-voice`.
- **Kraj:** provjere prolaze → `git commit` na svojoj grani (poruka na engleskom, jedna rečenica, bez potpisa) → izvještaj kroz
  `node /private/tmp/claude-501/s/181451958278/scratchpad/sn.js report .stepnotch/features/50-marketinski-skillovi-i-plugini/units/05-polish-pass-and-brand-voice <<'REPORT' … REPORT` (upiše `iterations/01/report.md` i prebaci task u done). Write alat odbija to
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

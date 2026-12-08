---
schema_version: 1
id: 411e4d46-6e48-48f8-b710-56c3431337f8
slug: additions-to-existing-skills
title: Dopune postojećih skillova i mapa zvučnih efekata
order: 5
status: done
current_iteration: 1
unit_base: e0545bcb31693bb94053c497a25f267f82afc754
git_base: e0545bcb31693bb94053c497a25f267f82afc754
acceptance:
  - Svaka dopuna imenuje izvor u izvještaju
  - '`creative-review` ima listu i pragove za video'
  - Test skillova prolazi
  - >-
    Provjere iz odjeljka "Kako se radi" prolaze za dirane crate-ove; izmjena je
    commitovana na grani `crew/ext-skills-media`
priority: normal
tags:
  - ext-skills-media
  - wave-1
estimate: null
depends_on: []
checks: []
---

## Context
45 skillova ocjene C nosi pravila kojih ugrađeni skillovi nemaju; `creative-review` ocjenjuje slike i reklame, a nema listu onoga
što film čini "mašinskim" ni mjerljive pragove. XSM-11: zvučni efekti nemaju mapu ni tabelu licenci.

## What to do
`creative-review` (lista "never ship" za video i pragovi: zadržavanje na kraju najviše 1,4 s, zadnji kadar najviše četvrtina
filma, vrijeme čitanja = riječi / 3 + 0,5 s…; stavke 1 i 2); `social-formats` i `delivery-handoff` (broadcast, out-of-home i
web-hero redovi, video QC, imenovanje; stavka 14); `broll-cutaways` (cutaway / panel / ništa); `brand-kit` (blok `motion`);
`promo-video` (pomak cijene was→now, šav loopa); `spec-ad`; `pitch-deck` (dek u naraciju); `product-3d` (ciljne veličine GLB);
`music-for-video/reference.md` (mapa znak → zvuk, tajming, redoslijed miksa glas > efekti > muzika, tabela licenci). Zvučni
fajlovi se NE dodaju u repo.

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

- Nijedan skill ne raste preko sadašnje strukture: pojedinosti idu u njegov referentni fajl. U `delivery-handoff` i `storyboard`
  agent za skillove u istom talasu mijenja formate i spaja `campaign-pack`: dodaj samo svoje odjeljke.

## Out of scope
Novi skillovi.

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
- **Početak:** `node /private/tmp/claude-501/s/181451958278/scratchpad/sn.js start .stepnotch/features/49-medijski-skillovi-iz-korisnikove-biblioteke/units/05-additions-to-existing-skills`.
- **Kraj:** provjere prolaze → `git commit` na svojoj grani (poruka na engleskom, jedna rečenica, bez potpisa) → izvještaj kroz
  `node /private/tmp/claude-501/s/181451958278/scratchpad/sn.js report .stepnotch/features/49-medijski-skillovi-iz-korisnikove-biblioteke/units/05-additions-to-existing-skills <<'REPORT' … REPORT` (upiše `iterations/01/report.md` i prebaci task u done). Write alat odbija to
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

---
schema_version: 1
id: 8ecb6dfd-2fe1-4a4b-9525-a9ab194f0a58
slug: media-engine
title: 'Media engine: `media_tools` i `media_run` u hubu'
order: 4
status: in_progress
current_iteration: 1
unit_base: e0545bcb31693bb94053c497a25f267f82afc754
git_base: e0545bcb31693bb94053c497a25f267f82afc754
acceptance:
  - >-
    S lažnim serverom isti poziv je dozvoljen, odbijen ili dozvoljen po tabeli
    režima, za lažnog Claude, Codex i Gemini agenta (testovi)
  - >-
    Izlaz van foldera sesije je odbijen prije poziva servera; server završava s
    taskom
  - Task bez aplikacija dobija `media_tools` i `media_run` u `tools/list`
  - >-
    Izlaz ručne provjere s pravim skillom je u izvještaju, ili piše zašto nije
    urađena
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
FFM-02: nijedan agent u default režimu ne može pustiti medijski program: hub nema takav alat, skillovima su programi zabranjeni,
Claude dobija `--disallowedTools Bash`, a `agy` tiho odbija shell. Ovo je ono što `ffmpeg-skill` čini upotrebljivim za sva tri
agenta u svim režimima.

## What to do
1. `media_tools {tool?}`: bez `tool` svaki alat s jednom linijom, ulogom i da li samo čita; s njim shema ulaza i primjeri.
   `media_run {tool, arguments}`: provjeren, odlučen politikom, poslan serverovom `tools/call`; PNG koji alat napiše (`look`) se
   prilaže kao slika; svaki izlaz je `FileWritten` i audit red; napredak kao `AgentEvent::Progress` (tip dodaje apps-core u istom
   talasu: ako ga u tvojoj grani nema, označi mjesto komentarom i navedi u follow_ups).
2. Server se pokreće jednom po tasku, na prvu upotrebu: `<python> <tool pack>/mcp/server.py` u folderu sesije, s `PATH`
   (`deps::media_path()`), `FFMPEG_SKILL_ROOTS` (folderi sesije i taska, folderi s materijalom, workspace), `FFMPEG_SKILL_TIMEOUT`,
   `PYTHONDONTWRITEBYTECODE=1` i istim okruženjem bez ključeva koje dobijaju agenti. Gasi se s taskom.
3. Politika za alat bez aplikacije: alati koji samo čitaju rade u Read režimu (`look` piše u `screenshots/`); pisanje unutar
   foldera sesije dozvoljeno u Standard; preko postojećeg fajla ili van workspacea je rizično (u ovom talasu: odbijeno uz jasnu
   poruku u Standard i Auto, dok task 05 ne doda odobrenja); Dangerous sve, bez ograde putanja, uz audit. Hub sam razrješava i
   provjerava svaki argument-putanju.
4. Medijski alati ostaju i tasku bez aplikacija (FFM-13). Zavisnost koja nedostaje: obična rečenica agentu i obavijest korisniku.
5. `fake-ffmpeg-skill` MCP server u testkitu kroz `CRAFTCREW_MEDIA_SERVER`; nijedan test ne traži Python ni FFmpeg.
6. Pravilo "No scripts and no other programs" u `skills/README.md` i ARCHITECTURE › Skills: skillovi i dalje ne nose skripte;
   medijski programi rade samo kroz medijske alate huba. Kredit za `ffmpeg-skill` (MIT) u `skills/NOTICE.md`.

## Details
- `crates/core/src/hub.rs`: definicije i grane dodaj odmah iza `transfer`; `crates/core/src/policy.rs`; novi
  `crates/daemon/src/media.rs`; `crates/daemon/src/{hub,runner}.rs`; `crates/testkit/src/`; `docs/ARCHITECTURE.md`.
- Ručna provjera s pravim skillom (korisnikova kopija `~/.claude/skills/ffmpeg-skill`, samo čitanje, kroz `[media] skill_dir` ili
  varijablu): s privremenim `CRAFTCREW_HOME` i probnim klipom u scratchpadu prođi `media_tools`, `probe` i jedan alat koji piše.
  Bez aplikacija i bez pretplate; izlaz u izvještaj. Skill `video-editing` piše agent za video. Izvještaj: task 5.

## Out of scope
Odobrenja (task 05), pozadinski poslovi (task 06).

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
- **Početak:** `node /private/tmp/claude-501/s/181451958278/scratchpad/sn.js start .stepnotch/features/51-ffmpeg-skill-i-zavisnosti/units/04-media-engine`.
- **Kraj:** provjere prolaze → `git commit` na svojoj grani (poruka na engleskom, jedna rečenica, bez potpisa) → izvještaj kroz
  `node /private/tmp/claude-501/s/181451958278/scratchpad/sn.js report .stepnotch/features/51-ffmpeg-skill-i-zavisnosti/units/04-media-engine <<'REPORT' … REPORT` (upiše `iterations/01/report.md` i prebaci task u done). Write alat odbija to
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

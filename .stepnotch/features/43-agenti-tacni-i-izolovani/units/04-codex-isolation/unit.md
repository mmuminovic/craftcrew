---
schema_version: 1
id: 46f5f31f-efcf-44ca-b15f-2734c74eab83
slug: codex-isolation
title: 'Stvarna izolacija Codexa od tuđih skillova, pluginova i MCP servera'
order: 4
status: done
current_iteration: 1
unit_base: e0545bcb31693bb94053c497a25f267f82afc754
git_base: e0545bcb31693bb94053c497a25f267f82afc754
acceptance:
  - >-
    Test pokazuje zastavice za nove i nastavljene runove, i nijednu kad je
    izolacija isključena
  - >-
    `codex debug prompt-input` s izgrađenim zastavicama navodi samo sistemske
    skillove i one iz foldera (izlaz u izvještaju)
  - Settings tekst je istinit za sva tri agenta
  - >-
    Provjere iz odjeljka "Kako se radi" prolaze za dirane crate-ove; izmjena je
    commitovana na grani `crew/agents`
priority: high
tags:
  - agents
  - wave-1
estimate: null
depends_on: []
checks: []
---

## Context
Audit skillova i pluginova (XMP-01, XMP-02, high) i tvoj AGT-11: `isolate_skills` i `isolate_mcp` se u `codex.rs` ne čitaju.
Codex agent danas kreće s 395 tuđih skillova (19 iz `~/.agents/skills`, među njima `ffmpeg-skill` sa skriptama; 365 iz plugina
`ecc`), s `SessionStart` hookom tog plugina i tri tuđa MCP servera, dok Settings kaže "Only CraftCrew's skills".

## What to do
1. S `isolate_skills`: `--disable plugins` i jedan `-c skills.config=[{path, enabled=false}…]` za svaki `SKILL.md` pod
   `~/.agents/skills` (listu gradi runner i predaje kroz `AgentRunOptions`). Sistemski skillovi `~/.codex/skills/.system` OSTAJU
   (`imagegen` je put do slika kroz pretplatu).
2. S `isolate_mcp`: `-c mcp_servers.<ime>.enabled=false` za svaki server iz `~/.codex/config.toml` osim `craftcrew`.
3. Isto za nastavljene runove. `doctor` navodi šta bi se učitalo kad je izolacija isključena.
4. Hover tekst u Settings kaže šta važi za kojeg agenta (jedna linija u `settings_screen.rs`).

## Details
- Dokaz i provjerene zastavice: `.stepnotch/features/40-audit-po-oblastima/units/10-audit-ext-skills-marketing/iterations/01/report.md`
  (odjeljak "What CraftCrew's agents see today", T1). `codex debug prompt-input` ne šalje prompt i smije se pustiti za provjeru.
- Fajlovi: `crates/agents/src/{codex,adapter}.rs`, `crates/daemon/src/{runner,doctor}.rs`, `crates/testkit` (lažni `codex`),
  `crates/ui-egui/src/settings_screen.rs` (samo tekst), `docs/ARCHITECTURE.md` › Skills.

## Out of scope
Instalacija skillova u `.agents/skills` za Codex (skills-engine).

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
- **Worktree:** `/Users/muhamedmuminovic/Desktop/mms/craftcrew-wt/agents` na grani `crew/agents`. Kod mijenjaš samo tu (apsolutne putanje; `git -C`, `cd` u worktree prije
  `cargo`). Glavni checkout `/Users/muhamedmuminovic/Desktop/mms/craftcrew` ne diraš; u njemu se piše samo izvještaj i status ovog taska (to radi skripta ispod).
- **Početak:** `node /private/tmp/claude-501/s/181451958278/scratchpad/sn.js start .stepnotch/features/43-agenti-tacni-i-izolovani/units/04-codex-isolation`.
- **Kraj:** provjere prolaze → `git commit` na svojoj grani (poruka na engleskom, jedna rečenica, bez potpisa) → izvještaj kroz
  `node /private/tmp/claude-501/s/181451958278/scratchpad/sn.js report .stepnotch/features/43-agenti-tacni-i-izolovani/units/04-codex-isolation <<'REPORT' … REPORT` (upiše `iterations/01/report.md` i prebaci task u done). Write alat odbija to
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

---
schema_version: 1
id: 7b2ea0e7-f0cc-410d-84af-4b5964ba8e17
slug: audit-ffmpeg-deps
title: 'Audit: ffmpeg-skill i instalacija zavisnosti iz CraftCrew-a'
order: 11
status: done
current_iteration: 1
unit_base: b5652079f4eca08b15c9a569a2c4b54622ac5a69
git_base: b5652079f4eca08b15c9a569a2c4b54622ac5a69
acceptance:
  - >-
    Izvještaj `iterations/01/report.md` postoji i ima odjeljke Summary, What
    works well, Findings, Gaps toward the goal, Proposed tasks, Not verified
  - >-
    Svaki nalaz ima ID, težinu (critical/high/medium/low), tip i dokaz
    (`fajl:linija`, komanda i njen izlaz, ili screenshot)
  - >-
    Svaki predloženi task je samostalan: naslov, zašto, šta, fajlovi, kriteriji
    prihvatanja, veličina (S/M/L), zavisnosti
  - U repou nije mijenjano ništa osim izvještaja i statusa ovog taska
  - >-
    Izvještaj ima listu zavisnosti s načinom otkrivanja i receptom instalacije
    po OS-u
  - >-
    Izvještaj upoređuje tri načina pokretanja ffmpeg-skilla i preporučuje jedan
    s razlozima
priority: high
tags:
  - audit
  - ffmpeg-deps
estimate: null
depends_on: []
checks: []
---

## Context
Korisnik želi `ffmpeg-skill` (`~/.claude/skills/ffmpeg-skill`, MIT, 41 Python skripta nad lokalnim FFmpeg-om, s ugovorom
`_contract.py`, MCP serverom `mcp/server.py` i templateima platformi) u CraftCrew-u, i da CraftCrew sam instalira ono što
nedostaje (`ffmpeg-full` i ostalo). Danas CraftCrew skillovima zabranjuje programe, a instalirati zna samo ArtCraft
aplikacije i agente.

## What to do
1. Pročitaj `ffmpeg-skill` cijeli: `SKILL.md`, `references/`, `docs/contract.md`, `scripts/_contract.py`, `_common/`,
   `mcp/server.py`, `templates/`, `package.json`. Pokreni `python3 scripts/_contract.py doctor --json` i
   `contract --json` (samo čitaju) i zapiši šta traži: verzija FFmpeg-a, filteri i biblioteke (libass, freetype/drawtext,
   vidstab, zimg, rubberband, whisper…), Python, Whisper engine, fontovi. Pročitaj i `~/.claude/skills/ffmpeg-usage`.
2. Stanje na računaru: `brew info ffmpeg-full` i `brew info ffmpeg` (razlika, tap, veličina), `ffmpeg -version`,
   `ffmpeg -filters`, `whisper.cpp`, `yt-dlp`, `imagemagick`, `node`, `python3`. Šta od toga treba kojem poslu.
3. Kako CraftCrew danas instalira: `crates/agents/src/install.rs`, `crates/daemon/src/{agent_install,install,doctor}.rs`,
   `crates/craft/src/install.rs`, `install.sh`, ekran Settings; šta se može ponovo iskoristiti (tok napretka, audit, UI).
4. Dizajn zavisnosti: registar (id, čemu služi, kako se otkriva: program, najmanja verzija, potrebne mogućnosti; recept
   instalacije po OS-u: Homebrew formula, apt/dnf, winget/scoop; veličina; treba li sudo), metode daemona
   (`deps.list` / `deps.check` / `deps.install` s napretkom i zapisom u audit), CLI `craftcrew deps …`, red u `doctor`,
   UI u Settings i ponuda "Install" kad skill traži nešto čega nema. Šta kad nema Homebrew-a. Testovi bez pravog ffmpeg-a i
   bez mreže.
5. Kako agenti pokreću `ffmpeg-skill`: uporedi (a) alat huba koji pokreće skripte skilla u folderu sesije (sandbox putanja,
   timeout, klasa dozvole), (b) premošćavanje njegovog MCP servera u hub kao `ffmpeg__…` alata, onako kako hub već radi s
   `<app>__…` alatima, (c) agentov vlastiti shell s listom dozvoljenih komandi. Za svako: radi li s Claude, Codex i `agy`,
   u sva četiri režima dozvola, na Linuxu i Windowsu, i kako se testira. Preporuči jedno.
6. Kako skill ulazi u CraftCrew: ugrađen u repo (MIT → `skills/NOTICE.md`; veličina; kako se ažurira) ili instaliran u
   `~/.craftcrew/skills` iz izvora. Preporuči jedno.

## Details
- Skripte skilla smiješ pokretati samo s `--help`, `doctor` i `contract`; ništa što piše fajlove. Ništa ne instaliraj
  (`brew install` je zabranjen u auditu; `brew info` je u redu).
- `docs/ARCHITECTURE.md` › Skills, Stack, Platforms. `cargo` ne pokreći.

## Out of scope
Ocjena ostalih vanjskih skillova; matrica video poslova (task o videu).

## Izvještaj
`iterations/01/report.md`, na engleskom, najviše oko 400 linija, s ovim odjeljcima:
- `## Summary` — 5 do 10 rečenica: stanje oblasti i najvažnije.
- `## What works well` — kratko, da se dobro ne pokvari.
- `## Findings` — tabela `| ID | Severity | Type | Where | What is wrong | Suggested fix | Size |`; ID s prefiksom oblasti
  (`FFM-01`…), Type: bug / gap / ux / debt / security / perf / docs.
- `## Gaps toward the goal` — šta ovoj oblasti fali do cilja plana (kompletno editovanje slika, editovanje videa, AI kreiranje
  slika i videa kroz Claude, Codex i Antigravity).
- `## Proposed tasks` — poredani po vrijednosti; svaki: naslov, zašto, šta tačno, fajlovi koje dira, kriteriji prihvatanja,
  veličina, zavisnosti, i s čim može ići paralelno.
- `## Not verified` — šta nisi mogao provjeriti i zašto.

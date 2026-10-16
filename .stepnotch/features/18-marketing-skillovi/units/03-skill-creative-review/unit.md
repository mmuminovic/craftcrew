---
schema_version: 1
id: f2d55b54-5062-40ad-9d46-1e84c67d2b86
slug: skill-creative-review
title: Skill creative-review
order: 3
status: done
current_iteration: 1
unit_base: 57c850579977c297f76a8d22641351b62fec1495
git_base: 57c850579977c297f76a8d22641351b62fec1495
acceptance:
  - >-
    `skills/creative-review/SKILL.md`: marketinški audit gotove slike ili videa
    — za video uzeti kadrove u pravilnim razmacima (FilmCraft `file.exportFrame`
    / EffectCraft `comp.saveFrameAs` u folder sesije, ili `app_screenshot`), za
    sliku pregled u punoj veličini i umanjeno na veličinu telefona
  - >-
    Kriteriji sa ocjenom 1–5 i obrazloženjem: hook u prve 1–3 s, jasnoća poruke,
    čitljivost i kontrast, safe zone, tempo i dužina, titlovi (gledanje bez
    zvuka), brend (`brand.json` ako postoji), CTA, tehnička ispravnost
    (rezolucija, odnos, kompresija)
  - >-
    Izlaz: `review-<fajl>.md` u folderu sesije sa ocjenama, top 3 problema i
    konkretnim izmjenama (vrijeme/kadar, šta promijeniti); bez mijenjanja
    originala dok korisnik ne kaže
  - 'Registrovan u `BUILTIN`, prolazi test ispravnosti; red u `docs/GUIDE.md`'
priority: normal
tags:
  - skills
  - marketing
estimate: null
depends_on:
  - 564b4525-cfae-4523-84e3-25c6b638f314
checks:
  - bash .stepnotch/ci-linux.sh lint
  - bash .stepnotch/ci-linux.sh test
---

## Context
Audit kreativa (slika, video) sa ocjenama i konkretnim prijedlozima, kao zahtjev „napravi marketing audit ovog snimka“. Mehanizam (unit „Ugrađeni skillovi u radnom folderu agenta“) kopira skillove iz `skills/` u
`<radni folder>/.claude/skills/`; Claude Code ih bira po `description`, Codex ih čita po spisku u
instrukcijama. Agent radi u ArtCraft aplikacijama (VectorCraft, PhotoCraft, LightCraft,
DesignCraft, EffectCraft, FilmCraft, FigCraft) samo kroz CraftCrew MCP alate.

## What to do
1. Napisati `skills/creative-review/SKILL.md` (i referentne fajlove gdje acceptance kaže) prema pravilima
   ispod i acceptance listi.
2. Dodati skill u `BUILTIN` u `crates/core/src/skills.rs` (svaki fajl sa `include_str!`).
3. Red u `docs/GUIDE.md` u odjeljku o skillovima.

## Details
- Format Claude Code skilla: folder `skills/<name>/` sa `SKILL.md` koji počinje YAML frontmatterom
  `name` (mala slova, cifre i crtice, ≤ 64 znaka, isto kao ime foldera) i `description`
  (≤ 1024 znaka: šta radi **i kada ga koristiti**, jer po njemu model bira skill). Ostali fajlovi
  (`reference.md`, …) se pominju iz `SKILL.md` relativnom putanjom i čitaju po potrebi.
- Sadržaj na engleskom, kratko i operativno: kada se koristi, koraci, checklista kvaliteta,
  imenovanje izlaznih fajlova, šta napisati u završnom sažetku.
- **Bez skripti i spoljnih programa** (ffmpeg, ImageMagick, Python…): agent radi samo kroz
  CraftCrew MCP alate `apps_list`, `app_commands` (sa `filter`), `app_execute`, `app_inspect`,
  `app_screenshot`, `app_ui`, `app_call`, `transfer`, `workspace_info` (`crates/core/src/hub.rs`
  › `tool_definitions`) i zvanične `<app>__…` alate kad postoje.
- Komande aplikacija navoditi kao *primjere* iz `docs/APPS.md` (§ Document commands svake
  aplikacije) uz pravilo „prvo provjeri sa `app_commands` za instaliranu verziju“, jer se komande
  razlikuju po verziji.
- Svi fajlovi idu u folder sesije/zadatka (`workspace_info` ga kaže); verzije kao `-v1`, `-v2`, ne
  preko postojećih fajlova (pisanje preko fajla traži odobrenje).
- Skill se registruje u spisku ugrađenih skillova (`crates/core/src/skills.rs` › `BUILTIN`, iz
  unita „Ugrađeni skillovi u radnom folderu agenta“); postojeći test provjerava njegov frontmatter
  i da pominje samo postojeće CraftCrew alate.
- U `docs/GUIDE.md` (odjeljak o skillovima) jedan red o skillu.
- Drugi skillovi se pominju po imenu (`brand-kit`, `social-formats`, …) kad se nadovezuju; ne
  ponavljati njihov sadržaj.
- Pravila iz `AGENTS.md`: kod ArtCraft aplikacija se ne mijenja; nema API-ja (samo `claude`/`codex` CLI);
  testovi koriste `fake-agent`/`fake-craft` i privremene `CRAFTCREW_HOME`/`CRAFTCREW_WORKSPACE`;
  nema `unwrap`/`expect`/`panic!` u isporučenom kodu; sav kod, tekst UI-ja i CLI-ja na engleskom.
- `cargo xtask ci` mora proći (na Linuxu `craftcrew-app` ne može da se izgradi: tamo
  `cargo test --workspace --exclude craftcrew-app`, clippy, `cargo xtask layers`, `cargo xtask no-api`).
- Rad je na grani `skills-marketing`; commit, bez pusha.

## Out of scope
Ostali skillovi (svaki ima svoj unit), mehanizam i UI (feature 17), recepti (zadnji unit).

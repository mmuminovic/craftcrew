---
schema_version: 1
id: d014da9d-a3cb-47c7-a51e-2adfbcc0dc11
slug: audit-ai-generation
title: 'Audit: kreiranje slika i videa pomoću AI-a (Claude, Codex, Antigravity)'
order: 7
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
    Izvještaj ima matricu agent ili aplikacija × slika / video × kako ×
    provjereno ili pretpostavka
  - Predložena arhitektura generisanja poštuje pravilo samo pretplata
priority: high
tags:
  - audit
  - ai-generation
estimate: null
depends_on: []
checks: []
---

## Context
Korisnik želi da CraftCrew kreira slike i video uz pomoć AI-a kroz Claude, Codex i Antigravity (`agy`). Danas CraftCrew to
izričito ne radi: template s oznakom `generator` samo predaju promptove "alatu za generisanje, što CraftCrew nije". Tvrdo
pravilo ostaje: samo mjesečne pretplate, nikad API ključevi.

## What to do
1. Utvrdi šta svaki agent CLI stvarno može, s dokazom i izvorom:
   - Codex CLI (prijava ChatGPT pretplatom): ima li ugrađeno generisanje slika, kako se uključuje, gdje sprema fajl, koji su
     limiti. Gledaj `codex --help`, podkomande, `~/.codex/` (konfiguracija, samo čitanje) i zvaničnu dokumentaciju.
   - `agy` (Antigravity, Google AI Pro/Ultra): generisanje slika i videa iz CLI-ja, da li postoji i kako.
   - Claude Code: nema generisanje slika; šta može je vizual iz koda (SVG, HTML/CSS → PNG, Remotion, HyperFrames, manim,
     three.js, Lottie) i renderovanje lokalno. Šta je za to potrebno na računaru (node, Chrome, ffmpeg).
2. Aplikacije u `/Applications`: `ArtCraft.app`, `AniCraft.app`, `Craft Anything.app`. Samo pregledom paketa i priloženog
   CLI-ja utvrdi jesu li to alati za AI generisanje, imaju li CLI, MCP ili kontrolni kanal i kakav nalog traže. Korisnik ima
   vlastite Claude skillove `artcraft-slika-reklama` i `artcraft-video-reklama` (potraži ih u `~/.claude/plugins/` i
   `~/.claude/`): pročitaj ih, pokazuju kako on danas generiše u ArtCraftu.
3. Kako CraftCrew danas tretira generisanje: `generator` u templateima (`crates/core/src/templates.rs`, `templates/`),
   skillovi `video-prompts`, `ai-commercial`, `product-scenes`, `storyboard`, uputstva agentu.
4. Predloži arhitekturu: kako sesija traži "napravi sliku / video" i koji agent ili aplikacija to izvrši (npr. alat huba koji
   posao generisanja daje agentu koji to može, ili skill koji vodi agenta), gdje idu fajlovi, kako se vidi u UI-ju, kako se
   prijavljuje da nešto nije moguće na ovom računaru. Za svaki put navedi: provjereno ili pretpostavka.
5. Poseban odjeljak: šta od ovoga krši pravilo "samo pretplata" i zato ne dolazi u obzir.

## Details
- Dozvoljeno: pomoć i verzija CLI-jeva, čitanje lokalne konfiguracije i dokumentacije, pretraga weba (navedi izvore).
- Nije dozvoljeno: slati promptove agentima (troši pretplatu), pokretati ili gasiti aplikacije, instalirati bilo šta.
- `cargo` ne pokreći.

## Out of scope
Editovanje postojećih slika i videa; adapteri agenata kao kod.

## Izvještaj
`iterations/01/report.md`, na engleskom, najviše oko 400 linija, s ovim odjeljcima:
- `## Summary` — 5 do 10 rečenica: stanje oblasti i najvažnije.
- `## What works well` — kratko, da se dobro ne pokvari.
- `## Findings` — tabela `| ID | Severity | Type | Where | What is wrong | Suggested fix | Size |`; ID s prefiksom oblasti
  (`GEN-01`…), Type: bug / gap / ux / debt / security / perf / docs.
- `## Gaps toward the goal` — šta ovoj oblasti fali do cilja plana (kompletno editovanje slika, editovanje videa, AI kreiranje
  slika i videa kroz Claude, Codex i Antigravity).
- `## Proposed tasks` — poredani po vrijednosti; svaki: naslov, zašto, šta tačno, fajlovi koje dira, kriteriji prihvatanja,
  veličina, zavisnosti, i s čim može ići paralelno.
- `## Not verified` — šta nisi mogao provjeriti i zašto.

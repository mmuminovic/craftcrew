---
schema_version: 1
id: 17bdd61a-d0d5-483e-b38f-3edb7bff7556
slug: audit-skills-engine
title: 'Audit: mehanizam i sadržaj skillova, templatea i recepata'
order: 8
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
    Izvještaj ima konkretan prijedlog formata za skill sa skriptama i
    zavisnostima i za uvoz korisnikovih Claude skillova
priority: high
tags:
  - audit
  - skills-engine
estimate: null
depends_on: []
checks: []
---

## Context
CraftCrew ima 36 ugrađenih skillova (`skills/`, ugrađeni u binarni fajl), template promptova (`templates/`, 12 kategorija) i
TOML recepte (`recipes/`). Pravilo danas: skill je znanje i koraci, bez skripti i bez drugih programa. Korisnik sada želi
`ffmpeg-skill` (41 Python skripta) i druge skillove sa svog računara, pa mehanizam mora odlučiti kako ih primiti.

## What to do
1. Mehanizam: `crates/core/src/skills.rs` (BUILTIN, COMPANIONS, kopiranje u radni folder, korisnikovi skillovi u
   `~/.craftcrew/skills`), `crates/core/src/templates.rs` i `build.rs`, `crates/recipes/src/*`,
   `crates/daemon/src/{recipes,templates}.rs`. Greške, granice (veličina, broj fajlova, podfolderi, izvršni fajlovi,
   simboličke veze), testovi.
2. Šta treba da skill smije nositi skripte i tražiti programe: opis zavisnosti u frontmatteru, provjera prije pokretanja,
   kako se skripta pokreće pod svakim od tri agenta i u svakom režimu dozvola, šta s pravilom u `skills/README.md` i testom
   koji ga provodi. Daj konkretan prijedlog formata.
3. Uvoz skillova koje korisnik već ima za Claude Code (`~/.claude/skills`, 254 komada; `~/.agents/skills`; pluginovi):
   otkrivanje, izbor po sesiji, bez kopiranja u repo (licence). Šta treba promijeniti u `skills.rs`, IPC-u i UI-ju.
4. Sadržaj: prođi svih 36 skillova, template i recepte; traži zastarjelo, proturječno, duplikate, predugačko, i mjesta gdje
   skill kaže "CraftCrew ovo ne može" (zipovanje, pokretanje programa, generisanje).
5. Recepti: šta motor može (DAG, varijable, odobrenja), šta fali za medijske tokove (petlja po fajlovima, uslov, paralelni
   koraci, korak koji pokreće lokalni alat).

## Details
- `skills/README.md`, `skills/NOTICE.md`, `templates/README.md`, `recipes/schema.json`, `docs/ARCHITECTURE.md` › Skills,
  Recipes.
- Samo čitanje; `cargo` ne pokreći.

## Out of scope
Ocjena pojedinih vanjskih skillova (dva zasebna taska) i sam `ffmpeg-skill` (zaseban task).

## Izvještaj
`iterations/01/report.md`, na engleskom, najviše oko 400 linija, s ovim odjeljcima:
- `## Summary` — 5 do 10 rečenica: stanje oblasti i najvažnije.
- `## What works well` — kratko, da se dobro ne pokvari.
- `## Findings` — tabela `| ID | Severity | Type | Where | What is wrong | Suggested fix | Size |`; ID s prefiksom oblasti
  (`SKL-01`…), Type: bug / gap / ux / debt / security / perf / docs.
- `## Gaps toward the goal` — šta ovoj oblasti fali do cilja plana (kompletno editovanje slika, editovanje videa, AI kreiranje
  slika i videa kroz Claude, Codex i Antigravity).
- `## Proposed tasks` — poredani po vrijednosti; svaki: naslov, zašto, šta tačno, fajlovi koje dira, kriteriji prihvatanja,
  veličina, zavisnosti, i s čim može ići paralelno.
- `## Not verified` — šta nisi mogao provjeriti i zašto.

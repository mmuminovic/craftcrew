---
schema_version: 1
id: 1f5601a9-00f8-4a9b-9fa5-5556c3a0f859
slug: audit-quality
title: 'Audit: build, CI, testovi, pakovanje, ažuriranje i dokumentacija'
order: 13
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
  - Za svaki poznati nestabilni test piše uzrok ili zašto nije nađen
  - Izvještaj ima preporuku kako agenti u worktree-ima provjeravaju svoj rad
priority: high
tags:
  - audit
  - quality
estimate: null
depends_on: []
checks: []
---

## Context
`cargo xtask ci` (fmt, clippy `-D warnings`, testovi, slojevi, zabrana API-ja) mora proći prije nego što je task gotov.
Raniji izvještaji bilježe testove koji povremeno padaju pod opterećenjem. Slijedi krug u kojem će više agenata paralelno
mijenjati kod, pa CI mora biti pouzdan i brz.

## What to do
1. Osnovni CI: menadžer ga je pustio na čistoj grani; log je u `<scratchpad>/baseline-ci.log` (ako još traje, sačekaj kraj
   ili ga pročitaj dokle je stigao). Zapiši trajanje po koraku i svaki pad.
2. Nestabilni testovi poznati iz ranijih izvještaja: `apps/craftcrew/tests/recipes.rs`
   (`an_approval_holds_the_run_and_a_missing_app_is_skipped`, `the_recipes_screen_methods`, `raw_to_pdf_through_three_apps`),
   `craftcrew-tts` `edge::tests::connection_failures`, `crates/ui-egui/tests/settings_screen.rs`
   (`each_agent_s_default_model_and_effort`). Pročitaj ih, nađi uzrok (fiksni timeouti, redoslijed poruka, dijeljeni
   portovi ili folderi) i, gdje se može, potvrdi ponavljanjem (`cargo test -p <crate> <ime> -- --nocapture`, nekoliko puta).
3. `xtask/src/*.rs` (ci, layers, no-api, smoke, bundle, record-fixtures), `.stepnotch/ci-linux.sh`, `scripts/`,
   `packaging/`, `install.sh`, `crates/daemon/src/self_update.rs`: greške, koraci koji se mogu ubrzati, šta se ne provjerava.
4. Testkit (`crates/testkit`): `fake-agent`, `fake-craft`, `fake_tts`: šta fali da se testira medijski rad (lažni ffmpeg,
   lažna instalacija zavisnosti, lažno generisanje).
5. Pokrivenost: crateovi i moduli s malo ili nimalo testova; ograničenja platformi (Linux testovi, Windows samo build).
6. Dokumentacija: `README.md`, `docs/GUIDE.md`, `docs/SMOKE.md`, `docs/ARCHITECTURE.md`, `.stepnotch/plan.md` i
   `project.md` (još piše "Orkestar"): šta je zastarjelo u odnosu na kod; verzija u `Cargo.toml` (0.9.0) naspram
   instalirane `CraftCrew.app`.
7. Preporuka za paralelni rad: kako više agenata u odvojenim git worktree-ima da provjeri svoj rad bez međusobnog
   ometanja (dijeljeni ili odvojeni `target`, koje testove pustiti lokalno, šta ostaviti menadžeru).

## Details
- `cargo` je ovdje dozvoljen, ali dijeli `target` s osnovnim CI-jem: komande čekaju na zaključavanje. Testovi koriste samo
  `fake-agent` i `fake-craft`; `cargo xtask smoke` ne pokreći (troši pretplatu i dira prave aplikacije).
- Ništa ne mijenjaj: ni testove.

## Out of scope
Kvalitet koda pojedinih oblasti (drugi taskovi).

## Izvještaj
`iterations/01/report.md`, na engleskom, najviše oko 400 linija, s ovim odjeljcima:
- `## Summary` — 5 do 10 rečenica: stanje oblasti i najvažnije.
- `## What works well` — kratko, da se dobro ne pokvari.
- `## Findings` — tabela `| ID | Severity | Type | Where | What is wrong | Suggested fix | Size |`; ID s prefiksom oblasti
  (`QA-01`…), Type: bug / gap / ux / debt / security / perf / docs.
- `## Gaps toward the goal` — šta ovoj oblasti fali do cilja plana (kompletno editovanje slika, editovanje videa, AI kreiranje
  slika i videa kroz Claude, Codex i Antigravity).
- `## Proposed tasks` — poredani po vrijednosti; svaki: naslov, zašto, šta tačno, fajlovi koje dira, kriteriji prihvatanja,
  veličina, zavisnosti, i s čim može ići paralelno.
- `## Not verified` — šta nisi mogao provjeriti i zašto.

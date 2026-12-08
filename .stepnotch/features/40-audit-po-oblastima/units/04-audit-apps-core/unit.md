---
schema_version: 1
id: 74ac361c-d0dc-4ef4-8520-040739b0086b
slug: audit-apps-core
title: >-
  Audit: integracija ArtCraft aplikacija (otkrivanje, kontrola, hub, prenos,
  ažuriranja)
order: 4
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
    Izvještaj kaže šta su ArtCraft.app, AniCraft.app, Craft Anything.app i
    ArtCraft Launcher.app i može li CraftCrew njima upravljati
priority: high
tags:
  - audit
  - apps-core
estimate: null
depends_on: []
checks: []
---

## Context
CraftCrew upravlja zvaničnim ArtCraft aplikacijama kroz njihov kontrolni kanal i MCP (`<app>-cli mcp`), bez izmjene njihovog
koda. Ovaj sloj otkriva i pokreće aplikacije, drži veze, izlaže alate agentima (hub), provodi politiku dozvola, prenosi
fajlove između aplikacija i instalira nova izdanja.

## What to do
1. `crates/craft`: otkrivanje, pokretanje, `ControlClient`, capabilities/adapters/catalog, izdanja i instalacija; greške u
   rubnim slučajevima (aplikacija se sruši, port zauzet, stara verzija, token).
2. Hub (`crates/core/src/hub.rs`, `crates/daemon/src/hub.rs`, `app_calls.rs`): alati koje agent dobija, njihovi opisi,
   validacija ulaza, veličina odgovora, šta agentu fali da radi brže i sigurnije.
3. Politika (`policy.rs`): klasifikacija komandi read / modify / risky, odobrenja, pisanje preko postojećih fajlova, putanje.
4. Prenos (`transfer.rs`): koje kombinacije rade, koje ne i zašto.
5. Ažuriranja i instalacija (`daemon/{updates,install,official,started,probe,self_update}.rs`).
6. U `/Applications` postoje i aplikacije koje CraftCrew možda ne poznaje: `ArtCraft.app`, `AniCraft.app`,
   `Craft Anything.app`, `ArtCraft Launcher.app`. Samo pregledom paketa (Info.plist, sadržaj `Contents/`, priloženi CLI,
   `--help` priloženog CLI-ja ako postoji) utvrdi šta su i imaju li kontrolni kanal ili MCP. Ne pokreći ih i ne gasi ništa.

## Details
- Fajlovi: `crates/craft/src/*.rs`, `crates/core/src/{hub,policy,transfer,fetch}.rs`,
  `crates/daemon/src/{hub,app_calls,transfer,updates,install,official,started,probe,commands,self_update,fetch}.rs`,
  `crates/mcp/src/client.rs`.
- `docs/APPS.md` (veliki: čitaj ciljano), `docs/ARCHITECTURE.md` › How CraftCrew talks to the ArtCraft apps, Transfer.
- Repoi u `~/Desktop/experiments/*craft` su samo za čitanje. `cargo` ne pokreći.

## Out of scope
Šta pojedina aplikacija može za slike i video (dva zasebna taska) i AI generisanje.

## Izvještaj
`iterations/01/report.md`, na engleskom, najviše oko 400 linija, s ovim odjeljcima:
- `## Summary` — 5 do 10 rečenica: stanje oblasti i najvažnije.
- `## What works well` — kratko, da se dobro ne pokvari.
- `## Findings` — tabela `| ID | Severity | Type | Where | What is wrong | Suggested fix | Size |`; ID s prefiksom oblasti
  (`APP-01`…), Type: bug / gap / ux / debt / security / perf / docs.
- `## Gaps toward the goal` — šta ovoj oblasti fali do cilja plana (kompletno editovanje slika, editovanje videa, AI kreiranje
  slika i videa kroz Claude, Codex i Antigravity).
- `## Proposed tasks` — poredani po vrijednosti; svaki: naslov, zašto, šta tačno, fajlovi koje dira, kriteriji prihvatanja,
  veličina, zavisnosti, i s čim može ići paralelno.
- `## Not verified` — šta nisi mogao provjeriti i zašto.

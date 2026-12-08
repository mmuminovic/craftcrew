---
schema_version: 1
id: 99cd2110-1ce4-4720-8041-50a21ffa120b
slug: audit-platform
title: 'Audit: CLI, IPC, MCP server, protokol, konfiguracija, baza i sigurnost'
order: 12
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
  - Izvještaj ima poseban odjeljak o sigurnosti s dokazom za svaki nalaz
priority: high
tags:
  - audit
  - platform
estimate: null
depends_on: []
checks: []
---

## Context
Ispod sesija i aplikacija je platforma: CLI `craftcrew` (klijent daemona), lokalni socket s JSON linijama, MCP server
(`craftcrew mcp`), tipovi u `craftcrew-proto`, `config.toml`, SQLite s migracijama, režimi dozvola i audit zapis.

## What to do
1. CLI (`apps/craftcrew/src/*.rs`; `lib.rs` ima 3000 linija): konzistentnost komandi i poruka, kodovi izlaza, `--json`, šta
   se može samo iz UI-ja a ne iz CLI-ja i obrnuto.
2. IPC (`crates/ipc`): okviri, veličina poruke, timeouti, ponovna veza, verzija protokola između starog klijenta i novog
   daemona, dozvole socketa.
3. MCP (`crates/mcp/src/server.rs`, `apps/craftcrew/src/mcp_control.rs`): ispravnost JSON-RPC-a, alati za vanjske klijente,
   šta fali (sesije, mediji), veliki rezultati i slike.
4. Proto i baza: `crates/proto/src/*.rs`, `crates/core/src/{db,config,paths,legacy}.rs`, `migrations/`, `repo/`:
   kompatibilnost unazad, migracije koje mogu pasti na pola, indeksi, rast baze, validacija konfiguracije.
5. Sigurnost: `crates/core/src/{permissions,policy}.rs` i svuda gdje se pokreće program ili gradi putanja: izlazak iz
   foldera (`..`, simboličke veze), ubacivanje argumenata u `curl`, `osascript`, `hdiutil`, `open`; tokeni i ključevi
   (0600), `fetch_file` (SSRF, veličina, tip), audit koji se može samo dopisivati. Režim Dangerously skip permissions je
   funkcija koju korisnik želi: provjeri da radi potpuno, ne predlaži da se sakrije ili zaključa.
6. Robusnost: `unwrap` i panike su zabranjene lintovima; traži tihe greške (`let _ =`, `.ok()`) koje sakriju kvar.

## Details
- `docs/ARCHITECTURE.md` › Hard rules, Permission modes, CraftCrew as an MCP server, Key types, Folders.
- Samo čitanje; `cargo` ne pokreći.

## Out of scope
Adapteri agenata, hub aplikacija, sesije, UI.

## Izvještaj
`iterations/01/report.md`, na engleskom, najviše oko 400 linija, s ovim odjeljcima:
- `## Summary` — 5 do 10 rečenica: stanje oblasti i najvažnije.
- `## What works well` — kratko, da se dobro ne pokvari.
- `## Findings` — tabela `| ID | Severity | Type | Where | What is wrong | Suggested fix | Size |`; ID s prefiksom oblasti
  (`PLT-01`…), Type: bug / gap / ux / debt / security / perf / docs.
- `## Gaps toward the goal` — šta ovoj oblasti fali do cilja plana (kompletno editovanje slika, editovanje videa, AI kreiranje
  slika i videa kroz Claude, Codex i Antigravity).
- `## Proposed tasks` — poredani po vrijednosti; svaki: naslov, zašto, šta tačno, fajlovi koje dira, kriteriji prihvatanja,
  veličina, zavisnosti, i s čim može ići paralelno.
- `## Not verified` — šta nisi mogao provjeriti i zašto.

---
schema_version: 1
id: 49e66b74-b095-4ffa-a3a4-a1e5bcc5cecf
slug: audit-agents
title: 'Audit: agent adapteri (Claude, Codex, Antigravity)'
order: 3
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
    Za svaki od tri adaptera postoji tabela: flag koji CraftCrew šalje, stanje u
    instaliranoj verziji CLI-ja
priority: high
tags:
  - audit
  - agents
estimate: null
depends_on: []
checks: []
---

## Context
Agenti rade isključivo kao lokalni CLI procesi kroz pretplatu: `claude`, `codex` i `agy` (Antigravity; u kodu `Gemini`).
Adapteri prave komandnu liniju, okruženje, MCP konfiguraciju i čitaju tok događaja.

## What to do
1. Za svaki adapter: koje flagove šalje, kako mapira četiri režima dozvola (Read, Standard, Auto, Dangerous: ovaj zadnji
   mora biti potpun, bez sakrivanja), kako predaje model i effort, skillove, foldere s materijalom i MCP.
2. Uporedi s CLI-jevima instaliranim na ovom računaru: `claude --version`, `claude --help`, `codex --version`,
   `codex --help` (i podkomande), `agy --version`, `agy --help`. Samo pomoć i verzija, nikad prompt (ne troši se pretplata).
   Zapiši flagove koji su zastarjeli, preimenovani ili novi a korisni.
3. Parsiranje događaja: nepoznate linije, djelimičan JSON, veliki izlaz, slike u rezultatima, greške, limit (`limits.rs`),
   prijava (`auth.rs`), čišćenje varijabli za naplatu (`env.rs`).
4. Liste modela (`models.rs`, `daemon/agent_models.rs`): odakle dolaze, šta kad CLI ne odgovori.
5. Instalacija agenata (`install.rs`, `daemon/agent_install.rs`): šta instalira, kako, na kojim platformama; ovo je obrazac
   koji će koristiti i instalacija zavisnosti (ffmpeg…), pa opiši šta se može ponovo iskoristiti.
6. `fake-agent` iz testkita: koliko vjerno oponaša prave CLI-jeve.

## Details
- Fajlovi: `crates/agents/src/*.rs`, `crates/daemon/src/{agent_install,agent_models}.rs`, `crates/core/src/permissions.rs`,
  `crates/testkit/src/{fake_agent,fake_agent_run}.rs`.
- `docs/ARCHITECTURE.md` › Hard rules, Permission modes, Models and effort.
- Samo čitanje; `cargo` ne pokreći.

## Out of scope
Mogu li agenti generisati slike i video (task "Audit: kreiranje slika i videa pomoću AI-a"). Sesije i crew.

## Izvještaj
`iterations/01/report.md`, na engleskom, najviše oko 400 linija, s ovim odjeljcima:
- `## Summary` — 5 do 10 rečenica: stanje oblasti i najvažnije.
- `## What works well` — kratko, da se dobro ne pokvari.
- `## Findings` — tabela `| ID | Severity | Type | Where | What is wrong | Suggested fix | Size |`; ID s prefiksom oblasti
  (`AGT-01`…), Type: bug / gap / ux / debt / security / perf / docs.
- `## Gaps toward the goal` — šta ovoj oblasti fali do cilja plana (kompletno editovanje slika, editovanje videa, AI kreiranje
  slika i videa kroz Claude, Codex i Antigravity).
- `## Proposed tasks` — poredani po vrijednosti; svaki: naslov, zašto, šta tačno, fajlovi koje dira, kriteriji prihvatanja,
  veličina, zavisnosti, i s čim može ići paralelno.
- `## Not verified` — šta nisi mogao provjeriti i zašto.

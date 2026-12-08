---
schema_version: 1
id: e17990fa-6b70-429e-9fcc-aad787b64c39
slug: audit-sessions
title: 'Audit: sesije, crew, rad po fazama i runner'
order: 2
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
    Izvještaj ima opis stanja i prelaza i listu mjesta gdje stanje može ostati
    zaglavljeno
priority: high
tags:
  - audit
  - sessions
estimate: null
depends_on: []
checks: []
---

## Context
Sesija je razgovor u kojem agent (ili agent po aplikaciji s koordinatorom, "crew") radi u ArtCraft aplikacijama; veliki
zahtjev može ići po fazama (Plan first) s Approve / Improve / Decline, Auto-accept i Auto-next. Ovo je srce aplikacije i
najsloženija mašina stanja.

## What to do
1. Nacrtaj (u izvještaju, tekstom) stanja i prelaze: task, poruka sesije, crew korak, projekat i faza; ko ih mijenja i gdje
   se čuvaju.
2. Traži greške: utrke između niti i kanala, stanje koje ostane zaglavljeno (running bez procesa), cancel usred koraka,
   oporavak poslije restarta (`runner::recover`, `phases::reconcile`, `crew::reconcile`), limit pretplate usred posla,
   odobrenje koje niko ne riješi, dupli start.
3. Kontekst i razgovori: kad se počinje svjež razgovor, šta se prenosi, koliko raste prompt (dnevnik `crew.md`, izvještaji
   faza), šta se gubi.
4. Promptovi (`crates/core/src/prompts/`): jasnoća, proturječja, upute koje agent ne može izvršiti.
5. Šta fali za medijski rad: paralelni poslovi (više aplikacija ili varijanti odjednom), dugi renderi i timeouti, napredak,
   serijska obrada mnogo fajlova, metapodaci rezultata (šta je slika, šta video, koja verzija) za galeriju u UI-ju.
6. Testovi: šta `apps/craftcrew/tests/{sessions,crew,phases,phases_cli}.rs` pokrivaju, a šta ne.

## Details
- Fajlovi: `crates/daemon/src/{sessions,crew,phases,runner,reviews,approvals,templates,methods}.rs`,
  `crates/core/src/{runner,journal,layout}.rs`, `crates/core/src/prompts/`, `crates/proto/src/{phases,questions,proposal}.rs`,
  `crates/core/src/repo/`.
- `docs/ARCHITECTURE.md` › Sessions, Work in phases, Working modes; `docs/GUIDE.md` › 6.
- Samo čitanje; `cargo` ne pokreći.

## Out of scope
Adapteri agenata (flagovi, parsiranje događaja), UI ekrani, hub i alati aplikacija.

## Izvještaj
`iterations/01/report.md`, na engleskom, najviše oko 400 linija, s ovim odjeljcima:
- `## Summary` — 5 do 10 rečenica: stanje oblasti i najvažnije.
- `## What works well` — kratko, da se dobro ne pokvari.
- `## Findings` — tabela `| ID | Severity | Type | Where | What is wrong | Suggested fix | Size |`; ID s prefiksom oblasti
  (`SES-01`…), Type: bug / gap / ux / debt / security / perf / docs.
- `## Gaps toward the goal` — šta ovoj oblasti fali do cilja plana (kompletno editovanje slika, editovanje videa, AI kreiranje
  slika i videa kroz Claude, Codex i Antigravity).
- `## Proposed tasks` — poredani po vrijednosti; svaki: naslov, zašto, šta tačno, fajlovi koje dira, kriteriji prihvatanja,
  veličina, zavisnosti, i s čim može ići paralelno.
- `## Not verified` — šta nisi mogao provjeriti i zašto.

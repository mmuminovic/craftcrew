---
schema_version: 1
id: 34d0619b-bce0-43d0-8cf3-c05c69f2a507
slug: audit-image
title: 'Audit: editovanje slika od početka do kraja'
order: 5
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
  - 'Izvještaj ima matricu poslova sa slikama: posao × kako danas × šta fali'
priority: high
tags:
  - audit
  - image
estimate: null
depends_on: []
checks: []
---

## Context
Cilj plana je da CraftCrew bude kompletna aplikacija za editovanje slika. Danas se to radi kroz PhotoCraft, LightCraft,
VectorCraft, DesignCraft i FigCraft, uz skillove, template i recepte. Ovaj audit gleda proizvod, ne sloj koda: može li
korisnik stvarno završiti posao.

## What to do
1. Napravi matricu: tipični poslovi sa slikama (izrezivanje i promjena veličine, retuš, uklanjanje pozadine, korekcija boja,
   razvijanje RAW-a, kompozit, tekst preko slike, serijska obrada foldera, konverzija formata, povećanje rezolucije, izvoz
   po platformama, varijante, prije/poslije, vraćanje na raniju verziju) × kako se to danas radi u CraftCrew-u (aplikacija,
   komanda, alat huba, skill, recept) × šta fali ili je nepouzdano.
2. Za svaku aplikaciju pročitaj njen dio u `docs/APPS.md` i dokumentaciju u `~/Desktop/experiments/<app>/docs/` (samo
   čitanje): šta kontrolni kanal i MCP stvarno nude, šta CraftCrew od toga ne koristi.
3. Pregledaj skillove za slike (`product-photo`, `product-scenes`, `graphic-design`, `social-formats`, `ad-creative`,
   `ad-variants`, `carousel`, `brand-kit`, `app-store-assets`, `typography`, `creative-review`), template `08-print` i
   `09-static-social` i recepte (`resize-for-platforms`, `logo-everywhere`, `raw-to-pdf`, `better-of-two`): tačnost
   komandi, rupe, šta agent ne može izvršiti.
4. Poslovi za koje aplikacija nije potrebna ili je spora (serijska konverzija, promjena veličine 200 slika, kontakt-list,
   metapodaci): na računaru postoje `magick` (ImageMagick) i `sips`. Predloži da li i kako ih CraftCrew treba ponuditi
   agentima (danas skillovi ne smiju pokretati programe).
5. Šta korisniku treba u prozoru aplikacije za rad sa slikama (pregled, poređenje, izbor varijante, ponovi s izmjenom).

## Details
- `crates/craft/src/{capabilities,adapters,catalog}.rs`, `skills/`, `templates/`, `recipes/`, `docs/APPS.md`, `docs/GUIDE.md`.
- Prave aplikacije se ne pokreću i ne gase; ništa se ne instalira. `cargo` ne pokreći.

## Out of scope
Video i zvuk; AI generisanje slika; kod huba i politike (drugi taskovi).

## Izvještaj
`iterations/01/report.md`, na engleskom, najviše oko 400 linija, s ovim odjeljcima:
- `## Summary` — 5 do 10 rečenica: stanje oblasti i najvažnije.
- `## What works well` — kratko, da se dobro ne pokvari.
- `## Findings` — tabela `| ID | Severity | Type | Where | What is wrong | Suggested fix | Size |`; ID s prefiksom oblasti
  (`IMG-01`…), Type: bug / gap / ux / debt / security / perf / docs.
- `## Gaps toward the goal` — šta ovoj oblasti fali do cilja plana (kompletno editovanje slika, editovanje videa, AI kreiranje
  slika i videa kroz Claude, Codex i Antigravity).
- `## Proposed tasks` — poredani po vrijednosti; svaki: naslov, zašto, šta tačno, fajlovi koje dira, kriteriji prihvatanja,
  veličina, zavisnosti, i s čim može ići paralelno.
- `## Not verified` — šta nisi mogao provjeriti i zašto.

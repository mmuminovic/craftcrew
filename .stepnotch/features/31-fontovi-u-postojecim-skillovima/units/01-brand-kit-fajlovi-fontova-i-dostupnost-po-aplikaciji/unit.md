---
schema_version: 1
id: 7a48af70-4e93-4305-a654-82812e72d0b0
slug: brand-kit-fajlovi-fontova-i-dostupnost-po-aplikaciji
title: brand-kit — fajlovi fontova i dostupnost po aplikaciji
order: 1
status: done
current_iteration: 1
unit_base: 5eac370fcfe0657537dfa15cf908c205c0144952
git_base: 5eac370fcfe0657537dfa15cf908c205c0144952
acceptance:
  - '`brand-kit` proverava fontove u svakoj aplikaciji kampanje, a ne samo jednom'
  - >-
    Fajlovi fontova iz materijala idu u `fonts/` sesije i dodaju se u aplikacije
    koje to podržavaju (komande iz `docs/APPS.md`)
  - >-
    `brand.json` u `reference.md` ima `style`, `files`, `apps.<app>` i ulogu
    `captions`; stari oblik je opisan kao i dalje važeći
  - Bez brenda se par fontova bira iz `typography` i zapisuje kao pretpostavka
  - >-
    Rezime ima tabelu uloga, fontova i dostupnosti po aplikaciji; test skillova
    prolazi
priority: high
tags:
  - fonts
  - skills
estimate: null
depends_on: []
checks: []
---

## Context
`skills/brand-kit/SKILL.md` pravi `brand.json` u folderu sesije, koji čitaju svi marketinški
skillovi. Za fontove danas kaže samo: „From the style guide or the vector files' text. Check
with app_commands (filter "font") that the app can use them; if a font is not there, pick a
close one…“. `reference.md` ima
`"fonts": {"heading": {"family", "weight", "fallback"}, "body": {…}}`. Problemi:
- provera se radi jednom, iako svaka aplikacija ima svoju listu fontova;
- fajlovi fontova koje korisnik da (`.ttf`/`.otf`) se ne skupljaju i ne dodaju u aplikacije;
- bez style guide-a nema pravila za izbor.
Pravila za fontove su u skillu `typography`, a komande po aplikaciji u `docs/APPS.md` › Fonts
(lista, dodavanje, npr. VectorCraft `text.addFontFiles`, i fontovi koji nedostaju).

## What to do
1. Korak **Fonts** u `SKILL.md` prepiši ovako:
   - izvori: style guide, fontovi u vektorskim fajlovima (VectorCraft `text.missingFonts`
     posle otvaranja, DesignCraft `documentFonts` iz `file.open`) i fajlovi fontova u
     materijalu korisnika;
   - fajlove fontova iz materijala kopiraj u `fonts/` u folderu sesije (`transfer` ili
     komanda aplikacije, bez programa);
   - za svaku aplikaciju koju kampanja verovatno koristi (VectorCraft, EffectCraft, FilmCraft,
     DesignCraft, FigCraft) proveri font komandom za listu iz `docs/APPS.md` › Fonts. Ako
     nedostaje, a aplikacija ume da ga doda i fajl postoji, dodaj ga i zapiši to;
   - bez brenda izaberi par iz `typography` reference prema tonu i zapiši ga u `assumptions`.
2. U `reference.md` proširi `fonts`:
   ```json
   "fonts": {
     "heading": {"family": "Inter", "style": "Bold", "weight": 700, "files": ["fonts/Inter-Bold.ttf"],
                 "fallback": "Helvetica Neue",
                 "apps": {"vectorcraft": "Inter Bold", "effectcraft": "Inter-Bold", "filmcraft": null}},
     "body": {…},
     "captions": {…}
   }
   ```
   `apps.<app>` je tačno ime koje ta aplikacija prihvata; `null` znači da font tamo nedostaje
   i da se koristi `fallback`. Dodaj ulogu `captions`.
3. Odeljak **Using it**: „use the name from `fonts.<role>.apps.<app>`; when it is `null`, use
   the fallback and say so“.
4. **Check:** `brand-sheet.png` prikazuje svaki font u svojoj ulozi (pangram plus brojevi), a
   posle izvoza se proverava da nema zamenskog fonta, po skillu `typography`.
5. **At the end:** tabela uloga → font → u kojim aplikacijama je dostupan, šta je dodato i šta je
   zamenjeno.

## Details
- Pravila iz `skills/README.md`: engleski, bez programa, samo CraftCrew MCP alati; komande
  prvo proveriti sa `app_commands`.
- Dodavanje fonta u aplikaciju menja njen Fonts folder. Ako je to rizična komanda u
  `docs/APPS.md` › Risky actions, skill kaže da prolazi kroz odobrenje i ne zaobilazi ga.
- Stari `brand.json` (bez `apps`, `style`, `files`) i dalje važi: skill ga dopunjuje kad ga
  koristi i kaže šta je dodao.
- Test skillova (`cargo test -p craftcrew-core skills`) mora da prođe.

## Out of scope
Sam skill `typography`. Ostali vizuelni skillovi i `creative-review`.

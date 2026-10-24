---
schema_version: 1
id: f1da11c7-2920-4051-92a6-07dc15543ead
slug: fontovi-po-aplikaciji-u-docs-apps-md
title: Fontovi po aplikaciji u docs/APPS.md
order: 1
status: done
current_iteration: 1
unit_base: a168084ed0f0bf8d7d80c788ea7fd25b92afeff8
git_base: a168084ed0f0bf8d7d80c788ea7fd25b92afeff8
acceptance:
  - >-
    `docs/APPS.md` ima sekciju `## Fonts` sa tabelom za svih 8 aplikacija
    (lista, dodavanje, nedostaje, zamena, ponašanje bez fonta)
  - >-
    Svaka tvrdnja ima izvor `fajl:linija` iz repoa aplikacije ili je označena
    kao „not verified“
  - Za aplikacije bez neke mogućnosti to piše izričito
  - Postoji kratak odeljak „Font facts for skills“ po aplikaciji
  - U ArtCraft repoima nije ništa izmenjeno (`git status` u njima je čist)
priority: high
tags:
  - fonts
  - skills
  - docs
estimate: null
depends_on: []
checks: []
---

## Context
Skillovi (`skills/*/SKILL.md`) prave tekst na slikama i u videu kroz ArtCraft aplikacije, ali
ne znaju kako svaka aplikacija radi sa fontovima. Zato agent ostavlja podrazumevani font,
ne proverava da li font postoji i ne primeti kada aplikacija tiho iscrta tekst zamenskim
fontom. `docs/APPS.md` je izvor činjenica o aplikacijama za ceo CraftCrew, a skillovi se na
njega pozivaju kao „examples from docs/APPS.md, check with app_commands“. Ova jedinica u
njega dodaje činjenice o fontovima. Na njoj stoje skill `typography` i izmene ostalih
skillova.

Pravilo: repoi u `~/Desktop/experiments/*craft` se **samo čitaju** (`docs/control-protocol.md`,
`docs/mcp.md`, `crates/*/src`, `apps/*/src/main.rs`). U njima se nikad ništa ne menja, ne prave
se grane i ne pokreće se `cargo`.

## What to do
1. Za svaku od osam aplikacija (VectorCraft, PhotoCraft, LightCraft, DesignCraft, EffectCraft,
   FilmCraft, FigCraft, SoundCraft) iz repoa utvrdi i zapiši, sa izvorom `fajl:linija` kao u
   ostatku `docs/APPS.md`:
   - **lista fontova:** komanda i oblik odgovora (porodica, stilovi, debljine, varijabilne
     ose, PostScript ime);
   - **izvori fontova:** sistemski, ugrađeni u aplikaciju, Fonts folder aplikacije, fontovi
     ugrađeni u dokument;
   - **dodavanje fonta:** komanda (npr. VectorCraft `text.addFontFiles`, `text.rescanFonts`) i
     da li je to rizična komanda po `docs/APPS.md` › Risky actions;
   - **fontovi koji nedostaju:** komanda ili polje (VectorCraft `text.missingFonts`,
     DesignCraft `documentFonts` i `warnings` iz `file.open`) i šta aplikacija radi kad font
     nedostaje (zamena, kojim fontom, da li to javlja);
   - **zamena fonta:** VectorCraft `text.replaceFont`, DesignCraft `font.replace`;
   - **postavljanje fonta na tekst:** komande i parametri (VectorCraft `text.setStyle`/
     `setRangeStyle`, EffectCraft `text.sourceText.style`, FilmCraft
     `text.captions.style.font`, FigCraft stil teksta);
   - **posebno:** EffectCraft `text.fontFeatures` i `text.animatorFontAxes`, VectorCraft
     `text.fitHeadline`, FigCraft `--no-system-fonts` / `FIGCRAFT_NO_SYSTEM_FONTS`.
2. Napiši sekciju `## Fonts` u `docs/APPS.md`: tabelu po aplikaciji (lista, dodavanje, nedostaje,
   zamena, ponašanje bez fonta) i ispod nje napomene.
3. Napiši „Font facts for skills“: kratak spisak od nekoliko redova po aplikaciji koji skill
   `typography` može da prepiše u svoj `reference.md`.
4. Ako aplikacija nema neku mogućnost (npr. PhotoCraft nema listu fontova ili SoundCraft nema
   tekst), napiši to izričito: „no font list on the channel“.

## Details
- Ne nagađaj. Svaka tvrdnja ima izvor u repou, a ono što nije potvrđeno se označava kao
  „not verified“, kao u ostatku dokumenta.
- Pogledaj i MCP alate aplikacija (`<app>/docs/mcp.md`, alati kao EffectCraft `list_fonts`),
  jer ih agenti mogu zvati preko `<app>__…`.
- Ne pokreći prave aplikacije. Ako nešto mora da se proveri u radu, zapiši to kao korak za
  `docs/SMOKE.md`, ali ga ne izvršavaj.
- Na vrhu `docs/APPS.md` je tabela sa HEAD i verzijama repoa. Za svaki repo koji pročitaš
  zapiši HEAD koji si video.

## Out of scope
Pisanje skillova (`typography` i ostali su posebne jedinice). Promene koda CraftCrew-a.
Promene u ArtCraft repoima.

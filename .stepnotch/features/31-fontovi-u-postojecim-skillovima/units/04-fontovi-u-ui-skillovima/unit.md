---
schema_version: 1
id: 941ad871-8026-42b1-8f9f-aa2b92b316ff
slug: fontovi-u-ui-skillovima
title: Fontovi u UI skillovima
order: 4
status: done
current_iteration: 1
unit_base: b07e1d9bcf572e28ce8785b72ae6f8a61b744c13
git_base: b07e1d9bcf572e28ce8785b72ae6f8a61b744c13
acceptance:
  - >-
    `ui-design-system` proverava font u FigCraftu i ima skalu tipografije u
    `reference.md`
  - '`ui-screens` koristi samo stilove teksta i proverava zamenski font na izvozu'
  - '`ux-review` ima stavku za tipografiju'
  - Test skillova prolazi
priority: normal
tags:
  - fonts
  - skills
  - ui
estimate: null
depends_on: []
checks: []
---

## Context
`skills/ui-design-system/SKILL.md` pravi stilove teksta u FigCraftu (`style.create` sa
`type: "text"`, imena kao `Type/Heading L`) „in the brand's fonts“. `ui-screens` (sa
`desktop-app.md`, `mobile-app.md`) pominje sistemske fontove platforme (SF Pro 13, Roboto), a
`ux-review` ocenjuje ekrane. Nijedan ne proverava da li FigCraft ima font, ne proverava
zamenski font na izvozu i nema pravila za skalu tipografije. Pravila su u skillu `typography`,
a komande po aplikaciji u `docs/APPS.md` › Fonts (FigCraft: lista ili provera fonta ako je
ima, `--no-system-fonts` za izvoz koji je isti svuda).

## What to do
1. `ui-design-system`:
   - korak **Fonts** pre stilova teksta: font iz `brand.json` ili, za aplikacije, sistemski
     font platforme (SF Pro / Roboto / Segoe UI) kao podrazumevani, sa brendom samo za naslove
     ako tako traži brend; provera u FigCraftu;
   - skala tipografije u `reference.md`: odnos (npr. 1.2 ili 1.25), veličine i prored po
     stilu, najmanji body 16 px na webu i 17 pt na iOS-u, brojevi jednake širine za tabele;
   - checklist: „No fallback font in any text style“, svaki stil ima porodicu, debljinu,
     veličinu i prored.
2. `ui-screens`: tekst samo iz stilova design system-a; provera zamenskog fonta na izvozu
   ekrana.
3. `ux-review`: stavka za tipografiju (hijerarhija, dužina reda, kontrast, Dynamic Type ili
   skaliranje do oko 200 %, zamenski font).

## Details
- Pravila iz `skills/README.md`: engleski, bez programa, samo CraftCrew MCP alati; komande
  prvo proveriti sa `app_commands`.
- Ne dupliraj pravila iz `typography`; upućuj na njega.
- Test skillova (`cargo test -p craftcrew-core skills`) mora da prođe.

## Out of scope
Marketinški skillovi za slike i video, `brand-kit`, `creative-review`.

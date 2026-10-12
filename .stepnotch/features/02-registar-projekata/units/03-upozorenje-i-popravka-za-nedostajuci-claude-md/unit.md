---
schema_version: 1
id: e8c6f007-3aa3-42f9-9043-96b7385dc266
slug: upozorenje-i-popravka-za-nedostajuci-claude-md
title: Upozorenje i popravka za nedostajući CLAUDE.md
order: 3
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    `ork projects list` označava projekte koji imaju AGENTS.md a nemaju
    CLAUDE.md
  - >-
    `ork projects fix-instructions <ime>` pravi CLAUDE.md sa jednom linijom
    `@AGENTS.md` i NE pravi commit
  - Komanda odbija da prepiše postojeći CLAUDE.md
priority: low
tags:
  - faza-1
  - registar
estimate: null
depends_on: []
checks: []
---

## Context
U ciljnim projektima Codex čita `AGENTS.md`, a Claude Code čita `CLAUDE.md`. `photocraft` nema `CLAUDE.md`, pa Claude Code tamo ne vidi pravila projekta. Jednolinijski `CLAUDE.md` sa `@AGENTS.md` uvozi ista pravila.

## What to do
1. U `ork projects list` istakni (žuto) projekte sa AGENTS.md bez CLAUDE.md, uz savet za komandu.
2. `ork projects fix-instructions <ime|--all>`: napravi `CLAUDE.md` sa sadržajem `@AGENTS.md\n` u korenu projekta; bez commit-a; ispiši šta je urađeno i da korisnik sam commit-uje.

## Details
Ovo je eksplicitna komanda korisnika, pa sme da piše u projekat; ne dira ništa drugo. Test radi na privremenom git repou.

## Out of scope
Bilo kakva druga izmena ciljnih projekata.

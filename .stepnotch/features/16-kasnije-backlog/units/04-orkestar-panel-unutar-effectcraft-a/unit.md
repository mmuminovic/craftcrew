---
schema_version: 1
id: 105bc4ab-8f2e-455f-ae99-2a475a5ec8a6
slug: orkestar-panel-unutar-effectcraft-a
title: Orkestar panel unutar EffectCraft-a
order: 4
status: backlog
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    ScriptUI panel za EffectCraft (instalira se kao korisnički panel, bez izmene
    EffectCraft koda) šalje prompt Orkestru i prikazuje stanje zadatka
  - >-
    Radi samo kad korisnik u EffectCraft-u uključi „Allow Scripts to Write Files
    and Access Network“; daemon za to ima lokalni TCP ulaz sa tokenom (isključen
    podrazumevano)
priority: normal
tags:
  - kasnije
  - aplikacije
estimate: null
depends_on: []
checks: []
---

## Context
Plug-in sistemi ArtCraft aplikacija su zatvoreni WASM filteri (bez mreže i procesa), pa Orkestar ne može da bude ekstenzija unutar njih. Jedini izuzetak je EffectCraft, čiji script paneli smeju da koriste mrežu (`effectcraft/docs/plugins.md`, `Socket` u skriptama).

## What to do
1. Panel `Orkestar.jsx` u `extensions/effectcraft/` ovog repoa (instalira se preko File › Scripts › Install ScriptUI Panel…).
2. Daemon: opcioni TCP ulaz na 127.0.0.1 sa tokenom, samo metode `run` i `task.status`.

## Details
Pre rada proveri u `effectcraft/docs/plugins.md` i `scripting-parity.md` šta `Socket` tačno podržava.

## Out of scope
Ostale ArtCraft aplikacije.

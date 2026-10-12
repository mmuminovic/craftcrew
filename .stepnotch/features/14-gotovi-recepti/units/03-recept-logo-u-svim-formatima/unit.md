---
schema_version: 1
id: 3a8c7240-b4b0-4a76-ad33-c2111cfe8c29
slug: recept-logo-u-svim-formatima
title: 'Recept: logo u svim formatima'
order: 3
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    `recipes/logo-svuda.toml`: aktivni VectorCraft dokument → izvoz SVG, PDF i
    PNG (1x i 2x) u `~/Orkestar/razmena/logo/` → postavljanje PNG-a u novi
    PhotoCraft dokument kao pregled
  - Radi bez AI (samo adapteri); e2e sa lažnim aplikacijama prolazi
priority: normal
tags:
  - faza-4
  - recepti
estimate: null
depends_on: []
checks: []
---

## Context
Primer kombinacije bez agenta — brza, predvidiva, besplatna u smislu pretplate.

## What to do
1. Recept sa koracima `kind = "app"` (izvozi preko adaptera VectorCraft-a) i `kind = "transfer"` (PNG → PhotoCraft, `as = "open"`).
2. Promenljive `vars.ime` (osnova imena fajlova) i `vars.velicine` (podrazumevano 1x i 2x).

## Details
Ako VectorCraft nema otvoren dokument, recept staje sa porukom „Otvori logo u VectorCraft-u pa pokreni ponovo“ umesto da sam bira fajl.

## Out of scope
Uređivanje loga (to je posao agenta ili korisnika).

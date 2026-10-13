---
schema_version: 1
id: a0ddd357-7c4e-425e-b0af-1c18af066365
slug: oba-headless-sesije-i-recept-bolji-od-dva
title: '„Oba“: headless sesije i recept bolji od dva'
order: 4
status: done
current_iteration: 1
unit_base: 3672836540fd69b870246ef31d06a0d3beaa9c2a
git_base: 3672836540fd69b870246ef31d06a0d3beaa9c2a
acceptance:
  - >-
    Kad je instaliran `<app>-cli`, hub može za zadatak da pokrene headless
    sesiju (`<app>-cli mcp --headless` ili ekvivalent iz `docs/APLIKACIJE.md`)
    umesto prozora, pa dva agenta rade paralelno u istoj aplikaciji
  - >-
    `ork run --agent both` i „Oba“ u prompt baru rade: Claude i Codex, svaki u
    svojoj headless sesiji sa kopijom ulaznog fajla, izvoze rezultat
  - >-
    `recipes/bolji-od-dva.toml`: posle oba, sudija (agent, read) poredi snimke i
    izvoze i vraća JSON `{ winner, reasons }`; korisnik bira, a izabrani
    rezultat se otvara u aplikaciji sa prozorom
priority: normal
tags:
  - faza-4
  - recepti
  - mcp
estimate: null
depends_on: []
checks: []
---

## Context
Poređenje dva agenta nad istim zadatkom bez sudara u jednom prozoru aplikacije.

## What to do
1. Hub: backend „headless“ po zadatku (child proces zvaničnog CLI-ja).
2. Omogući `--agent both` / „Oba“.
3. Recept + izbor pobednika (`ork recipe pick <run> a|b`).

## Details
Headless sesije ne vide korisnikove otvorene dokumente; rade samo nad kopijama u folderu zadatka.

## Out of scope
Više od dva agenta istovremeno; „Oba“ za aplikacije bez instaliranog `<app>-cli` (tada je opcija onemogućena uz objašnjenje).

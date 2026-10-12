---
schema_version: 1
id: 69a224ff-fc50-455d-bf5a-b5f5b61b0b65
slug: recept-prenos-u-sve-projekte
title: 'Recept: prenos u sve projekte'
order: 3
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    `recipes/prenos-u-sve.yaml` sa `vars.src`, `vars.path`, `vars.targets`
    (podrazumevano svi osim izvora)
  - >-
    Koraci: analiza izvora (read, JSON opis API-ja) → port (foreach odredište,
    šablon iz `ork port`) → provera (foreach) → rezime tabela
priority: normal
tags:
  - faza-4
  - recepti
  - prenos
estimate: null
depends_on: []
checks: []
---

## Context
Jedna funkcija iz jednog projekta ide u ostalih N.

## What to do
1. `recipes/prenos-u-sve.yaml`: `analiza` (agent iz `vars.agent`, projekat `{{vars.src}}`, read) → `port` (`foreach: {{vars.targets}}`, prompt = šablon iz `src/core/prompts/port.md` + analiza) → `provera` (`foreach`, `kind: run`) → `rezime` (tabela: projekat, stanje, provera, broj izmena).
2. Ako šablon za port nije izložen motoru recepata, izloži ga kao `{{prompts.port}}`.

## Details
Analiza vraća JSON `{ public_api: [...], dependencies: [...], tests: [...] }` koji se prosleđuje u svaki port korak kao `{{steps.analiza.json}}`. Izvor se čita isključivo iz read-only snimka.

## Out of scope
Jednokratni `ork port` (Faza 3) i UI prikaz rezultata (recepti u kontrolnoj tabli).

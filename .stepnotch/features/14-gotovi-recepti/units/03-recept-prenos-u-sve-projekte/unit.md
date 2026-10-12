---
schema_version: 1
id: 73c8a136-9519-40d0-8db7-7e6f8092c424
slug: recept-prenos-u-sve-projekte
title: 'Recept: prenos u sve projekte'
order: 3
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    `recipes/prenos-u-sve.toml` sa `vars.src`, `vars.path`, `vars.targets`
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
1. Recept: `analiza` (agent iz `vars.agent`, projekat `{{vars.src}}`, read) → `port` (`foreach = "{{vars.targets}}"`, prompt = `{{prompts.port}}` + analiza) → `provera` (foreach, `kind = "run"`) → `rezime`.
2. Izloži šablon za port motoru recepata kao `{{prompts.port}}` ako to već nije urađeno.

## Details
Analiza vraća JSON `{ public_api, dependencies, tests }`; izvor se čita isključivo iz read-only snimka.

## Out of scope
Jednokratni `ork port` (Faza 3) i UI.

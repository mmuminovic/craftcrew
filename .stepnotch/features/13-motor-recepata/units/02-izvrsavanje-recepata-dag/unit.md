---
schema_version: 1
id: 00073ad9-69f5-4b28-85a4-3fdc462645f3
slug: izvrsavanje-recepata-dag
title: Izvršavanje recepata (DAG)
order: 2
status: done
current_iteration: 1
unit_base: edd39755195d1eff45ee218770a7d6834fdaeee8
git_base: edd39755195d1eff45ee218770a7d6834fdaeee8
acceptance:
  - >-
    „Dijamant“ DAG se izvršava ispravnim redom; nezavisni koraci paralelno ako
    ne dele aplikaciju (`per_app = 1`)
  - >-
    Izlazi i fajlovi se prosleđuju kroz šablone; `on_fail` i preskakanje
    zavisnih koraka rade
  - >-
    `ork recipe resume <run_id>` ponovo pokreće samo neuspele i neizvršene
    korake
priority: normal
tags:
  - faza-4
  - recepti
estimate: null
depends_on: []
checks: []
---

## Context
Motor u daemon-u koji koristi postojeći runner, adaptere i prenos.

## What to do
Migracija `recipe_runs`, `recipe_steps`; `RecipeRunner` sa topološkim raspoređivanjem; režim koraka kroz `resolve_permission` (nivo koraka recepta).

## Details
Koraci koji zavise od neuspelog koraka dobijaju stanje `skipped`; korak koji čeka odobrenje drži ceo recept u `WaitingApproval` dok korisnik ne odluči.

## Out of scope
CLI i UI.

---
schema_version: 1
id: a5006d6f-0e7a-4426-befa-2cb80a271f78
slug: izvrsavanje-dag-a-i-prenos-izlaza-izme-u-koraka
title: Izvršavanje DAG-a i prenos izlaza između koraka
order: 2
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    „Dijamant“ DAG se izvršava ispravnim redom, nezavisni koraci paralelno (u
    okviru limita reda)
  - >-
    `worktree: <stepId>` nastavlja rad u istom worktree-u (pregled vidi diff
    prethodnog koraka)
  - >-
    JSON izlaz: Claude `--json-schema`, Codex `--output-schema <fajl>`; rezultat
    se validira
  - '`ork recipe resume <runId>` ponovo pokreće samo neuspele i neizvršene korake'
priority: normal
tags:
  - faza-4
  - recepti
estimate: null
depends_on: []
checks: []
---

## Context
Motor koji izvršava recept preko postojećeg TaskRunner-a.

## What to do
1. Migracija: `recipe_runs`, `recipe_steps`.
2. `RecipeRunner`: topološko raspoređivanje, `foreach` razvijanje, prosleđivanje izlaza, `run` koraci (shell u worktree-u, timeout), `on_fail`, nastavak.
3. Režim koraka: `resolvePermission` sa `recipeStep` nivoom.

## Details
Koraci koji zavise od neuspelog koraka dobijaju stanje `skipped`.

## Out of scope
CLI i UI.

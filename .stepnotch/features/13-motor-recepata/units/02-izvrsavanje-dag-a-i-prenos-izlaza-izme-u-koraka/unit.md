---
schema_version: 1
id: e44bc2d7-3fd3-4501-894f-8bf74e121842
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
    `worktree = "<step_id>"` nastavlja rad u istom worktree-u (pregled vidi diff
    prethodnog koraka)
  - >-
    JSON izlaz: Claude `--json-schema`, Codex `--output-schema <fajl>`; rezultat
    se validira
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
Motor koji izvršava recept preko postojećeg TaskRunner-a, u daemonu.

## What to do
1. Migracija: `recipe_runs`, `recipe_steps`.
2. `RecipeRunner`: topološko raspoređivanje, razvijanje `foreach`, prosleđivanje izlaza, `run` koraci (shell u worktree-u, timeout), `on_fail`, nastavak.
3. Režim koraka: `resolve_permission` sa nivoom koraka recepta.

## Details
Koraci koji zavise od neuspelog koraka dobijaju stanje `skipped`.

## Out of scope
CLI i UI.

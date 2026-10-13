---
schema_version: 1
id: d511da1e-41dd-4197-867c-8eccedbcce3e
slug: ork-recipe-komande
title: ork recipe komande
order: 3
status: done
current_iteration: 1
unit_base: 3f761ec6fee5028a535781b4045e00721ae81a7e
git_base: 3f761ec6fee5028a535781b4045e00721ae81a7e
acceptance:
  - >-
    `ork recipe list`, `show`, `run <ime|fajl> [--var k=v]... [PermissionArgs]
    [--dry-run]`, `runs`, `resume`
  - >-
    `--dry-run` ispisuje razrešene korake, aplikacije, promptove i režime bez
    pokretanja
  - '`PermissionArgs` na `ork recipe run` zamenjuju režim svih koraka'
priority: normal
tags:
  - faza-4
  - recepti
estimate: null
depends_on: []
checks: []
---

## Context
Pokretanje recepata iz terminala.

## What to do
Komande po kriterijumima; uživo izlaz grupisan po koraku.

## Details
Ugrađeni recepti su `include_str!` u binaru; korisnički sa istim imenom ih zamenjuju.

## Out of scope
UI.

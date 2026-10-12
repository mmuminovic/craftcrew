---
schema_version: 1
id: bfb58c1b-8837-480b-8b80-cc151ecc01d1
slug: ork-recipe-komande
title: ork recipe komande
order: 3
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    `ork recipe list`, `show`, `run <ime|fajl> [--var k=v]... [PermissionArgs]
    [--dry-run]`, `runs`, `resume`
  - '`--dry-run` ispisuje razrešene korake, promptove i režime bez pokretanja'
  - >-
    `PermissionArgs` na `ork recipe run` (uklj.
    `--dangerously-skip-permissions`) zamenjuju režim svih koraka
priority: normal
tags:
  - faza-4
  - recepti
  - cli
estimate: null
depends_on: []
checks: []
---

## Context
Pokretanje recepata iz terminala.

## What to do
Komande po kriterijumima; uživo izlaz kao `ork run`, grupisan po koraku.

## Details
Recepti iz `recipes/` (ugrađeni, `include_str!` u binar) i `~/.orkestar/recipes/` (korisnički; isto ime zamenjuje ugrađeni).

## Out of scope
UI.

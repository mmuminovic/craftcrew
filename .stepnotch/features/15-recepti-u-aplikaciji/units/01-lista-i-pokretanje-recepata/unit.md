---
schema_version: 1
id: 3f3be873-0059-4345-a319-dc87ebfd9d99
slug: lista-i-pokretanje-recepata
title: Lista i pokretanje recepata
order: 1
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - Lista ugrađenih i korisničkih recepata sa opisom; forma za promenljive
  - >-
    `PermissionSelect` za ceo recept + tabela koraka u kojoj se režim (uklj.
    Dangerously skip permissions) menja po koraku
  - >-
    Dry-run pregled pre pokretanja; editor korisničkih recepata (monospace
    `TextEdit`) sa greškama validacije iz daemona
priority: normal
tags:
  - faza-4
  - recepti
  - ui
estimate: null
depends_on: []
checks: []
---

## Context
Recepti dostupni bez terminala.

## What to do
IPC metode (`recipes_list`, `recipe_run`, `recipe_validate`, `recipe_save`) + ekran „Recepti“.

## Details
Korisnički recepti se čuvaju u `~/.orkestar/recipes/`.

## Out of scope
Grafički prikaz izvršavanja.

---
schema_version: 1
id: c5f81c3f-57e2-4eed-bcb2-48dee80f8476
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
    Dry-run pregled pre pokretanja; editor korisničkih recepata sa greškama
    validacije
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
API rute (`GET /api/recipes`, `POST /api/recipes/:name/run`, `POST /api/recipes/validate`, `PUT /api/recipes/:name`) + ekran „Recepti“.

## Details
Korisnički recepti se čuvaju u `~/.orkestar/recipes/`.

## Out of scope
Grafički prikaz izvršavanja.

---
schema_version: 1
id: 643f2f8c-f712-4c65-ac25-35a23db99098
slug: mreza-projekata-sa-uzivo-streamom
title: Mreža projekata sa uživo streamom
order: 2
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    Kartica po projektu: ime, grana, prljav/čist, oznake, broj aktivnih zadataka
    po agentu
  - >-
    Aktivni zadaci na kartici prikazuju poslednjih ~6 linija toka uživo (tekst +
    alati), ikonicu agenta i bedž režima
  - Filter po oznaci; izbor kartica (checkbox) se prenosi u prompt bar
priority: normal
tags:
  - faza-2
  - ui
estimate: null
depends_on: []
checks: []
---

## Context
Glavni ekran — svi projekti i svi agenti na jednom mestu.

## What to do
1. Ekran „Projekti“: mreža kartica.
2. Uživo tok iz WS događaja (tekst, `→ alat`, izmene fajlova), skraćeno.
3. Klik na karticu → detalji projekta (lista zadataka, crate-ovi, podešavanja).

## Details
Za veliki broj događaja koristi virtualizovanu listu.

## Out of scope
Prompt bar.

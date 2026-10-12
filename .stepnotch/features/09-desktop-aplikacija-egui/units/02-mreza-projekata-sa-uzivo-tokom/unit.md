---
schema_version: 1
id: 35764fbb-5429-4ef8-ba22-d2f6f387e0ba
slug: mreza-projekata-sa-uzivo-tokom
title: Mreža projekata sa uživo tokom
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
  - Filter po oznaci; izbor kartica se prenosi u prompt bar
  - >-
    `egui_kittest` test sa lažnim stanjem i snimak ekrana preko `ui.screenshot`
    pregledan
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
1. Ekran „Projekti“: mreža kartica (`egui::Grid` ili raspored po širini).
2. Uživo tok iz push događaja (tekst, `→ alat`, izmene fajlova), skraćeno.
3. Klik na karticu → detalji projekta (lista zadataka, crate-ovi, podešavanja).

## Details
Za duge liste koristi `ScrollArea::show_rows`.

## Out of scope
Prompt bar.

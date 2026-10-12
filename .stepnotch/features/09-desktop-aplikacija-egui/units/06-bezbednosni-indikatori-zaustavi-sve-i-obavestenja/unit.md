---
schema_version: 1
id: 45a1a29b-1171-473d-84c0-f3ac394e858d
slug: bezbednosni-indikatori-zaustavi-sve-i-obavestenja
title: 'Bezbednosni indikatori, Zaustavi sve i obaveštenja'
order: 6
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    Crveni bedž „SKIP PERMISSIONS“ na svakoj kartici/zadatku/redu u dangerous
    režimu i brojač aktivnih dangerous zadataka u gornjoj traci
  - „Zaustavi sve“ (uz potvrdu) zaustavlja sve aktivne zadatke
  - 'Opciona macOS obaveštenja kad zadatak završi, padne ili udari u limit'
  - Ekran „Audit“ prikazuje dangerous pokretanja i spajanja
priority: normal
tags:
  - faza-2
  - ui
  - dozvole
estimate: null
depends_on: []
checks: []
---

## Context
Dangerous režim je dozvoljen, ali korisnik u svakom trenutku vidi gde je uključen i može sve da zaustavi.

## What to do
1. Kontrola `DangerBadge` svuda gde se prikazuje zadatak.
2. „Zaustavi sve“ → `cancel_all`.
3. Obaveštenja preko `notify-rust` (uključuju se u podešavanjima).
4. Ekran „Audit“.

## Details
Spajanja takođe upisuj u audit (akcija `merge`) ako to već nije urađeno.

## Out of scope
Odobravanje alata iz aplikacije (Faza 3).

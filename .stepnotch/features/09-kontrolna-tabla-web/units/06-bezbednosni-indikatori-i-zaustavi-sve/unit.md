---
schema_version: 1
id: b5f2c7c3-df1f-44f9-9728-fa3b432e7214
slug: bezbednosni-indikatori-i-zaustavi-sve
title: Bezbednosni indikatori i Zaustavi sve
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
  - 'Opciona browser obaveštenja kad zadatak završi, padne ili udari u limit'
  - Stranica Audit prikazuje dangerous pokretanja i spajanja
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
1. `DangerBadge` komponenta svuda gde se prikazuje zadatak.
2. Dugme „Zaustavi sve“ → `POST /api/cancel-all`.
3. Notification API (uz dozvolu korisnika).
4. Ekran „Audit“ iz `GET /api/audit`.

## Details
Spajanja takođe upisuj u audit (akcija `merge`) ako to već nije urađeno.

## Out of scope
Odobravanje alata iz UI-ja (Faza 3).

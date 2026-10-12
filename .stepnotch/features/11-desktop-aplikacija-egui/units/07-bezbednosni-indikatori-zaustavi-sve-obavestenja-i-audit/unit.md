---
schema_version: 1
id: d63191f7-70cd-4002-809f-8389609a8d31
slug: bezbednosni-indikatori-zaustavi-sve-obavestenja-i-audit
title: 'Bezbednosni indikatori, Zaustavi sve, obaveštenja i Audit'
order: 7
status: done
current_iteration: 1
unit_base: ea81b110c435456f363e4987415b4c4b6a6ea505
git_base: ea81b110c435456f363e4987415b4c4b6a6ea505
acceptance:
  - >-
    Crveni bedž „SKIP PERMISSIONS“ na svakoj kartici/zadatku u dangerous režimu
    i brojač u gornjoj traci
  - „Zaustavi sve“ (uz potvrdu) zaustavlja sve aktivne zadatke
  - >-
    Opciona macOS obaveštenja: zadatak završen, pao, čeka odobrenje, limit
    pretplate, novo izdanje
  - 'Ekran „Audit“: dangerous pokretanja, odobrenja, instalacije i ažuriranja'
priority: normal
tags:
  - faza-3
  - ui
  - dozvole
estimate: null
depends_on: []
checks: []
---

## Context
Dangerous režim je dozvoljen, ali korisnik u svakom trenutku vidi gde je uključen i može sve da zaustavi.

## What to do
`DangerBadge` kontrola, `cancel_all`, obaveštenja preko `notify-rust` (uključuju se u podešavanjima), ekran Audit.

## Details
Spajanja nema u ovom planu; audit beleži `dangerous_run`, odobrenja/odbijanja, `install`, `update`, `rollback`. Obaveštenja koriste naslov aplikacije i zadatka, nikad sadržaj dokumenata.

## Out of scope
Pregled sa telefona (backlog).

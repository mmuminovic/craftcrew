---
schema_version: 1
id: e2315086-081c-4c48-8ead-cc9c866173e4
slug: uzivo-prikaz-dag-a-recepta
title: Uživo prikaz DAG-a recepta
order: 2
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    Graf koraka (`@xyflow/react`) sa bojama stanja koje se menjaju uživo; klik
    vodi na stranicu zadatka koraka
  - >-
    Za „bolji od dva“ panel sa odlukom sudije i dugmadima „Spoji A“, „Spoji B“,
    „Spoji oba po planu“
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
Pregled toka kombinacija u realnom vremenu.

## What to do
1. Ruta `/recipes/runs/:id`: graf koraka + bočni panel sa detaljima izabranog koraka (tok, izlaz).
2. Panel odluke za „bolji od dva“ koji poziva akciju izbora pobednika.

## Details
Čvorovi: id koraka, agent/projekat, režim (crveni okvir za dangerous), stanje; ivice iz `needs`. Podaci dolaze iz WS događaja (`kind: "recipe"`). Za `foreach` korake prikaži grupu podčvorova po projektu.

## Out of scope
Uređivanje recepta u grafu (samo prikaz).

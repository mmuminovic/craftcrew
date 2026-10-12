---
schema_version: 1
id: 45955c80-0666-4d3c-aa0d-9254badcbd1b
slug: istorija-i-potrosnja
title: Istorija i potrošnja
order: 7
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    Ekran Zadaci: filteri (projekat, agent, stanje, režim, datum), pretraga po
    tekstu prompta, straničenje
  - >-
    Prikaz trajanja, broja poteza i tokena kada ih CLI prijavi — bez iznosa u
    dolarima (pretplata)
  - 'Rezime: zadaci danas po agentu, procenat uspeha, broj pogodaka limita'
priority: normal
tags:
  - faza-2
  - ui
estimate: null
depends_on: []
checks: []
---

## Context
Pregled rada kroz vreme i potrošnje pretplate.

## What to do
1. `GET /api/tasks` sa filterima i straničenjem (proširi ako treba).
2. Tabela i rezime vidžeti.

## Details
Ako Claude izveštaj sadrži `total_cost_usd`, NE prikazuj ga kao trošak — na pretplati to nije naplata.

## Out of scope
Grafikoni po danima (opciono, kasnije).

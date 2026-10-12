---
schema_version: 1
id: a7cc9ea9-a19d-4817-9aff-38ba49d838cc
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
1. Proširi IPC metodu za listu zadataka filterima i straničenjem ako treba.
2. Tabela (`egui_extras::TableBuilder`) i rezime.

## Details
Ako Claude izveštaj sadrži `total_cost_usd`, NE prikazuj ga kao trošak — na pretplati to nije naplata.

## Out of scope
Grafikoni po danima.

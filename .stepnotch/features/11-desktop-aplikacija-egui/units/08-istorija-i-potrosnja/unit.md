---
schema_version: 1
id: 8a488d61-5bae-447c-9f7e-54ebacc3ac21
slug: istorija-i-potrosnja
title: Istorija i potrošnja
order: 8
status: done
current_iteration: 1
unit_base: 8980ef813b46e398177acba9d60ab3153bbf7a25
git_base: 8980ef813b46e398177acba9d60ab3153bbf7a25
acceptance:
  - >-
    Ekran Zadaci: filteri (aplikacija, agent, stanje, režim, datum), pretraga po
    promptu, straničenje
  - >-
    Trajanje, broj poteza i tokena kada ih CLI prijavi — bez iznosa u dolarima
    (pretplata)
  - >-
    Rezime: zadaci danas po agentu i po aplikaciji, procenat uspeha, broj
    pogodaka limita
priority: normal
tags:
  - faza-3
  - ui
estimate: null
depends_on: []
checks: []
---

## Context
Pregled rada kroz vreme i potrošnje pretplate.

## What to do
Tabela (`egui_extras::TableBuilder`) i rezime; IPC lista zadataka sa filterima.

## Details
Ako Claude izveštaj sadrži `total_cost_usd`, NE prikazuj ga kao trošak — na pretplati to nije naplata.

## Out of scope
Grafikoni po danima.

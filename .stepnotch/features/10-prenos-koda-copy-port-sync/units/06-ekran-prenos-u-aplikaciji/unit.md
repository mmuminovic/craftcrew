---
schema_version: 1
id: 757b8c56-37ef-4c9d-8bb9-9cc26ab18a94
slug: ekran-prenos-u-aplikaciji
title: Ekran Prenos u aplikaciji
order: 6
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    Izvor: stablo projekta (prvo `crates/`, učitava se po potrebi); odredište:
    jedan ili više projekata
  - >-
    Režimi Copy | Port | Sync, izbor agenta i `PermissionSelect` (uklj.
    Dangerously skip permissions), napomena
  - 'Pregled pre slanja: lista fajlova (copy) ili generisani prompt (port)'
  - >-
    Tabela „Isti crate u svim projektima“ prikazuje broj linija po projektu za
    izabrani crate
priority: normal
tags:
  - faza-3
  - prenos
  - ui
estimate: null
depends_on: []
checks: []
---

## Context
Vizuelni prenos: izaberi crate u jednom projektu i pošalji ga u druge.

## What to do
1. IPC metode: `project_tree(name, path)`, `crate_compare(crate)` (LOC po projektu, računa se po potrebi i kešira), uz postojeće `copy`, `port`, `sync`.
2. Ekran „Prenos“ u `orkestar-ui-egui`.

## Details
Brojanje linija samo `*.rs` u `crates/<crate>/`, bez `target/`.

## Out of scope
Recepti.

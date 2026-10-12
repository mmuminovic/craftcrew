---
schema_version: 1
id: a4948874-2f54-4743-bc88-faa261aba9f8
slug: panel-za-prenos-u-kontrolnoj-tabli
title: Panel za prenos u kontrolnoj tabli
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
1. API: `GET /api/projects/:name/tree?path=`, `GET /api/crates/:crate` (LOC po projektu, računa se po potrebi i kešira), `POST /api/copy`, `POST /api/port`, `POST /api/sync`.
2. Ekran „Prenos“.

## Details
Brojanje linija samo `*.rs` u `crates/<crate>/`, bez `target/`.

## Out of scope
Recepti.

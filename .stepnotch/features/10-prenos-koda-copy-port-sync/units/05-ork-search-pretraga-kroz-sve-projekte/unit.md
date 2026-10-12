---
schema_version: 1
id: 4d6ae134-ee79-4d4a-bd57-1a73ab3d4ed5
slug: ork-search-pretraga-kroz-sve-projekte
title: 'ork search: pretraga kroz sve projekte'
order: 5
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    `ork search "<regex>" [ProjectSelectorArgs] [--glob '*.rs'] [-i] [--max n]
    [--json]` vraća rezultate grupisane po projektu sa brojevima linija
  - Pretraga ide paralelno (nit po projektu) preko `git grep -n -I -E`
  - IPC metoda `search` vraća iste rezultate
priority: normal
tags:
  - faza-3
  - prenos
estimate: null
depends_on: []
checks: []
---

## Context
Pretragu kroz svih 6 projekata koriste CLI, aplikacija i MCP alati (agent u jednom projektu pita „kako je ovo urađeno u ostalima?“).

## What to do
`orkestar-core::search` + CLI + IPC metoda.

## Details
`git grep` poštuje `.gitignore` i preskače `target/`.

## Out of scope
Semantička pretraga.

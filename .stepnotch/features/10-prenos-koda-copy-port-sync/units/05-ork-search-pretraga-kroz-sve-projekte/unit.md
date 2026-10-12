---
schema_version: 1
id: ce154267-a008-4197-a792-8ea107a4d217
slug: ork-search-pretraga-kroz-sve-projekte
title: 'ork search: pretraga kroz sve projekte'
order: 5
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    `ork search "<regex>" [selektori] [--glob '*.rs'] [-i] [--max n] [--json]`
    vraća rezultate grupisane po projektu sa brojevima linija
  - Pretraga ide paralelno preko `git grep -n -I -E`
  - '`GET /api/search` vraća iste rezultate'
priority: normal
tags:
  - faza-3
  - prenos
estimate: null
depends_on: []
checks: []
---

## Context
Pretraga kroz svih 6 projekata koriste CLI, UI i MCP alati (agent u jednom projektu pita „kako je ovo urađeno u ostalima?“).

## What to do
`src/core/search.ts` + CLI + API ruta.

## Details
`git grep` poštuje `.gitignore` i preskače `target/`.

## Out of scope
Semantička pretraga.

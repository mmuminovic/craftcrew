---
schema_version: 1
id: 566ecbd6-7785-4c64-8399-cfd872dd7f4c
slug: recept-unakrsni-pregled-claude-codex
title: 'Recept: unakrsni pregled (Claude ↔ Codex)'
order: 1
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    `recipes/unakrsni-review.yaml`: piše → provera → pregled (drugi agent, read,
    JSON nalazi) → popravka (prvi agent, isti worktree) → provera
  - Promenljive `writer` i `reviewer` omogućavaju obrnut smer
  - '`--dry-run` je ispravan; e2e sa lažnim binarima prolazi'
priority: normal
tags:
  - faza-4
  - recepti
estimate: null
depends_on: []
checks: []
---

## Context
Jedan model piše, drugi traži greške — najveća korist od dva različita agenta.

## What to do
Recept + JSON šema nalaza `{ issues: [{ severity, file, line, description }], verdict }`.

## Details
Korak popravke dobija `{{steps.review.output}}`.

## Out of scope
UI.

---
schema_version: 1
id: cd5ecc9b-e5f5-4f85-a066-923604a94250
slug: recept-audit-dupliranih-crate-ova
title: 'Recept: audit dupliranih crate-ova'
order: 4
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    `{{registry.sharedCrates}}` na ovoj mašini daje ≥ 10 crate-ova koji postoje
    u ≥ 2 projekta (color, geom, engine, render, ui-egui…)
  - >-
    Za svaki crate read-only analiza nad snimcima svih projekata vraća JSON `{
    crate, best_impl, feature_matrix, extract_to_shared, risks }`
  - Izveštaj se piše u `~/.orkestar/reports/audit-<datum>.md` i vidi u UI-ju
priority: normal
tags:
  - faza-4
  - recepti
  - rust
estimate: null
depends_on: []
checks: []
---

## Context
Šest projekata ima crate-ove istog imena sa različitim implementacijama. Audit pokazuje koja je najbolja i šta vredi izvući u zajednički crate.

## What to do
1. `registry.sharedCrates` (ime → projekti) u registru.
2. Recept + generisanje izveštaja.

## Details
Sve u read režimu — ništa se ne menja.

## Out of scope
Samo izvlačenje u zajednički crate (to je posebna odluka korisnika).

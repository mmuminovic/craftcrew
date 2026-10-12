---
schema_version: 1
id: cd22a0e9-dd3a-4a2d-b2a0-e191f431a34b
slug: ork-port-ai-portovanje-crate-a-ili-funkcije
title: 'ork port: AI portovanje crate-a ili funkcije'
order: 3
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    `ork port photocraft:crates/psd effectcraft` pravi zadatak u worktree-u
    odredišta sa read-only snimkom izvora u readDirs (Claude: `--add-dir` +
    zabrana Edit/Write nad snimkom)
  - Prompt za portovanje se generiše iz šablona i testiran je snapshot testom
  - >-
    `--agent both` pravi dva zadatka za poređenje; opcije dozvola (uklj.
    Dangerously skip permissions) rade kao u `ork run`
priority: high
tags:
  - faza-3
  - prenos
  - rust
estimate: null
depends_on: []
checks: []
---

## Context
Glavni oblik „prebacivanja fajlova“ između ArtCraft projekata: prenos funkcionalnosti uz prilagođavanje imenima i API-ju odredišta.

## What to do
1. `ork port <src>:<crate|putanja> <dst> [--agent claude|codex|both] [--note "…"] [opcije dozvola]`.
2. Šablon `src/core/prompts/port.md` (srpski) sa: putanjom snimka izvora, šta se prenosi, imenom odredišta, crate-ovima oba projekta iz registra, pravilima:
   - preimenuj pakete `<src>-*` → `<dst>-*` i `use <src>_*` → `<dst>_*`
   - ako odredište već ima crate istog imena: uporedi i dopuni, ne zamenjuj naslepo
   - zadrži licencna zaglavlja; prenesi/dodaj testove
   - `cargo check -p <dst>-<crate>` mora proći
   - završi izveštajem: šta je preneseno, šta nije, razlike u API-ju
3. Upis u `transfers`.

## Details
Za Codex se snimak navodi u promptu (vidi nalaz iz Codex adaptera o čitanju van workspace-a).

## Out of scope
`sync`, UI.

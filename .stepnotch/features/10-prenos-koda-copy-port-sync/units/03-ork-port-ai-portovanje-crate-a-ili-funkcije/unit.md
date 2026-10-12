---
schema_version: 1
id: 6a812946-2bdb-406b-a425-3eaa48067acd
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
    odredišta sa read-only snimkom izvora u `read_dirs` (Claude: `--add-dir` +
    zabrana Edit/Write nad snimkom)
  - Prompt za portovanje se generiše iz šablona i testiran je snapshot testom
  - >-
    `--agent both` pravi dva zadatka za poređenje; `PermissionArgs` (uklj.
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
1. `ork port <src>:<crate|putanja> <dst> [--agent claude|codex|both] [--note "…"] [PermissionArgs]`.
2. Šablon `crates/core/src/prompts/port.md` (`include_str!`, srpski) sa: putanjom snimka izvora, šta se prenosi, imenom odredišta, crate-ovima oba projekta iz registra, pravilima:
   - preimenuj pakete `<src>-*` → `<dst>-*` i `use <src>_*` → `<dst>_*`
   - ako odredište već ima crate istog imena: uporedi i dopuni, ne zamenjuj naslepo
   - poštuj AGENTS.md odredišta (npr. zabrana panic-a, ASSETS.md); prenesi/dodaj testove
   - `cargo check -p <dst>-<crate>` mora proći
   - završi izveštajem: šta je preneseno, šta nije, razlike u API-ju
3. Upis u `transfers`; IPC metoda `port`.

## Details
Za Codex se snimak navodi u promptu (vidi nalaz iz Codex adaptera o čitanju van workspace-a).

## Out of scope
`sync`, UI.

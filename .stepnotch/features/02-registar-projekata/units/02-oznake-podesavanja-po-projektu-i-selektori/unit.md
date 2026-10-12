---
schema_version: 1
id: ff5ac0ea-31f5-44df-a966-5379782f7380
slug: oznake-podesavanja-po-projektu-i-selektori
title: 'Oznake, podešavanja po projektu i selektori'
order: 2
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - '`ork projects set photocraft --tag raster` trajno čuva oznaku u config.toml'
  - >-
    `ork projects set vectorcraft --permissions dangerous` postavlja
    „Dangerously skip permissions“ kao podrazumevani režim tog projekta
  - >-
    `resolve_projects` radi za `--all`, `--tag` (više puta = ILI) i `-p a,b`;
    nepoznato ime daje grešku sa najsličnijim predlogom
  - >-
    Za Cargo workspace bez podešene provere podrazumevana komanda je `cargo
    check --workspace`
priority: normal
tags:
  - faza-1
  - registar
  - dozvole
estimate: null
depends_on: []
checks: []
---

## Context
Korisnik bira na koje projekte ide prompt i koja su podrazumevana podešavanja svakog projekta (agent, režim dozvola uključujući „Dangerously skip permissions“, komanda za proveru).

## What to do
1. `ork projects set <ime> [--tag x]... [--untag x]... [--agent claude|codex] [--permissions read|standard|auto|dangerous] [--check "<komanda>"] [--allow-tool "<pravilo>"]...` → `[projects.<ime>]` u config.toml.
2. `orkestar-core::selectors::resolve_projects(&Selector)`; predlog najsličnijeg imena (Levenshtein, mala sopstvena funkcija ili `strsim`).
3. Zajednička clap struktura `ProjectSelectorArgs` (`--all`, `--tag <t>...`, `-p/--projects <a,b>`) koju koriste sve komande.
4. `project_settings(name)` spaja globalne vrednosti sa onima po projektu.
5. `ork projects show <ime>` ispisuje efektivna podešavanja.

## Details
Validacija režima koristi `PermissionMode` iz `orkestar-proto`.

## Out of scope
Pokretanje zadataka; UI.

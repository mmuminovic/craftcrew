---
schema_version: 1
id: c631e940-521f-4a54-a027-609242fa8e62
slug: oznake-podesavanja-po-projektu-i-selektori
title: 'Oznake, podešavanja po projektu i selektori'
order: 2
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - '`ork projects set photocraft --tag raster` trajno čuva oznaku'
  - >-
    `ork projects set vectorcraft --permissions dangerous` postavlja
    podrazumevani režim „Dangerously skip permissions“ za taj projekat
  - >-
    `resolveProjects` radi za `--all`, `--tag` (više puta = ILI) i `-p a,b`;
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
1. `ork projects set <ime> [--tag x]... [--untag x]... [--agent claude|codex] [--permissions read|standard|auto|dangerous] [--check "<komanda>"] [--allow-tool "<pravilo>"]...` → upis u `config.projects[ime]`.
2. `src/core/selectors.ts` → `resolveProjects({ all?, tags?, names? })` vraća listu projekata iz registra; greške na srpskom; predlog najsličnijeg imena (Levenshtein).
3. Zajednička commander pomoćna funkcija `addProjectSelectorOptions(cmd)` (`--all`, `--tag <t...>`, `-p, --projects <a,b>`).
4. `projectSettings(name)` spaja podrazumevane vrednosti iz config-a sa onima po projektu; podrazumevana provera za Cargo workspace je `cargo check --workspace`.

## Details
- Validacija režima dozvola koristi isti zod enum iz `src/agents/permissions.ts`.
- `ork projects show <ime>` ispisuje sva efektivna podešavanja.

## Out of scope
Pokretanje zadataka; UI za podešavanja.

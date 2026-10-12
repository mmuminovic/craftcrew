---
schema_version: 1
id: 15eebbdb-e502-44c7-a8eb-8aefe063d09a
slug: komanda-ork-run-broadcast-sabloni-claude-codex-oba
title: 'Komanda ork run (broadcast, šabloni, Claude/Codex/oba)'
order: 2
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    E2E sa `fake-agent` na 3 privremena repoa: `ork run --all --agent both "…"`
    pravi 6 zadataka u 6 worktree-ova i ispisuje završnu tabelu
  - >-
    `ork run --dangerously-skip-permissions …` daje zadatke u dangerous režimu
    (argv u `FAKE_ARGS_OUT` sadrži dangerous flag) i ispisuje crveni banner
  - >-
    Šabloni `{{project.name}}`, `{{project.path}}`, `{{project.crates}}`,
    `{{project.tags}}`, `{{project.branch}}` rade; nepoznata promenljiva je
    greška pre pokretanja
  - Ctrl+C otkazuje sve zadatke serije (drugi Ctrl+C gasi odmah)
priority: high
tags:
  - faza-1
  - cli
  - dozvole
estimate: null
depends_on: []
checks: []
---

## Context
Glavna komanda: jedan prompt u više projekata odjednom.

## What to do
`ork run "<prompt>" [ProjectSelectorArgs] [--agent claude|codex|both] [PermissionArgs] [--max-turns n] [--model m] [--in-place] [--no-check] [-f prompt.md]` (prompt i sa stdin-a).
1. Svaki (projekat × agent) = jedan zadatak u istoj seriji (`batch_id`); `both` → dva zadatka, dva worktree-a.
2. Šabloni: mala sopstvena zamena `{{…}}` (bez template crate-a).
3. Uživo izlaz: obojeni prefiks `[projekat·agent]` (`anstream`/`anstyle`), tekst agenta, kratke linije alata (`→ Bash cargo check`), izmene fajlova; na kraju tabela: projekat, agent, režim, stanje, fajlovi (+/−), provera, trajanje.
4. `danger_banner` pre starta ako ima dangerous zadataka.
5. Ctrl+C preko `ctrlc` crate-a.

## Details
Za Claude model ide `--model`, za Codex `-m`; ako korisnik ne zada, koriste se podrazumevani modeli CLI-ja.

## Out of scope
`--detach` (Faza 2, zahteva daemon).

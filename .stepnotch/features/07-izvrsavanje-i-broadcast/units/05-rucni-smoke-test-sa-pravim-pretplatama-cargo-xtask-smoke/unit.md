---
schema_version: 1
id: 9bf70e35-cca8-4fe0-b96a-58ffa0e2c94c
slug: rucni-smoke-test-sa-pravim-pretplatama-cargo-xtask-smoke
title: Ručni smoke test sa pravim pretplatama (cargo xtask smoke)
order: 5
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    `cargo xtask smoke` prolazi: read-only pitanje za lightcraft i vectorcraft
    sa oba agenta, pa standard i dangerous izmena u privremenom repou za oba
    agenta
  - >-
    Posle testa ciljni projekti su čisti (`git status` prazan, nema zaostalih
    `ork/*` grana ni worktree-ova)
  - 'Rezultati (verzije, datum, šta je prošlo) su zapisani u `docs/SMOKE.md`'
priority: low
tags:
  - faza-1
  - pretplata
estimate: null
depends_on: []
checks: []
---

## Context
Jedini test koji koristi prave CLI-jeve i pretplatu (troši malo). Potvrđuje da ceo lanac radi sa stvarnim Claude Code 2.1.x i Codex 0.162.x.

## What to do
`cargo xtask smoke`:
1. `ork doctor` — oba agenta moraju biti na pretplati.
2. `ork run -p lightcraft,vectorcraft --agent both --read-only "U jednoj rečenici: šta radi crates/color?"` → 4 zadatka sa završnim tekstom; zatim `ork discard` za sve.
3. Privremeni repo (`ORKESTAR_HOME` i `project_roots` usmereni na temp): `ork run --agent both "Napravi fajl HELLO.md sa tekstom zdravo"` u standard režimu, pa isto sa `--dangerously-skip-permissions`; proveri diff i audit zapise; odbaci.
4. Ispiši rezime.

## Details
Pokreće se ručno, nikad iz `cargo xtask ci`.

## Out of scope
Automatski CI.

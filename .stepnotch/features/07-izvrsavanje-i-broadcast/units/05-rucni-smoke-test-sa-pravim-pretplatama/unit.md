---
schema_version: 1
id: 0ebfe37f-c615-4540-a3a9-e278b4619599
slug: rucni-smoke-test-sa-pravim-pretplatama
title: Ručni smoke test sa pravim pretplatama
order: 5
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    `scripts/smoke.sh` prolazi: read-only pitanje za lightcraft i vectorcraft sa
    oba agenta, pa standard i dangerous izmena u privremenom repou za oba agenta
  - >-
    Posle testa ciljni projekti su čisti (`git status` prazan, nema zaostalih
    `ork/*` grana)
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
`scripts/smoke.sh`:
1. `ork doctor` — oba agenta moraju biti na pretplati.
2. `ork run -p lightcraft,vectorcraft --agent both --read-only "U jednoj rečenici: šta radi crates/color?"` → 4 zadatka, završni tekstovi postoje; zatim `ork discard` za sve.
3. Privremeni repo (`ORKESTAR_HOME` i `projectRoots` usmereni na temp): `ork run --agent both "Napravi fajl HELLO.md sa tekstom zdravo"` u standard režimu, pa isto sa `--dangerously-skip-permissions`; proveri diff i audit zapise; odbaci.
4. Ispiši rezime.

## Details
Skripta se pokreće ručno, nikad iz `npm test`.

## Out of scope
Automatski CI.

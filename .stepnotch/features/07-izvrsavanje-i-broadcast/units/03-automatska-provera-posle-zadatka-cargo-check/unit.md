---
schema_version: 1
id: 728050d3-8b44-43c8-b955-b705a13dae45
slug: automatska-provera-posle-zadatka-cargo-check
title: Automatska provera posle zadatka (cargo check)
order: 3
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    Posle uspešnog zadatka pokreće se `checkCommand` projekta u worktree-u;
    status `pass`/`fail`/`timeout`/`skipped` i poslednjih 200 linija loga se
    čuvaju
  - Poštuju se `checkTimeoutMin` i `concurrency.checks`
  - >-
    `--fix-on-fail` nastavlja istu sesiju agenta jednom sa porukom „Provera
    pada: <rep loga>. Popravi.“ pa ponovo proverava
  - '`--no-check` preskače proveru'
priority: normal
tags:
  - faza-1
  - cli
  - rust
estimate: null
depends_on: []
checks: []
---

## Context
Agent kaže „gotovo“, ali Rust kod mora da se kompajlira. Provera daje pouzdan signal pre spajanja.

## What to do
1. `src/core/checks.ts` → `runCheck(task)`: komanda iz `projectSettings` (podrazumevano `cargo check --workspace`), cwd = worktree, okruženje sa `RUSTC_WRAPPER` po uslovu, timeout, rep loga.
2. Integracija u runner (stanje `checking`).
3. `--fix-on-fail` (najviše 1 pokušaj, podesivo).

## Details
Komanda se izvršava preko `sh -c` jer je korisnička; to je jedini dozvoljeni shell poziv.

## Out of scope
UI prikaz loga.

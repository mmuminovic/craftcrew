---
schema_version: 1
id: 2f4b6bc3-c426-4625-82c8-f607d84b1a69
slug: automatska-provera-posle-zadatka-cargo-check
title: Automatska provera posle zadatka (cargo check)
order: 3
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    Posle uspešnog zadatka pokreće se `check_command` projekta u worktree-u;
    status pass/fail/timeout/skipped i poslednjih 200 linija loga se čuvaju
  - Poštuju se `check_timeout_min` i `concurrency.checks`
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
1. `orkestar-core::checks::run_check(&task)`: komanda iz `project_settings` (podrazumevano `cargo check --workspace`), cwd = worktree, okruženje sa `RUSTC_WRAPPER` po uslovu, timeout (gašenje grupe procesa), rep loga.
2. Integracija u runner (stanje `Checking`).
3. `--fix-on-fail` (najviše 1 pokušaj, podesivo).

## Details
Komanda je korisnička, pa se izvršava preko `sh -c` — to je jedini dozvoljeni shell poziv.

## Out of scope
Prikaz loga u aplikaciji.

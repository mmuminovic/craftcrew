---
schema_version: 1
id: f9381cb8-6bf0-4bf5-9b0b-6a0e264552bf
slug: izbor-rezima-prioriteti-cli-opcije-i-audit
title: 'Izbor režima: prioriteti, CLI opcije i audit'
order: 2
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    Prioritet: eksplicitni izbor > korak recepta > podrazumevani za projekat >
    globalni podrazumevani — pokriveno testovima
  - >-
    `--dangerously-skip-permissions` i `--yolo` su prečice za `--permissions
    dangerous`; kontradiktorni flagovi daju grešku
  - >-
    Svako pokretanje u dangerous režimu upisuje red u `audit` (akcija
    `dangerous_run`, zadatak, agent, projekat, izvor izbora)
  - '`ork audit [--dangerous]` prikazuje te zapise'
priority: high
tags:
  - faza-1
  - dozvole
estimate: null
depends_on: []
checks: []
---

## Context
Korisnik mora moći da izabere „Dangerously skip permissions“ gde god bira režim: za jedan zadatak, kao podrazumevani za projekat (`ork projects set <p> --permissions dangerous`) ili globalno (`ork config set defaultPermission dangerous`).

## What to do
1. `src/core/permissions.ts` → `resolvePermission({ explicit?, recipeStep?, project?, global })` → `{ mode, source }`.
2. `addPermissionOptions(cmd)` za commander: `--permissions <režim>`, `--read-only` (= read), `--dangerously-skip-permissions`, `--yolo` (alijas); validacija konflikata.
3. `recordDangerousRun(task)` → upis u `audit`.
4. `dangerBanner(tasks)` → crvena linija za CLI: „⚠ Dangerously skip permissions: agent izvršava komande bez pitanja (N zadataka)“; jača poruka ako je zadatak i `--in-place` („radi direktno u projektu, bez worktree-a“).
5. `ork audit [--dangerous] [--limit n]`.

## Details
CLI nikad ne traži potvrdu za dangerous — korisnik je eksplicitno upisao flag. `config.confirmDangerous` važi samo za UI.

## Out of scope
Povezivanje u `ork run` (radi task „Komanda ork run“).

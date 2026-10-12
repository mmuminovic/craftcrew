---
schema_version: 1
id: 8e1bb3b2-29de-4170-8b6e-a672499167ff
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
    `--dangerously-skip-permissions` i alijas `--yolo` znače `--permissions
    dangerous`; kontradiktorni flagovi daju grešku (clap `conflicts_with`)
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
Korisnik mora moći da izabere „Dangerously skip permissions“ gde god bira režim: za jedan zadatak, kao podrazumevani za projekat (`ork projects set <p> --permissions dangerous`) ili globalno (`ork config set default_permission dangerous`).

## What to do
1. `orkestar-core::permissions::resolve_permission(ResolveInput { explicit, recipe_step, project, global }) -> (PermissionMode, PermissionSource)`.
2. Clap struktura `PermissionArgs` (`#[command(flatten)]`): `--permissions <režim>`, `--read-only`, `--dangerously-skip-permissions` (`visible_alias = "yolo"`).
3. `record_dangerous_run(&task)` → upis u `audit`.
4. `danger_banner(&tasks) -> Option<String>`: crvena linija „⚠ Dangerously skip permissions: agent izvršava komande bez pitanja (N zadataka)“; jača poruka ako je zadatak i `--in-place` („radi direktno u projektu, bez worktree-a“).
5. `ork audit [--dangerous] [--limit n]`.

## Details
CLI nikad ne traži potvrdu za dangerous — korisnik je eksplicitno upisao flag. `confirm_dangerous` važi samo za desktop aplikaciju.

## Out of scope
Povezivanje u `ork run` (radi task „Komanda ork run“).

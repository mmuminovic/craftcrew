---
schema_version: 1
id: d5a72852-57b3-4ae5-a1bb-3422abbb9f7d
slug: izbor-rezima-prioriteti-cli-opcije-i-audit
title: 'Izbor režima: prioriteti, CLI opcije i audit'
order: 3
status: done
current_iteration: 1
unit_base: 90c9d0c3205b64cf76d4c009473f3bae5e16a4b2
git_base: 90c9d0c3205b64cf76d4c009473f3bae5e16a4b2
acceptance:
  - >-
    Prioritet: eksplicitni izbor > korak recepta > podrazumevani za aplikaciju >
    globalni — pokriveno testovima
  - >-
    `--dangerously-skip-permissions` i alijas `--yolo` znače `--permissions
    dangerous`; kontradiktorni flagovi daju grešku (clap `conflicts_with`)
  - >-
    Svako pokretanje u dangerous režimu upisuje red u `audit` (akcija
    `dangerous_run`, zadatak, agent, aplikacije, izvor izbora)
  - >-
    `ork audit [--dangerous]` prikazuje zapise; `ork config set
    default_permission dangerous` i `ork config set
    apps.vectorcraft.default_permission dangerous` rade
priority: high
tags:
  - faza-2
  - dozvole
estimate: null
depends_on: []
checks: []
---

## Context
Korisnik mora moći da izabere „Dangerously skip permissions“ gde god bira režim: za jedan zadatak, kao podrazumevani za aplikaciju ili globalno.

## What to do
1. `orkestar-core::permissions::resolve_permission(...) -> (PermissionMode, PermissionSource)`.
2. Clap struktura `PermissionArgs` (`#[command(flatten)]`): `--permissions <režim>`, `--read-only`, `--dangerously-skip-permissions` (`visible_alias = "yolo"`).
3. `record_dangerous_run(&task)`; `danger_banner(&tasks)` → crvena linija „⚠ Dangerously skip permissions: agent radi u aplikacijama bez ikakvog pitanja (N zadataka)“.
4. `ork audit [--dangerous] [--limit n]`.

## Details
CLI ne traži potvrdu za dangerous — korisnik je eksplicitno upisao flag. `confirm_dangerous` važi samo za desktop aplikaciju.

## Out of scope
Povezivanje u `ork run`.

---
schema_version: 1
id: b6d2fca9-fba1-487b-b415-6035eaec4d89
slug: podesavanja
title: Podešavanja
order: 6
status: done
current_iteration: 1
unit_base: 87c04f8813544437af34ed9b599665f2c0b6c22b
git_base: 87c04f8813544437af34ed9b599665f2c0b6c22b
acceptance:
  - >-
    Globalno: agent, način rada, režim (može biti „Dangerously skip
    permissions“), `confirm_dangerous`, paralelizam, rok za odobrenja, interval
    provere izdanja
  - >-
    Po aplikaciji: port, novi token (PhotoCraft), automation roots,
    podrazumevani režim, kanal uvek uključen (ako je podržano)
  - >-
    Panel pretplata (iz `doctor`): Claude (claude.ai), Codex (ChatGPT), verzije,
    limit po agentu, uz napomenu „Orkestar ne koristi API ključeve“; izmene se
    čuvaju u config.toml
priority: normal
tags:
  - faza-3
  - ui
  - dozvole
estimate: null
depends_on: []
checks: []
---

## Context
Sva podešavanja iz `config.toml` dostupna u aplikaciji.

## What to do
Ekran „Podešavanja“ sa sekcijama iz kriterijuma; čuvanje preko `config.set`.

## Details
Koristi `PermissionSelect`.

## Out of scope
Recepti.

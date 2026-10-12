---
schema_version: 1
id: 2c5cc43e-f23b-49fe-b488-660c982b1ab9
slug: podesavanja-dozvole-limiti-i-status-pretplata
title: 'Podešavanja: dozvole, limiti i status pretplata'
order: 5
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    Globalni podrazumevani režim može biti „Dangerously skip permissions“; nova
    pokretanja ga tada koriste ako se ne izabere drugi
  - >-
    Tabela po projektu: oznake, podrazumevani agent, podrazumevani režim (uklj.
    dangerous), komanda provere, dodatni dozvoljeni alati
  - >-
    Panel pretplata prikazuje Claude (claude.ai) i Codex (ChatGPT) status,
    verzije i trenutni limit po agentu, uz napomenu „Orkestar ne koristi API
    ključeve“
  - Izmene se trajno čuvaju u config.toml (preko daemona)
priority: normal
tags:
  - faza-2
  - ui
  - dozvole
estimate: null
depends_on: []
checks: []
---

## Context
Sva podešavanja iz `config.toml` dostupna u aplikaciji.

## What to do
1. Ekran „Podešavanja“: globalno (agent, režim, `confirm_dangerous`, paralelizam, max poteza, prag diska, gc, sccache, lista standardnih alata); po projektu (tabela).
2. Panel „Pretplate“ iz `doctor` metode daemona.

## Details
Koristi `PermissionSelect` iz prompt bara.

## Out of scope
MCP podešavanja (Faza 3).

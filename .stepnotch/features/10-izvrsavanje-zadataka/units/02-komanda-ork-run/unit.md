---
schema_version: 1
id: da6b43bf-11ab-40d5-8a9e-9438ce5bf20b
slug: komanda-ork-run
title: Komanda ork run
order: 2
status: done
current_iteration: 1
unit_base: 45dbf30935cb657df3c5f2d6aca969c4921b2e76
git_base: 45dbf30935cb657df3c5f2d6aca969c4921b2e76
acceptance:
  - >-
    `ork run "<prompt>" --apps vectorcraft,photocraft --mode per_app` pravi 2
    zadatka koji rade istovremeno; `--mode single` pravi 1 zadatak sa obe
    aplikacije (e2e sa lažnim agentom i lažnim aplikacijama)
  - >-
    `ork run --dangerously-skip-permissions …` daje zadatke u dangerous režimu
    (argv lažnog agenta sadrži dangerous flag, a hub sve propušta) i ispisuje
    crveni banner
  - >-
    Uživo izlaz sa prefiksom `[aplikacija·agent]`, linijama alata (`→
    vectorcraft engine.execute shape.rectangle`) i pitanjima za odobrenje; na
    kraju tabela: aplikacija, agent, režim, stanje, broj snimaka, fajlovi,
    trajanje
  - >-
    `--agent both` vraća jasnu poruku da „Oba“ dolazi sa headless sesijama (Faza
    4); Ctrl+C otkazuje seriju
priority: high
tags:
  - faza-2
  - izvrsavanje
  - dozvole
estimate: null
depends_on: []
checks: []
---

## Context
Glavna komanda: jedan prompt u više aplikacija odjednom.

## What to do
`ork run "<prompt>" [--apps a,b | --all] [--mode per_app|single] [--agent claude|codex] [PermissionArgs] [--max-turns n] [--model m] [--detach] [-f prompt.md]` (prompt i sa stdin-a).
1. `--all` = sve instalirane aplikacije; neinstalirana aplikacija → greška sa predlogom `ork install <app>`.
2. Prikaz iz push događaja daemon-a; boje preko `anstream`/`anstyle`; Ctrl+C preko `ctrlc`.
3. `--detach` vraća ID serije odmah.

## Details
Za Claude model ide `--model`, za Codex `-m`.

## Out of scope
Desktop aplikacija.

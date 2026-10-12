---
schema_version: 1
id: 2e1874e7-b609-48df-9bb7-593325040329
slug: prompt-bar-broadcast-sa-izborom-agenta-i-dozvola
title: 'Prompt bar: broadcast sa izborom agenta i dozvola'
order: 3
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    Izbor režima nudi „Samo čitanje“, „Standardno“, „Automatski“ i „Dangerously
    skip permissions“; podrazumevani je `config.defaultPermission`
  - >-
    Izbor „Dangerously skip permissions“ pravi zadatke sa `permission:
    "dangerous"` (proveri preko API-ja i argv-a lažnog binara)
  - >-
    Dok je dangerous izabran, traka je crveno uokvirena; ako je
    `confirmDangerous` uključen, pojavljuje se potvrda sa opcijom „Ne pitaj
    ponovo“ (isključuje `confirmDangerous`)
  - Cmd+Enter šalje; prazan prompt ili nijedan projekat → poruka o grešci
priority: high
tags:
  - faza-2
  - ui
  - dozvole
estimate: null
depends_on: []
checks: []
---

## Context
Jedno polje za prompt koje ide u sve izabrane projekte, sa izborom agenta i režima dozvola. Korisnik eksplicitno želi da ovde može da izabere „Dangerously skip permissions“.

## What to do
1. Komponenta `PromptBar`: textarea; izbor projekata (čipovi, „Svi“, po oznaci); agent: Claude | Codex | Oba; režim dozvola (zajednička komponenta `PermissionSelect`, ponovo se koristi u Prenosu i Receptima); max poteza; model (opciono); in-place prekidač.
2. Tooltip za dangerous: „Claude: `--dangerously-skip-permissions`, Codex: `--dangerously-bypass-approvals-and-sandbox` — agent izvršava sve komande bez pitanja.“
3. Predlozi šablonskih promenljivih (`{{project.name}}` …).
4. Slanje → `POST /api/run` → poruka sa ID-jem serije, isticanje novih zadataka.

## Details
`PermissionSelect` izvezi iz `web/src/components/` za ponovnu upotrebu.

## Out of scope
Globalna podešavanja.

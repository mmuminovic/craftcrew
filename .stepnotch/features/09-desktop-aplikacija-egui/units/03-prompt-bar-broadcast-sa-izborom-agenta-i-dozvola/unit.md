---
schema_version: 1
id: 2263a074-7569-4cd5-8c7f-52deb3ccb69c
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
    skip permissions“; podrazumevani je `default_permission` iz config-a
  - >-
    Izbor „Dangerously skip permissions“ pravi zadatke sa `permission =
    dangerous` (proveri u daemonu i u `FAKE_ARGS_OUT`)
  - >-
    Dok je dangerous izabran, prompt bar je crveno uokviren; ako je
    `confirm_dangerous` uključen, pojavljuje se potvrda (`egui::Modal`) sa
    opcijom „Ne pitaj ponovo“ koja ga isključuje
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
1. Kontrola `PromptBar`: višelinijsko polje; izbor projekata (čipovi, „Svi“, po oznaci); agent: Claude | Codex | Oba; režim (zajednička kontrola `PermissionSelect`, koristi se i u Prenosu i Receptima); max poteza; model (opciono); in-place prekidač.
2. Tooltip za dangerous: „Claude: `--dangerously-skip-permissions`, Codex: `--dangerously-bypass-approvals-and-sandbox` — agent izvršava sve komande bez pitanja.“
3. Predlozi šablonskih promenljivih (`{{project.name}}` …).
4. Slanje → `run` preko IPC-a → obaveštenje sa ID-jem serije, isticanje novih zadataka.

## Details
`PermissionSelect` koristi `PermissionMode::label_sr()` iz proto.

## Out of scope
Globalna podešavanja.

---
schema_version: 1
id: 92826cf6-fb87-4608-b100-02da218b56f9
slug: format-recepta-toml-i-validacija
title: Format recepta (TOML) i validacija
order: 1
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    Serde strukture recepta + validacija; greške sadrže red i kolonu u TOML
    fajlu
  - Ciklus u `needs` i referenca na nepostojeći korak u šablonu su greške
  - Korak može imati `permission = "dangerous"`
  - >-
    Generisan je `recipes/schema.json` (preko `schemars`) i ugrađeni recepti ga
    navode sa `#:schema ./schema.json` radi dopunjavanja u editoru
priority: normal
tags:
  - faza-4
  - recepti
estimate: null
depends_on: []
checks: []
---

## Context
Recepti su „kombinacije“: više koraka, više agenata, više projekata.

## What to do
1. `crates/recipes` (`orkestar-recipes`).
2. Šema:
   - `name`, `description`, `permission` (za sve korake, opciono), `[vars.<ime>]` sa `default`/`description`
   - `[[steps]]`: `id`, `kind = "agent" | "run" | "app"`, `agent`, `project`, `foreach` (selektor ili lista), `worktree = "new" | "<step_id>"`, `permission`, `read = [projekti]`, `prompt`, `run`, `needs = [ids]` (podrazumevano prethodni korak), `output = "text" | "json"`, `schema` (JSON šema kao inline tabela), `on_fail = "stop" | "continue"`, `app`, `method`, `params`
3. Šablonske promenljive: `{{vars.x}}`, `{{steps.<id>.output}}`, `{{steps.<id>.json.<polje>}}`, `{{steps.<id>.diff}}`, `{{project.*}}`, `{{registry.shared_crates}}`, `{{prompts.port}}`.

## Details
`kind = "app"` poziva metodu kontrolnog protokola instalirane aplikacije (Faza 3) (izvršavanje u tasku za pipeline).

## Out of scope
Izvršavanje.

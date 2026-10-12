---
schema_version: 1
id: bc24d9b0-8f4f-42c7-b2a6-9b69f27b61a3
slug: format-recepta-toml-i-validacija
title: Format recepta (TOML) i validacija
order: 1
status: done
current_iteration: 1
unit_base: c10de4b8e12067dce7affe2229e4deed19ac9f78
git_base: c10de4b8e12067dce7affe2229e4deed19ac9f78
acceptance:
  - Serde strukture + validacija; greške sadrže red i kolonu u TOML fajlu
  - >-
    Ciklus u `needs` i referenca na nepostojeći korak su greške; neinstalirana
    aplikacija je upozorenje (korak se preskače uz poruku)
  - >-
    Korak može imati `permission = "dangerous"`; generisan je
    `recipes/schema.json` (`schemars`) za dopunjavanje u editoru
priority: normal
tags:
  - faza-4
  - recepti
estimate: null
depends_on: []
checks: []
---

## Context
Recepti su „kombinacije“ kroz više aplikacija.

## What to do
1. `crates/recipes` (`orkestar-recipes`).
2. Šema: `name`, `description`, `permission`, `[vars.<ime>]`; `[[steps]]`: `id`, `kind = "agent" | "app" | "transfer"`, `apps`, `mode`, `agent`, `prompt`, `app`, `command`, `params`, `from`, `to`, `format`, `as`, `foreach` (lista aplikacija), `permission`, `needs`, `on_fail`.
3. Šablonske promenljive: `{{vars.x}}`, `{{steps.<id>.output}}`, `{{steps.<id>.files}}`, `{{app}}` (u `foreach`).

## Details
Greške validacije na srpskom, npr. „Korak `retus` zavisi od nepostojećeg koraka `razvij`“. `foreach` sa praznom listom (nijedna instalirana aplikacija) je upozorenje, ne greška.

## Out of scope
Izvršavanje.

---
schema_version: 1
id: 06fe48f4-8971-4e50-99af-a97df70926be
slug: recept-isti-prompt-u-svim-aplikacijama
title: 'Recept: isti prompt u svim aplikacijama'
order: 1
status: done
current_iteration: 1
unit_base: f7c97b7173650f80533160dbbf175150a8292098
git_base: f7c97b7173650f80533160dbbf175150a8292098
acceptance:
  - >-
    `recipes/isti-prompt-svuda.toml`: `foreach` preko instaliranih aplikacija,
    agent po aplikaciji, zajednički rezime sa snimkom iz svake
  - '`--dry-run` je ispravan; e2e sa lažnim agentom i lažnim aplikacijama prolazi'
priority: normal
tags:
  - faza-4
  - recepti
estimate: null
depends_on: []
checks: []
---

## Context
Najčešći slučaj: „uradi X u svim aplikacijama“.

## What to do
1. Recept: jedan `agent` korak sa `foreach = "{{installed_apps}}"` i `mode = "per_app"`, prompt iz `vars.prompt`.
2. Završni korak pravi rezime iz izlaza i snimaka svih grana.

## Details
Rezime je markdown fajl u folderu prvog zadatka serije (`rezime.md`) sa tabelom: aplikacija, stanje, broj snimaka, putanja poslednjeg snimka, završni tekst agenta.

## Out of scope
Prenos fajlova između aplikacija (drugi recepti).

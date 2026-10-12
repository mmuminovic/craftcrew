---
schema_version: 1
id: c504e909-9c8a-4455-845a-76f457b4b00d
slug: format-recepta-yaml-i-validacija
title: Format recepta (YAML) i validacija
order: 1
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - Zod šema + generisani `recipes/schema.json` (za autocompletion u editoru)
  - Greške sadrže broj linije u YAML-u
  - Ciklus u `needs` i referenca na nepostojeći korak u šablonu su greške
  - 'Korak može imati `permission: dangerous`'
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
1. Zavisnost `yaml` (+ `zod-to-json-schema` ili ekvivalent).
2. Šema: `name`, `description`, `vars: { ime: { default?, description? } }`, `permission?` (za sve korake), `steps: [{ id, kind?: "agent" | "run" | "app", agent?, project?, foreach?: selektor ili lista, worktree?: "new" | "<stepId>", permission?, read?: [projekti], prompt?, run?, needs?: [ids] (podrazumevano prethodni korak), output?: "text" | "json", schema?, on_fail?: "stop" | "continue", app?, tool?, args? }]`.
3. Šablonske promenljive: `{{vars.x}}`, `{{steps.<id>.output}}`, `{{steps.<id>.json.<polje>}}`, `{{steps.<id>.diff}}`, `{{project.*}}`, `{{registry.sharedCrates}}`.

## Details
`kind: "app"` koristi proksi iz Faze 3 (izvršavanje u tasku za pipeline).

## Out of scope
Izvršavanje.

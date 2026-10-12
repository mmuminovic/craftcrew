---
schema_version: 1
id: 0dfd8838-1a6a-4a1a-8717-59a7c212ba55
slug: recept-pipeline-kroz-aplikacije
title: 'Recept: pipeline kroz aplikacije'
order: 5
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - '`kind = "app"` korak poziva alat aplikacije preko proksija iz Faze 3'
  - >-
    `recipes/pipeline-raw-do-pdf.toml`: LightCraft (otvori RAW → develop →
    export JPG) → DesignCraft (novi dokument → postavi sliku → export PDF), sa
    tačnim imenima alata iz `docs/APLIKACIJE-MCP.md`
  - >-
    Sa lažnim MCP serverom aplikacije pipeline prolazi; ručni test sa pravim
    aplikacijama zapisan u `docs/SMOKE.md`
priority: normal
tags:
  - faza-4
  - recepti
  - mcp
estimate: null
depends_on: []
checks: []
---

## Context
Kombinacije nad sadržajem, ne samo nad kodom. PhotoCraft još nema MCP, pa je u prvoj verziji preskočen.

## What to do
1. Izvršavanje `kind = "app"` u `RecipeRunner`-u.
2. Recept sa promenljivim ulaznim/izlaznim putanjama (`vars.raw`, `vars.out`); ako aplikacija nije pokrenuta, korak je prvo pokreće (`ork apps start`).

## Details
Imena alata i argumenti isključivo iz `docs/APLIKACIJE-MCP.md` (Faza 3).

## Out of scope
Dodavanje MCP-a u photocraft (to se radi kao `ork port` zadatak nad photocraft-om).

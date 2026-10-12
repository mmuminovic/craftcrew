---
schema_version: 1
id: 3189e4bf-b2a2-4ce6-a58e-ee276a28cb22
slug: recept-pipeline-kroz-aplikacije
title: 'Recept: pipeline kroz aplikacije'
order: 5
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - '`kind: "app"` korak poziva alat aplikacije preko proksija iz Faze 3'
  - >-
    `recipes/pipeline-raw-do-pdf.yaml`: LightCraft (otvori RAW → develop →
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
1. Izvršavanje `kind: "app"` u RecipeRunner-u.
2. Recept sa promenljivim ulaznim/izlaznim putanjama.

## Details
Ulazne i izlazne putanje su promenljive recepta (`vars.raw`, `vars.out`). Ako aplikacija nije pokrenuta, korak je prvo pokreće preko `ork apps start` (iz Faze 3).

## Out of scope
Dodavanje MCP-a u photocraft (to se radi kao `ork port` zadatak nad photocraft-om).

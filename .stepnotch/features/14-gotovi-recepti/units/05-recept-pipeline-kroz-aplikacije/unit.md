---
schema_version: 1
id: 0dfd8838-1a6a-4a1a-8717-59a7c212ba55
slug: recept-pipeline-kroz-aplikacije
title: 'Recept: pipeline kroz instalirane aplikacije'
order: 5
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - '`kind = "app"` korak poziva metodu instalirane aplikacije preko `ControlClient`-a; ako aplikacija ne radi sa kanalom, korak je pokreće (`ork apps start`)'
  - '`recipes/pipeline-raw-do-pdf.toml`: LightCraft (otvori RAW → develop → export JPG) → PhotoCraft (retuš → export) → DesignCraft (novi dokument → postavi sliku → export PDF), sa tačnim metodama iz `docs/APLIKACIJE.md`'
  - 'Sa lažnim kontrolnim serverom pipeline prolazi; ručni test sa instaliranim aplikacijama zapisan u `docs/SMOKE.md` (koraci za neinstalirane aplikacije se preskaču uz jasnu poruku)'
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
Kombinacije nad sadržajem, ne samo nad kodom — nad aplikacijama instaliranim iz DMG-a. Na ovoj mašini su trenutno instalirane VectorCraft i PhotoCraft; za pun pipeline korisnik instalira i LightCraft i DesignCraft (ili za njih bira `source = "repo"`).

## What to do
1. Izvršavanje `kind = "app"` (`app`, `method`, `params`) u `RecipeRunner`-u.
2. Recept sa promenljivim ulaznim/izlaznim putanjama (`vars.raw`, `vars.out`).

## Details
Metode i parametri isključivo iz `docs/APLIKACIJE.md` (Faza 3). Dugi koraci: koristi `"wait": false` + praćenje (`jobs.list`) gde protokol to traži, umesto da čekaš preko timeout-a.

## Out of scope
Instalacija aplikacija (korisnik ih instalira iz DMG-a).

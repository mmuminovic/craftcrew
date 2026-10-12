---
schema_version: 1
id: 315267d4-4e14-4446-b10f-d422754b5300
slug: odobravanje-alata-iz-aplikacije-claude
title: Odobravanje alata iz aplikacije (Claude)
order: 4
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    U standard režimu sa opcijom „Odobravam iz aplikacije“ Claude dobija
    `--permission-prompts host --permission-prompt-tool mcp__orkestar__approve`
    i `--mcp-config` sa Orkestar MCP-om
  - >-
    Alat `approve` čeka odluku korisnika iz aplikacije (Dozvoli / Odbij / Uvek
    za ovaj zadatak); posle isteka vremena odbija
  - >-
    Odgovor alata odgovara Claude ugovoru:
    `{"behavior":"allow","updatedInput":…}` ili
    `{"behavior":"deny","message":…}`
  - >-
    Za Codex aplikacija jasno kaže da ova opcija nije dostupna (Codex exec nema
    kanal za odobravanje)
priority: normal
tags:
  - faza-3
  - mcp
  - dozvole
  - ui
estimate: null
depends_on: []
checks: []
---

## Context
Srednji put između „Standardno“ (automatski odbija sve van liste) i „Dangerously skip permissions“ (sve dozvoljeno): korisnik odobrava pojedinačne alate iz aplikacije.

## What to do
1. Proveri u `claude --help` da instalirana verzija podržava `--permission-prompt-tool` i `--permission-prompts host`.
2. Opcija zadatka `approvals = none | app` (samo Claude, standard režim).
3. MCP alat `approve` + red čekanja odobrenja u daemonu + push događaji + kartice odobrenja u aplikaciji sa pregledom ulaza alata.

## Details
Ručni test sa pravim Claude-om zapiši u `docs/SMOKE.md`.

## Out of scope
Codex.

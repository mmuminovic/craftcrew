---
schema_version: 1
id: 0359c033-d987-43fa-8cdd-dd024d56ae0c
slug: odobravanje-alata-iz-kontrolne-table-claude
title: Odobravanje alata iz kontrolne table (Claude)
order: 4
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    U standard režimu sa opcijom „Odobravam iz table“ Claude dobija
    `--permission-prompts host --permission-prompt-tool mcp__orkestar__approve`
    i `--mcp-config` sa Orkestar MCP-om
  - >-
    Alat `approve` čeka odluku korisnika iz UI-ja (Dozvoli / Odbij / Uvek za
    ovaj zadatak); posle isteka vremena odbija
  - >-
    Odgovor alata odgovara Claude ugovoru:
    `{"behavior":"allow","updatedInput":…}` ili
    `{"behavior":"deny","message":…}`
  - >-
    Za Codex UI jasno kaže da ova opcija nije dostupna (Codex exec nema kanal za
    odobravanje)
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
Srednji put između „Standardno“ (automatski odbija sve van liste) i „Dangerously skip permissions“ (sve dozvoljeno): korisnik odobrava pojedinačne alate iz kontrolne table.

## What to do
1. Proveri u `claude --help` da instalirana verzija podržava `--permission-prompt-tool` i `--permission-prompts host`.
2. Opcija zadatka `approvals: "none" | "dashboard"` (samo za Claude, standard režim).
3. MCP alat `approve` + red čekanja odobrenja u serveru + WS događaji + UI kartice odobrenja sa pregledom ulaza alata.

## Details
Ručni test sa pravim Claude-om zapiši u `docs/SMOKE.md`.

## Out of scope
Codex.

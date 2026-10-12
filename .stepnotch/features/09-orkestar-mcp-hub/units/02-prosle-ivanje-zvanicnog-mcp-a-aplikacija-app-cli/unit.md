---
schema_version: 1
id: 864288d6-5166-4dd1-8154-7883add172bd
slug: prosle-ivanje-zvanicnog-mcp-a-aplikacija-app-cli
title: Prosleđivanje zvaničnog MCP-a aplikacija (<app>-cli)
order: 2
status: done
current_iteration: 1
unit_base: 00b46d22a520db2d7d4ddd760635f08f5854a07e
git_base: 00b46d22a520db2d7d4ddd760635f08f5854a07e
acceptance:
  - >-
    Ako je instaliran `<app>-cli` iste verzije kao aplikacija, hub pokreće
    `<app>-cli mcp --connect`/`--bridge` (po `docs/APLIKACIJE.md`, sa tokenom za
    PhotoCraft) i dodaje njegove alate kao `<app>__<alat>`
  - >-
    Alati se razvrstavaju za politiku dozvola (anotacije
    `readOnlyHint`/`destructiveHint` ako postoje, inače liste iz dokumenta) i
    spisak se čuva u `capabilities.tools_json`
  - >-
    Različita verzija CLI-ja i aplikacije → CLI se ne koristi, uz upozorenje i
    predlog `ork install-cli`
  - >-
    Testovi sa `fake-craft mcp`; ručno: alati pravog `vectorcraft-cli` 0.9.0 se
    pojavljuju u `tools/list`
priority: normal
tags:
  - faza-2
  - mcp
estimate: null
depends_on: []
checks: []
---

## Context
Zvanični MCP serveri imaju alate napravljene baš za agente (pregled dokumenta, snimci, komande). Dokumentacija kaže da CLI i aplikacija moraju biti iz istog izdanja.

## What to do
1. MCP klijent u `orkestar-mcp` (stdio ka child procesu, `initialize`, `tools/list`, `tools/call`, ponovno pokretanje posle pada).
2. Hub: spajanje alata, prosleđivanje poziva kroz politiku dozvola i beleženje.

## Details
Jedan child proces po aplikaciji, deljen među zadacima te aplikacije.

## Out of scope
UI.

---
schema_version: 1
id: 8a65c09d-a85c-4b35-aa5d-56868dcb52d1
slug: mogucnosti-po-verziji-engine-commands-i-sta-je-novo
title: Mogućnosti po verziji (engine.commands) i šta je novo
order: 4
status: done
current_iteration: 1
unit_base: 9484616ee6a618b31cf493c40f4aef3724c3bc1e
git_base: 9484616ee6a618b31cf493c40f4aef3724c3bc1e
acceptance:
  - >-
    Pri povezivanju (ili promeni verzije) daemon čita `engine.commands` i čuva
    ga u `capabilities` po (aplikacija, verzija)
  - >-
    `ork app <app> commands [--filter x] [--json]` prikazuje komande instalirane
    verzije; `ork app <app> diff <stara> <nova>` prikazuje nove i uklonjene
    komande
  - >-
    Svaka komanda je razvrstana kao čitanje / izmena / rizična (iz
    `docs/APLIKACIJE.md` + pravila po imenu); razvrstavanje je pokriveno
    testovima
  - 'Ručno: prikazane su komande pravog VectorCraft-a 0.9.0'
priority: normal
tags:
  - faza-1
  - aplikacije
estimate: null
depends_on: []
checks: []
---

## Context
Orkestar ne pamti unapred šta koja verzija ume. Spisak komandi iz same aplikacije znači da su nove funkcije iz novog izdanja odmah dostupne, bez ažuriranja Orkestra. Razvrstavanje kasnije koristi politika dozvola.

## What to do
1. `orkestar-craft::capabilities`: čitanje i keširanje; razvrstavanje (`Read`, `Modify`, `Risky`) — eksplicitne liste iz dokumenta imaju prednost, zatim pravila po imenu (npr. `*.inspect`, `*.list` → čitanje; `app.quit`, `file.close` bez čuvanja → rizično); nepoznato → `Modify`.
2. Daemon metode `app.commands`, `app.diff`; CLI.

## Details
Kad je instaliran `<app>-cli`, ovde se čuva i njegov spisak MCP alata (`tools_json`) — popunjava task o prosleđivanju zvaničnog MCP-a u Fazi 2.

## Out of scope
UI.

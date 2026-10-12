---
schema_version: 1
id: 8b21cc4a-b634-4dd0-ac39-4b9fc20f4b69
slug: proksi-alati-app-list-app-call-i-ekran-aplikacije
title: Proksi alati app_list / app_call i ekran Aplikacije
order: 2
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    Orkestar MCP alati `app_list` (aplikacije + njihovi alati) i `app_call(app,
    tool, args)` prosleđuju pozive; testirano lažnim MCP serverom
  - >-
    Ekran „Aplikacije“: status, start/stop, lista alata, forma za poziv alata sa
    JSON argumentima, prikaz rezultata (slike kao pregled)
  - >-
    Za photocraft, filmcraft i effectcraft kartica kaže „nema MCP“ i ima dugme
    koje popunjava port dijalog (vectorcraft:crates/mcp → taj projekat)
priority: normal
tags:
  - faza-3
  - mcp
  - ui
estimate: null
depends_on: []
checks: []
---

## Context
Agenti i korisnik mogu da upravljaju pokrenutim aplikacijama iz jednog mesta.

## What to do
1. MCP klijent ka aplikacijama (stdio/SSE/HTTP prema config-u), keš liste alata.
2. Proksi alati u Orkestar MCP-u + API rute + ekran.

## Details
Base64 slike iz rezultata prikaži kao `<img>`.

## Out of scope
Recepti nad aplikacijama (Faza 4).

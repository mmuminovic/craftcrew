---
schema_version: 1
id: 7be9ca12-3a91-4ad2-a28e-af3ad36a2acb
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
    tool, args)` prosleđuju pozive; testirano lažnim MCP serverom iz testkit-a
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
1. MCP klijent u `orkestar-mcp` ka aplikacijama (transport prema config-u), keš liste alata.
2. Proksi alati u Orkestar MCP-u + IPC metode + ekran.

## Details
Base64 slike iz rezultata prikaži preko `egui::Image` iz bajtova.

## Out of scope
Recepti nad aplikacijama (Faza 4).

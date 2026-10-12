---
schema_version: 1
id: 15292845-391d-4841-9f73-f7373554e9fd
slug: vite-react-skelet-i-veza-sa-api-jem
title: Vite + React skelet i veza sa API-jem
order: 1
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    `npm run build` gradi i `web/`; `ork serve --open` otvara aplikaciju sa
    indikatorom veze
  - >-
    Token se prenosi preko `?token=` pri otvaranju, čuva u sessionStorage i
    uklanja iz URL-a
  - '`npm run check` uključuje typecheck, lint i testove za `web/`'
priority: normal
tags:
  - faza-2
  - ui
estimate: null
depends_on: []
checks: []
---

## Context
Osnova za sve ekrane kontrolne table.

## What to do
1. Root `package.json` → `workspaces: ["web"]`; `web/` sa Vite + React + TS + Tailwind; dev proxy na server.
2. API klijent (token u zaglavlju), WS hook sa automatskim ponovnim povezivanjem, store (zustand) za projekte/zadatke/događaje.
3. Raspored: gornja traka (Orkestar, bedževi pretplata Claude/Codex, mesto za „Zaustavi sve“), bočni meni (Projekti, Zadaci, Prenos, Recepti, Aplikacije, Podešavanja), tamna tema.

## Details
`ork serve --open` otvara `http://127.0.0.1:<port>/?token=<token>`.

## Out of scope
Sadržaj ekrana (sledeći taskovi).

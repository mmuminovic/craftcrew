---
schema_version: 1
id: e9ab5f12-d31f-4656-802a-90b263000118
slug: cli-kao-klijent-servera
title: CLI kao klijent servera
order: 2
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    Kad server radi, `ork run/tasks/show/diff/merge/discard/continue/cancel` idu
    preko API-ja; kad ne radi, rade lokalno kao u Fazi 1
  - >-
    `ork run --detach` odmah vraća ID serije; `ork attach <serija|zadatak>`
    uživo prikazuje tok
  - Izlaz CLI-ja je isti u oba režima
priority: normal
tags:
  - faza-2
  - server
  - cli
estimate: null
depends_on: []
checks: []
---

## Context
Jedan red zadataka za sve: ako server radi, CLI ne pokreće sopstveni runner.

## What to do
1. `src/cli/client.ts`: otkrivanje servera (`server.json` + živ PID + `/api/health`).
2. Apstrakcija `Backend` (lokalni vs HTTP) za sve komande.
3. `--detach`, `ork attach`.

## Details
Ako `server.json` postoji a proces ne, obriši zastareli fajl.

## Out of scope
UI.

---
schema_version: 1
id: 919648f5-ff3a-48da-a937-304e47f74a10
slug: pregled-nastavak-i-otkazivanje-zadataka
title: 'Pregled, nastavak i otkazivanje zadataka'
order: 3
status: done
current_iteration: 1
unit_base: 88e848f1a2f04e497a2e9af4eb27bfcdcae7e2dc
git_base: 88e848f1a2f04e497a2e9af4eb27bfcdcae7e2dc
acceptance:
  - >-
    `ork tasks [--state …] [--app …]`, `ork show <id>` (prompt, aplikacije,
    agent, režim, stanje, završni tekst, snimci, fajlovi), `ork attach
    <id|serija>` (uživo) rade
  - >-
    `ork continue <id> "<prompt>"` nastavlja ISTU sesiju (Claude `--resume`,
    Codex `exec resume`) u istom folderu zadatka
  - >-
    `ork cancel <id>|--all` i `ork open <id>` (otvara folder zadatka u Finder-u)
    rade; ID se može skratiti na jedinstveni prefiks
priority: normal
tags:
  - faza-2
  - izvrsavanje
estimate: null
depends_on: []
checks: []
---

## Context
Posle prompta korisnik gleda šta je urađeno, nastavlja razgovor sa istim agentom ili prekida.

## What to do
Komande po kriterijumima, sve preko daemon-a.

## Details
`ork open` koristi sistemski `open <folder>`.

## Out of scope
Desktop aplikacija.

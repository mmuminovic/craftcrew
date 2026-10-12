---
schema_version: 1
id: 919648f5-ff3a-48da-a937-304e47f74a10
slug: pregled-nastavak-i-otkazivanje-zadataka
title: 'Pregled, nastavak i otkazivanje zadataka'
order: 3
status: pending
current_iteration: 0
unit_base: null
git_base: null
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

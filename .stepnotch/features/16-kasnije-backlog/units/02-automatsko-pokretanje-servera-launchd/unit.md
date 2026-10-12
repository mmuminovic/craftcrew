---
schema_version: 1
id: 69ef51ba-384d-4da8-94cd-94db0020a89b
slug: automatsko-pokretanje-servera-launchd
title: Automatsko pokretanje servera (launchd)
order: 2
status: backlog
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    `ork serve --install-launchd` pravi LaunchAgent koji pokreće server pri
    prijavi; `--uninstall-launchd` ga uklanja
priority: normal
tags:
  - kasnije
  - server
estimate: null
depends_on: []
checks: []
---

## Context
Server uvek dostupan bez ručnog pokretanja.

## What to do
1. `ork serve --install-launchd`: plist `com.orkestar.serve` u `~/Library/LaunchAgents/`, `launchctl bootstrap`; logovi u `~/.orkestar/logs/`.
2. `--uninstall-launchd`: `launchctl bootout` + brisanje plist-a.

## Details
Komanda zahteva da je `ork` globalno instaliran (`npm link`); putanje u plist-u su apsolutne (node + dist/cli/index.js).

## Out of scope
Pokretanje na drugim operativnim sistemima.

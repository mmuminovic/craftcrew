---
schema_version: 1
id: 4ae1c621-89cf-45dd-80ca-2a7fcc21b190
slug: automatsko-pokretanje-daemona-launchd
title: Automatsko pokretanje daemona (launchd)
order: 2
status: backlog
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    `ork daemon --install-launchd` pravi LaunchAgent koji pokreće daemon pri
    prijavi; `--uninstall-launchd` ga uklanja
priority: normal
tags:
  - kasnije
  - daemon
estimate: null
depends_on: []
checks: []
---

## Context
Daemon uvek dostupan bez ručnog pokretanja.

## What to do
1. `ork daemon --install-launchd`: plist `com.orkestar.daemon` u `~/Library/LaunchAgents/`, `launchctl bootstrap`; logovi u `~/.orkestar/logs/`.
2. `--uninstall-launchd`: `launchctl bootout` + brisanje plist-a.

## Details
Komanda zahteva globalno instaliran `ork` (`cargo install --path apps/ork`); putanje u plist-u su apsolutne.

## Out of scope
Drugi operativni sistemi.

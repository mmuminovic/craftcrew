---
schema_version: 1
id: b768b0d5-e935-46c9-893e-2b84f57e6fd0
slug: automatsko-pokretanje-daemon-a-launchd
title: Automatsko pokretanje daemon-a (launchd)
order: 2
status: backlog
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    `ork daemon --install-launchd` pravi LaunchAgent koji pokreće daemon pri
    prijavi i ponovo primenjuje „kanal uvek uključen“ za aplikacije;
    `--uninstall-launchd` ga uklanja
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
plist `com.orkestar.daemon` u `~/Library/LaunchAgents/`, `launchctl bootstrap`/`bootout`; logovi u `~/.orkestar/logs/`.

## Details
Putanje u plist-u su apsolutne.

## Out of scope
Drugi operativni sistemi.

---
schema_version: 1
id: 51fd925d-d868-4c61-af46-158762344959
slug: desktop-aplikacija-tauri-omotac
title: Desktop aplikacija (Tauri omotač)
order: 1
status: backlog
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    Tauri aplikacija pokreće `ork serve` i prikazuje kontrolnu tablu u nativnom
    prozoru
  - Ikonica u meniju sa brojem aktivnih zadataka i „Zaustavi sve“
priority: normal
tags:
  - kasnije
  - ui
estimate: null
depends_on: []
checks: []
---

## Context
Kontrolna tabla kao prava macOS aplikacija umesto taba u browseru.

## What to do
1. `desktop/` sa Tauri v2 projektom koji učitava `web/dist`.
2. Sidecar `ork serve` koji se pokreće sa aplikacijom; tray ikonica sa brojem aktivnih zadataka.

## Details
Tauri v2 sa `externalBin` sidecar-om; server se gasi kad se aplikacija zatvori. Token se prosleđuje web prikazu kroz URL kao kod `ork serve --open`.

## Out of scope
Potpisivanje i distribucija aplikacije.

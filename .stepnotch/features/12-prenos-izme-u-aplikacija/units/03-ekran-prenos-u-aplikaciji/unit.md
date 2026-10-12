---
schema_version: 1
id: ac5fe6b5-4061-428d-b5fe-d96bc7732da3
slug: ekran-prenos-u-aplikaciji
title: Ekran Prenos u aplikaciji
order: 3
status: done
current_iteration: 1
unit_base: ea95189eb97cf95b0b188b7f0aab8bc1dc98ffd3
git_base: ea95189eb97cf95b0b188b7f0aab8bc1dc98ffd3
acceptance:
  - >-
    Izvor: aplikacija + otvoreni dokumenti (preko `app_inspect`) + formati iz
    adaptera; odredište: aplikacija + radnja (Postavi u dokument / Otvori kao
    novi)
  - >-
    Način: „Bez AI“ / „Uz agenta“ (sa `PermissionSelect`, uklj. Dangerously skip
    permissions); dugme Prebaci; rezultat sa snimkom odredišta
  - '`egui_kittest` test + pregledan snimak, uporediv sa skicom'
priority: normal
tags:
  - faza-4
  - prenos
  - ui
estimate: null
depends_on: []
checks: []
---

## Context
Vizuelni prenos iz skice.

## What to do
Ekran „Prenos“ u `orkestar-ui-egui` preko IPC metoda iz prethodnog taska.

## Details
Dugme „Prebaci u…“ na ekranu zadatka otvara ovaj ekran sa izabranim fajlom.

## Out of scope
Recepti.

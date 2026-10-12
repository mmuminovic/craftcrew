---
schema_version: 1
id: 68b46bb3-a85c-46a7-aee3-ef75471b2e44
slug: ekran-aplikacije
title: Ekran Aplikacije
order: 2
status: done
current_iteration: 1
unit_base: d80f6faa8d38aaf0b3707776a0c334e85e6cf4e3
git_base: d80f6faa8d38aaf0b3707776a0c334e85e6cf4e3
acceptance:
  - >-
    Kartica za svaku od 6 aplikacija: verzija i putanja, stanje (radi sa kanalom
    :port / otvorena bez kanala / ne radi / nije instalirana), zadatak koji radi
    (agent, režim, poslednje linije toka), sličica poslednjeg snimka
  - >-
    Dugmad po stanju: Pokreni, Zaustavi, Ponovo pokreni sa kanalom (uz potvrdu
    zbog nesačuvanih izmena), Instaliraj <verzija>
  - >-
    `egui_kittest` test sa lažnim stanjem + pregledan snimak preko
    `ui.screenshot`, uporediv sa skicom
priority: high
tags:
  - faza-3
  - ui
estimate: null
depends_on: []
checks: []
---

## Context
Glavni ekran iz skice: sve aplikacije i svi agenti na jednom mestu.

## What to do
1. Mreža kartica (3 kolone na širokom prozoru).
2. Push događaji za stanje aplikacija i tok zadataka; sličice snimaka iz foldera zadatka (`egui::Image` iz bajtova, umanjeno).
3. Akcije preko IPC-a (`apps.start|stop|restart`, `install`).

## Details
Neinstalirana aplikacija ima isprekidan okvir i dugme „Instaliraj“.

## Out of scope
Prompt bar.

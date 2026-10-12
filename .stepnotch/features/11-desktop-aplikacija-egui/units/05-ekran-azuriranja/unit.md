---
schema_version: 1
id: 9541a30d-67de-43d5-8038-fe275359cefc
slug: ekran-azuriranja
title: Ekran Ažuriranja
order: 5
status: done
current_iteration: 1
unit_base: 14dd0eaee857036832acdf70f4c6498a67aa5ccf
git_base: 14dd0eaee857036832acdf70f4c6498a67aa5ccf
acceptance:
  - >-
    Tabela: aplikacija, instalirano, najnovije zvanično, `<app>-cli`, akcija
    (Najnovije / Instaliraj / Ažuriraj / Vrati prethodnu)
  - >-
    Dijalog potvrde navodi korake (preuzimanje, SHA256, zamena, gde ide stara
    verzija); napredak uživo; upozorenje ako je aplikacija otvorena
  - Ikonica u levom meniju pokazuje broj dostupnih ažuriranja
priority: normal
tags:
  - faza-3
  - ui
  - izdanja
estimate: null
depends_on: []
checks: []
---

## Context
Korisnik se vodi zvaničnim verzijama; ovaj ekran to čini jednim klikom.

## What to do
IPC metode iz Faze 1 (`updates.list`, `install`, `update`, `install-cli`, `rollback`) + push događaji napretka.

## Details
Bez potvrde se ništa ne instalira.

## Out of scope
Automatska ažuriranja bez pitanja.

---
schema_version: 1
id: 9541a30d-67de-43d5-8038-fe275359cefc
slug: ekran-azuriranja
title: Ekran Ažuriranja
order: 5
status: pending
current_iteration: 0
unit_base: null
git_base: null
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

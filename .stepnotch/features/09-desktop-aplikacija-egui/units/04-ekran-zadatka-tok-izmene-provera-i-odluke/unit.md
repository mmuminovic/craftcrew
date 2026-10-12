---
schema_version: 1
id: 07b7873c-ef8d-4c9d-94fa-ea8c53496ce5
slug: ekran-zadatka-tok-izmene-provera-i-odluke
title: 'Ekran zadatka: tok, izmene, provera i odluke'
order: 4
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    Tabovi: Tok (ceo log, alati se mogu skupiti), Izmene (lista fajlova + diff
    sa obojenim +/− linijama), Provera (log), Sažetak (završni tekst kao
    markdown)
  - >-
    Dugmad Spoji, Odbaci, Nastavi (sa promptom), Pošalji drugom agentu na
    pregled, Otkaži rade i stanje se osvežava uživo
  - >-
    Za seriju „Oba“ postoji prikaz poređenja (dva zadatka jedan pored drugog) sa
    „Spoji ovaj“
priority: normal
tags:
  - faza-2
  - ui
estimate: null
depends_on: []
checks: []
---

## Context
Ovde korisnik odlučuje šta ide u main.

## What to do
1. Ekran zadatka; zaglavlje: projekat, agent, bedž režima, stanje, vremena.
2. Diff kontrola: parsiraj unified diff iz daemona (hunk-ovi), prikaži sa brojevima linija; opciono isticanje sintakse preko `egui_extras` (feature `syntect`).
3. Markdown preko `egui_commonmark` (verzija kompatibilna sa egui 0.36 — proveri na crates.io; ako je nema, običan tekst).
4. Akcije preko IPC-a; potvrda za Odbaci.

## Details
Bedž dangerous režima je crven i uvek vidljiv u zaglavlju.

## Out of scope
Istorija.

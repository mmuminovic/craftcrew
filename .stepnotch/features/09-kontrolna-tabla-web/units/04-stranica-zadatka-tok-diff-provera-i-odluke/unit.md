---
schema_version: 1
id: 31cd79fd-0cee-4a8f-9724-350c10111489
slug: stranica-zadatka-tok-diff-provera-i-odluke
title: 'Stranica zadatka: tok, diff, provera i odluke'
order: 4
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - >-
    Kartice: Tok (ceo log, alati se mogu skupiti), Diff (lista fajlova + prikaz
    izmena), Provera (log), Sažetak (završni tekst)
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
1. Ruta `/tasks/:id`; zaglavlje: projekat, agent, bedž režima, stanje, vremena.
2. Diff prikaz (`react-diff-view` ili `diff2html`), unified/side-by-side.
3. Akcije preko API-ja; potvrda za Odbaci.
4. Poređenje za serije sa dva agenta.

## Details
Bedž dangerous režima je crven i uvek vidljiv u zaglavlju.

## Out of scope
Istorija.

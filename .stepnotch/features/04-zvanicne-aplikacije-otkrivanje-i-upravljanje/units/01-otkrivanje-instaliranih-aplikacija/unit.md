---
schema_version: 1
id: d0e8ddf6-be44-4aac-8ea2-dfd86cec283a
slug: otkrivanje-instaliranih-aplikacija
title: Otkrivanje instaliranih aplikacija
order: 1
status: done
current_iteration: 1
unit_base: e77ff75f94d57a7e3a92ef2438ebe5e6357c435a
git_base: e77ff75f94d57a7e3a92ef2438ebe5e6357c435a
acceptance:
  - >-
    `ork apps` prikazuje svih 6 aplikacija: instalirana verzija i putanja (ili
    „nije instalirano“), da li radi, da li kanal odgovara i na kom portu,
    verzija instaliranog `<app>-cli`
  - >-
    Na ovoj mašini prikazuje VectorCraft 0.9.0 i PhotoCraft 0.7.0 kao
    instalirane, a ostale 4 kao neinstalirane
  - >-
    Testovi koriste lažne `.app` pakete iz testkit-a; otkrivanje ništa ne
    pokreće i ne gasi
priority: normal
tags:
  - faza-1
  - aplikacije
estimate: null
depends_on: []
checks: []
---

## Context
Osnova za sve ostalo: Orkestar mora znati koje zvanične aplikacije postoje i u kom su stanju.

## What to do
1. `orkestar-craft::catalog`: podaci o svih 6 aplikacija iz `docs/APLIKACIJE.md` (ime `.app`, bundle id, izvršni fajl, env promenljive, podrazumevani port, da li traži token, podrška za automation roots).
2. `orkestar-craft::discover`: pretraga `app_dirs` za poznate `.app` pakete; `Contents/Info.plist` preko `plist` (`CFBundleShortVersionString`, `CFBundleExecutable`, `CFBundleIdentifier`).
3. Da li radi: lista procesa (`ps -axo pid=,command=`) i poklapanje sa putanjom izvršnog fajla; da li kanal odgovara: TCP konekcija na dodeljeni port + bezopasna metoda.
4. Daemon metoda `apps.list` + upis u tabelu `apps`; CLI `ork apps [--json]`.

## Details
Aplikacija instalirana na nestandardnom mestu se dodaje ručno: `ork config set apps.<ime>.path …`.

## Out of scope
Pokretanje i gašenje.

---
schema_version: 1
id: 0537d2f1-98c4-4e98-aa28-cc4aac9b473c
slug: provera-zvanicnih-izdanja
title: Provera zvaničnih izdanja
order: 1
status: done
current_iteration: 1
unit_base: 866e4931e5b236ad2f8d4b20a13e1e792a5e603e
git_base: 866e4931e5b236ad2f8d4b20a13e1e792a5e603e
acceptance:
  - >-
    `ork updates [--refresh]` prikazuje za svih 6: instalirano, najnovije
    zvanično, datum izdanja, da li postoje DMG, CLI zip i SHA256SUMS
  - >-
    Na ovoj mašini (stanje 12. 10. 2026) prikazuje VectorCraft 0.9.0 i
    PhotoCraft 0.7.0 kao najnovije, a LightCraft 0.6.0, DesignCraft 0.6.0,
    EffectCraft 0.8.0 i FilmCraft 0.6.0 kao dostupne
  - >-
    Upiti se keširaju (`check_every_hours`); testovi koriste lokalne JSON
    fixture-e preko `release_url`, bez mreže
priority: normal
tags:
  - faza-1
  - izdanja
estimate: null
depends_on: []
checks: []
---

## Context
Korisnik se vodi zvaničnim verzijama; Orkestar treba da mu kaže kad izađe novo izdanje.

## What to do
1. `orkestar-craft::releases`: `curl -fsSL --max-time 20 -H "User-Agent: orkestar" <release_url>` (sistemski curl, bez TLS crate-ova), parsiranje `tag_name`, `published_at`, `assets[].name/browser_download_url`; prepoznavanje DMG-a, CLI zip-a i SHA256SUMS po imenu.
2. Poređenje verzija (semver) sa instaliranom; keš u bazi.
3. Daemon metoda `updates.list`; CLI `ork updates`.

## Details
GitHub dozvoljava 60 neautentifikovanih upita na sat — zato keš; greška mreže prikazuje poslednje poznato stanje.

## Out of scope
Preuzimanje i instalacija (sledeći task).

---
schema_version: 1
id: 2c9cf5f7-e43f-462f-a571-50eed9b26232
slug: dokument-o-aplikacijama-docs-aplikacije-md
title: Dokument o aplikacijama (docs/APLIKACIJE.md)
order: 1
status: done
current_iteration: 1
unit_base: 93a8ab6e8fa40e1727020c8dba84cc302d8f7719
git_base: 93a8ab6e8fa40e1727020c8dba84cc302d8f7719
acceptance:
  - >-
    `docs/APLIKACIJE.md` za svih 6 aplikacija opisuje: `.app` i izvršni fajl,
    bundle id, uključivanje kontrolnog kanala (flag, env, podrazumevani port),
    token (PhotoCraft), automation roots, env za izolovan profil, format
    zahteva/odgovora, ograničenja veze (maks. konekcija, neaktivnost, rok
    odgovora), metode po grupama (čitanje / izmena / UI / poslovi), komande za
    otvaranje, novi dokument, izvoz (formati), uvoz/postavljanje, čuvanje,
    zatvaranje i gašenje, rizične radnje, režime i alate `<app>-cli mcp` i imena
    release fajlova
  - >-
    Na vrhu je zbirna tabela (aplikacija, port, token, automation roots, CLI
    režimi), a svaka tvrdnja ima izvor (putanja fajla i sekcija ili red)
  - Nijedan ArtCraft repo nije izmenjen (`git status` je čist u svih 6)
priority: high
tags:
  - faza-1
  - aplikacije
estimate: null
depends_on: []
checks: []
---

## Context
Sve kasnije komponente (pokretanje, klijent kontrolnog kanala, politika dozvola, prenos fajlova) zavise od tačnih podataka o aplikacijama. Poznato: svih 6 ima kontrolni kanal (`docs/control-protocol.md`) i `<app>-cli mcp`; podrazumevani portovi su vectorcraft 7979, designcraft 7979, lightcraft 7980, photocraft 7878 (token), filmcraft 9876, effectcraft 9877; macOS `.app` ne sadrži `-cli` (poseban zip u izdanju).

## What to do
Za svaku aplikaciju pročitaj (samo čitanje) u `~/Desktop/experiments/<app>/`:
- `docs/control-protocol.md`, `docs/mcp.md`, `AGENTS.md` (sekcija o pokretanju)
- `apps/<app>/src/main.rs` i fajl kontrolnog servera (flagovi, env promenljive kao `<APP>_CONTROL_PORT`, `VECTORCRAFT_CONFIG_DIR`, automation roots)
- `apps/<app>-cli/src` (podkomanda `mcp`: headless, `--connect`, `--bridge`, flagovi)
- `packaging/macos/Info.plist.in` (CFBundleExecutable, CFBundleIdentifier)
Zatim napiši `docs/APLIKACIJE.md` po kriterijumima.

## Details
- Dokument opisuje stanje repoa (HEAD); instalirane verzije mogu biti starije (VectorCraft 0.9.0, PhotoCraft 0.7.0). Zabeleži to — u radu Orkestar ionako čita `engine.commands` iz pokrenute aplikacije.
- Rizične radnje: gašenje aplikacije, zatvaranje bez čuvanja, snimanje preko postojećeg fajla, brisanje, instalacija plug-in-ova — navedi tačne komande po aplikaciji.

## Out of scope
Bilo kakav kod; bilo kakva izmena ArtCraft repoa.

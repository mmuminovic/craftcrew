---
schema_version: 1
id: be770174-ab9a-4b49-9a89-641c3ba30cfe
slug: instalacija-azuriranje-i-vracanje-verzije
title: 'Instalacija, ažuriranje i vraćanje verzije'
order: 2
status: done
current_iteration: 1
unit_base: f580fd1317f0e03ae01537d6193f003b19cc170a
git_base: f580fd1317f0e03ae01537d6193f003b19cc170a
acceptance:
  - >-
    `ork install <app>`, `ork update <app>|--all` i `ork install-cli <app>`
    preuzimaju fajlove, proveravaju SHA256 i tek posle potvrde (lista koraka,
    `--yes` za skripte) instaliraju; pogrešan SHA256 prekida bez ikakve izmene
  - >-
    Ako aplikacija radi, Orkestar traži da se zatvori (regularno, uz mogućnost
    čuvanja) i nikad je ne gasi nasilno
  - >-
    Stara `.app` ide u `~/.orkestar/stare-verzije/` (čuva se
    `keep_old_versions`), a `ork rollback <app>` je vraća; CLI se raspakuje u
    `~/.orkestar/bin/<app>/<ver>/`
  - >-
    Testovi instaliraju u privremeni `install_dir`; ručno: `ork install-cli
    vectorcraft` instalira `vectorcraft-cli` 0.9.0 i `--version` radi
priority: high
tags:
  - faza-1
  - izdanja
estimate: null
depends_on: []
checks: []
---

## Context
Instalacija iz Orkestra mora biti bar toliko bezbedna kao ručna: provereni fajlovi, ništa bez pitanja, uvek moguć povratak.

## What to do
1. Preuzimanje u `~/.orkestar/cache/downloads/` (curl), provera SHA256 prema `SHA256SUMS.txt` (`shasum -a 256` ili crate `sha2`).
2. DMG: `hdiutil attach -nobrowse -readonly -mountpoint <tmp>`, kopiranje `ditto` u privremeni folder pored `install_dir`, zamena: stara `.app` → `stare-verzije/<App>-<ver>.app`, nova na njeno mesto; `hdiutil detach` i u slučaju greške.
3. CLI zip: `ditto -x -k` u `~/.orkestar/bin/<app>/<ver>/`, link `current`; `install-cli` uzima izdanje sa tagom instalirane verzije (`releases/tags/v<ver>`).
4. Posle instalacije: osveži `apps` i `capabilities`; audit (`install`, `update`, `rollback`) i tabela `updates`.
5. Informativno: `spctl -a -vv` za novu `.app`; ako je odbijena, upozori korisnika (ne zaobilazi Gatekeeper).

## Details
Pristup `/Applications` može tražiti prava — ako kopiranje padne zbog prava, jasna poruka; bez `sudo`.

## Out of scope
UI ekran Ažuriranja (Faza 3).

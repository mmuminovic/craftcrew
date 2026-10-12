---
schema_version: 1
id: 3c129de3-2ad5-4f12-aaed-9acd7d486ee8
slug: klijent-kontrolnog-kanala-i-komanda-ork-app
title: Klijent kontrolnog kanala i komanda ork app
order: 3
status: done
current_iteration: 1
unit_base: 52400a0cc31e5a7f2f1bb3d297f3b60907e7a401
git_base: 52400a0cc31e5a7f2f1bb3d297f3b60907e7a401
acceptance:
  - >-
    `ControlClient` govori protokol iz `docs/APLIKACIJE.md`, uključujući `auth`
    za PhotoCraft, rok odgovora 55 s i ponovno povezivanje posle zatvaranja
    neaktivne veze
  - >-
    Izmene se nikad ne šalju automatski ponovo posle greške u prenosu (poruka
    „operacija je možda izvršena — proveri dokument“); metode za čitanje smeju
    jedan automatski pokušaj; nepovezana veza se prijavljuje kao „zahtev nije
    poslat“
  - >-
    `ork app <app> call <metoda> [json]`, `ork app <app> inspect` i `ork app
    <app> screenshot [--out fajl]` rade preko daemon-a; testovi protiv
    `fake-craft`
  - 'Ručno: `ork app vectorcraft screenshot` pravi PNG iz pravog VectorCraft-a'
priority: high
tags:
  - faza-1
  - aplikacije
estimate: null
depends_on: []
checks: []
---

## Context
Daemon drži po jednu vezu ka svakoj pokrenutoj aplikaciji; sve što Orkestar radi u aplikacijama ide kroz ovaj klijent.

## What to do
1. `orkestar-craft::control::ControlClient` (sinhroni `std::net::TcpStream`, samo loopback): `call` (bez ponavljanja), `call_read` (jedan pokušaj ponovo), poklapanje `id`-jeva (tuđi odgovori se preskaču), tipizovane greške `NotSent` / `MaybeApplied` / `AppError`.
2. Daemon: mapa `CraftApp → ControlClient`, metode `app.call`, `app.inspect`, `app.screenshot` (snimak u `~/Orkestar/snimci/<app>-<vreme>.png` ili na zadatu putanju); svaki poziv se beleži kao događaj.
3. CLI komande po kriterijumima.

## Details
Dugi poslovi: gde protokol to nudi, šalji `"wait": false` i prati preko `jobs.list` umesto čekanja preko roka.

## Out of scope
Politika dozvola (Faza 2).

---
schema_version: 1
id: 55e11c13-dde3-42d3-a100-fcb5c7fc773b
slug: registar-mcp-servera-aplikacija
title: 'Registar aplikacija: instalirane (.app) i iz koda'
order: 1
status: pending
current_iteration: 0
unit_base: null
git_base: null
acceptance:
  - '`ork apps list` pronalazi instalirane Craft aplikacije u `/Applications` i `~/Applications` sa verzijom iz `Info.plist` (na ovoj mašini VectorCraft 0.9.0 i PhotoCraft 0.7.0) i prikazuje i verziju iz repoa radi poređenja'
  - '`ork apps start <ime>` pokreće INSTALIRANU aplikaciju sa kontrolnim kanalom na jedinstvenom portu, bez `cargo`-a; PhotoCraft dobija `--control-token-file ~/.orkestar/tokens/photocraft.token` (prava 0600)'
  - '`ork apps status` razlikuje aplikaciju koja radi sa kontrolnim kanalom od one koja radi bez njega (tada nudi ponovno pokretanje, tek uz potvrdu korisnika)'
  - '`docs/APLIKACIJE.md` za svih 6 aplikacija opisuje: binar u `.app`, env promenljive (`<APP>_CONTROL_PORT`, PhotoCraft token), podrazumevani port, režime `<app>-cli mcp` i ključne metode protokola'
priority: normal
tags:
  - faza-3
  - mcp
  - rust
estimate: null
depends_on: []
checks: []
---

## Context
Korisnik ne želi da pokreće aplikacije iz koda — instalira ih iz DMG-a, a Orkestar treba da se poveže na njih. Provereno: instalirani binari sadrže kontrolni kanal (`VECTORCRAFT_CONTROL_PORT`, `PHOTOCRAFT_CONTROL_PORT` postoje u binarima), a `.app` nema `-cli`.

## What to do
1. Istraži (samo čitanje — NE menjaj te repoe) u svih 6 repoa: `docs/control-protocol.md`, `docs/mcp.md`, `apps/<app>/src/main.rs` (flagovi i env) i `apps/<app>-cli` (`mcp` podkomanda: headless, `--connect`, `--bridge`). Rezultat zapiši u `docs/APLIKACIJE.md` pre koda.
2. `orkestar-core::apps`: otkrivanje `*Craft.app` paketa, čitanje `CFBundleShortVersionString` i `CFBundleExecutable` iz `Contents/Info.plist` (crate `plist`), putanja binara `Contents/MacOS/<exe>`.
3. Config `[apps.<ime>]`: `source = "installed" | "repo"` (podrazumevano installed ako postoji), `app_path`, `control_port` (jedinstven; designcraft i vectorcraft oba podrazumevaju 7979, pa Orkestar dodeljuje slobodan), `token_file`, `cli_path` (opciono, za `-cli mcp`).
4. `ork apps list|status|start|stop|restart`:
   - `start`: direktno pokreće `Contents/MacOS/<exe> --control <port>` (+ token fajl) kao odvojen proces (nova grupa procesa, log u `~/.orkestar/logs/apps/`)
   - `status`: proverava port i odgovor na bezopasnu metodu (npr. `ui.inspect`)
   - `stop`: metoda za izlaz ako je protokol ima (`app.quit`), inače SIGTERM samo procesu koji je Orkestar pokrenuo
5. Aplikacija pokrenuta iz Dock-a nema kontrolni kanal: `status` to prijavljuje, a `restart` je zatvara i ponovo pokreće sa kanalom tek posle potvrde (moguće nesačuvane izmene). Proveri i zapiši da li `launchctl setenv <APP>_CONTROL_PORT <port>` uključuje kanal i za aplikacije pokrenute iz Dock-a; ako radi, ponudi `ork apps always-on <ime>` (i `--off`).
6. `source = "repo"` ostaje kao opcija (`cargo build --release -p <app>` u glavnom checkout-u, uz proveru diska) za isprobavanje neobjavljenog koda.

## Details
Kontrolni kanal sluša samo na 127.0.0.1 i nema autentifikaciju osim kod PhotoCraft-a — uključuj ga samo dok Orkestar radi sa aplikacijom; tokene nikad ne loguj.

## Out of scope
Klijent protokola i proksi alati (sledeći task).

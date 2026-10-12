---
schema_version: 1
id: aa486b85-d0a5-439a-911d-b28db613a39c
slug: pokretanje-aplikacija-sa-kontrolnim-kanalom
title: Pokretanje aplikacija sa kontrolnim kanalom
order: 2
status: done
current_iteration: 1
unit_base: 14782960ae58d2e82dabc143f9a6361f3bdc772c
git_base: 14782960ae58d2e82dabc143f9a6361f3bdc772c
acceptance:
  - >-
    `ork apps start <app>` pokreće INSTALIRANU aplikaciju
    (`<App>.app/Contents/MacOS/<exe> --control <port>`) i čeka da kanal
    odgovori; portovi su jedinstveni (designcraft i vectorcraft ne dobijaju
    isti)
  - >-
    PhotoCraft dobija `--control-token-file ~/.orkestar/tokens/photocraft.token`
    (fajl 0600 sa nasumičnim tokenom, pravi se ako ne postoji); aplikacije koje
    podržavaju automation roots dobijaju ih iz config-a
  - >-
    Aplikacija koja već radi SA kanalom se samo prikači; ona koja radi BEZ
    kanala se prijavljuje, a `ork apps restart <app>` je zatvara regularno (da
    korisnik može da sačuva) i pokreće sa kanalom tek posle potvrde (`--yes` za
    skripte)
  - >-
    `ork apps stop <app>` gasi aplikaciju regularno (komandom za izlaz preko
    kanala ili `osascript … quit`), nikad nasilno bez `--force`; testovi rade sa
    lažnim `.app` paketima, a ručna provera sa pravim VectorCraft-om je zapisana
    u `docs/SMOKE.md`
priority: high
tags:
  - faza-1
  - aplikacije
estimate: null
depends_on: []
checks: []
---

## Context
Instalirana aplikacija nema uključen kontrolni kanal ako je otvorena iz Dock-a ili Finder-a. Orkestar je zato sam pokreće sa kanalom, a korisnikov otvoren rad nikad ne prekida bez pitanja.

## What to do
1. `orkestar-craft::launch`: dodela porta (config ili podrazumevani iz kataloga; ako je zauzet ili ga koristi druga aplikacija → sledeći slobodan, upis u config), token za PhotoCraft, automation roots (podrazumevano čitanje `~`, pisanje `~/Orkestar`, ako aplikacija to podržava), pokretanje izvršnog fajla u novoj grupi procesa sa logom u `~/.orkestar/logs/apps/<app>.log`, čekanje kanala (20 s).
2. Stanja: `not_installed`, `not_running`, `running_without_channel`, `running_with_channel`.
3. Restart/stop: prvo komanda za izlaz preko kanala (iz `docs/APLIKACIJE.md`), inače `osascript -e 'tell application "<App>" to quit'` (aplikacija sama pita za čuvanje); čekanje gašenja; `--force` (SIGTERM) samo eksplicitno.
4. Proveri i zapiši u `docs/APLIKACIJE.md` da li `launchctl setenv <APP>_CONTROL_PORT <port>` uključuje kanal i kad se aplikacija otvori iz Dock-a; ako radi, dodaj `ork apps always-on <app> [--off]` (daemon to ponovo primenjuje pri startu, jer `launchctl setenv` ne preživi restart računara).
5. Daemon metode `apps.start|stop|restart|status`; CLI komande.

## Details
Ručna provera: pokreni VectorCraft samo ako ne radi; ako radi bez kanala, samo zabeleži stanje — ne restartuj korisnikovu aplikaciju u okviru ovog taska.

## Out of scope
Slanje komandi (sledeći task).

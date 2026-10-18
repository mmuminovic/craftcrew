---
schema_version: 1
id: f384d060-ab9a-4cf9-809d-1ef3a92f36cf
slug: gasenje-pri-zaustavljanju-daemona-i-posle-neaktivnosti
title: Gašenje pri zaustavljanju daemona i posle neaktivnosti
order: 2
status: done
current_iteration: 1
unit_base: 3fa748daea9f056b3c5f8bb3b27cf6f1c96d3914
git_base: 3fa748daea9f056b3c5f8bb3b27cf6f1c96d3914
acceptance:
  - >-
    `[apps_lifecycle]` je u `Config` i `DEFAULT_TOML` sa komentarima, a `config
    set` proverava vrednosti
  - >-
    `craftcrew daemon --stop` čisto gasi aplikacije koje je CraftCrew pokrenuo
    kad je `quit_on_daemon_stop = true`, a kad je `false` ostavlja ih (test)
  - >-
    Aplikacija koja ne može da se ugasi bez korisnika se nikad ne ubija; to se
    samo loguje
  - >-
    `idle_quit_minutes` gasi aplikacije posle neaktivnosti, a sledeći zadatak ih
    ponovo pokreće (test sa kratkim trajanjem)
  - 'Podešavanja imaju obe kontrole, pokrivene `egui_kittest` testom'
priority: normal
tags:
  - lifecycle
estimate: null
depends_on: []
checks: []
---

## Context
Na kraju rada korisnik ne mora ništa da klikne: kada se CraftCrew ugasi, ugase se i
aplikacije koje je on pokrenuo. Opciono se to dešava i posle N minuta bez posla. Ovo se
oslanja na evidenciju `started_apps` i metodu `apps.stop_started` iz jedinice „Evidencija
aplikacija koje je CraftCrew pokrenuo“. Ona čisto gasi samo važeće zapise, bez `force`, pa
aplikacija pita za nesačuvane izmene. Sesije u CraftCrew-u su trajne i nemaju događaj
„kraj“, zato su okidači zaustavljanje daemona i neaktivnost.

## What to do
1. U konfiguraciju (`crates/core/src/config.rs`, `DEFAULT_TOML` sa komentarima) dodaj:
   ```toml
   [apps_lifecycle]
   quit_on_daemon_stop = true   # quit the apps CraftCrew started when the daemon stops
   idle_quit_minutes = 0        # 0 = never; else quit them after this long with no task running
   ```
2. Daemon (`crates/daemon/src/lib.rs`, posle `server.run`, gde je danas
   `narration::stop_preview`): ako je `quit_on_daemon_stop`, pozovi logiku iz
   `apps.stop_started` (bez `force`). Ne čekaj duže od `STOP_TIMEOUT` po aplikaciji.
   Aplikacija koja i dalje pita korisnika ostaje otvorena i to se loguje, nikad se ne ubija.
3. Desktop aplikacija: kada korisnik zatvori CraftCrew, a daemon se gasi zajedno sa njom (ako
   je tako podešeno), isti put važi. Ako daemon nastavlja da radi, ništa se ne gasi.
4. Neaktivnost: scheduler (`runner::spawn_scheduler`) prati vreme poslednjeg završenog taska
   ili poruke sesije. Kada nema aktivnih taskova, nema aktivnih poziva aplikacija kroz hub i
   prošlo je `idle_quit_minutes`, gasi pokrenute aplikacije. Sledeći zadatak ih ponovo pali
   preko huba, kao i danas.
5. Podešavanja u desktop aplikaciji dobijaju dve kontrole (prekidač i broj minuta) u
   postojećoj sekciji za aplikacije.

## Details
- Neaktivnost testiraj sa zamenljivim satom ili malim trajanjem u ms preko test-only
  konfiguracije, bez `sleep` od više minuta.
- Testovi koriste fake-craft i privremeni `CRAFTCREW_HOME`: `shutdown` daemona gasi pokrenutu
  aplikaciju; sa `quit_on_daemon_stop = false` ona ostaje; aplikacija koja „pita“
  (fake-craft sa nesačuvanim dokumentom, ako to fake podržava) ostaje i loguje se.
- `config set apps_lifecycle.idle_quit_minutes 30` radi, a negativna ili nebrojčana vrednost
  je greška.
- Ažuriraj `docs/ARCHITECTURE.md` (Config, Daemon lifecycle) i `docs/GUIDE.md`, ako opisuje
  gašenje.

## Out of scope
Sama evidencija i ručno dugme (prethodna jedinica). Način gašenja po platformi.

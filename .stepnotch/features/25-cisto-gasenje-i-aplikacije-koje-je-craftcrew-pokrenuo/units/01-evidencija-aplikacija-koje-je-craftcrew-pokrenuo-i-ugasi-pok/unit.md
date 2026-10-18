---
schema_version: 1
id: 3ee8ae51-0c29-4eba-b84a-46b9641a6517
slug: evidencija-aplikacija-koje-je-craftcrew-pokrenuo-i-ugasi-pok
title: Evidencija aplikacija koje je CraftCrew pokrenuo i „Ugasi pokrenute“
order: 1
status: done
current_iteration: 1
unit_base: dd48e28420b78e88a5cc49978bfc15e56c3c44a6
git_base: dd48e28420b78e88a5cc49978bfc15e56c3c44a6
acceptance:
  - >-
    Aplikacija koju je pokrenuo CraftCrew je zapisana i preživljava restart
    daemona; za aplikaciju na koju se samo zakačio nema zapisa
  - >-
    `craftcrew apps stop --started` čisto gasi samo te aplikacije, a ručno
    pokrenuta ostaje (test sa fake-craft)
  - Zapis sa recikliranim pid-om (drugi izvršni fajl) se ignoriše i briše
  - >-
    Ekran Aplikacije ima dugme i oznaku „started by CraftCrew“, pokrivene
    `egui_kittest` testom
  - Gašenje se upisuje u audit
priority: normal
tags:
  - lifecycle
estimate: null
depends_on: []
checks: []
---

## Context
`crates/daemon/src/methods.rs::start_app` pokreće aplikaciju preko `manage::start`. To radi i
hub kad agentu zatreba aplikacija (`crates/daemon/src/hub.rs:87`,
`crates/daemon/src/official.rs:130`). `AppStarted.attached` kaže da li je aplikacija već
radila. Danas CraftCrew ne pamti ko je šta pokrenuo, pa ne može da „ugasi ono što je
upalio“. Korisnik želi da aplikacije rade dok radi u CraftCrew-u i da se na kraju ugase.
Aplikacije koje je sam otvorio ne smeju da se diraju.

## What to do
1. Kada `start_app` stvarno pokrene aplikaciju (`attached == false`), zapamti
   `StartedApp { app, pid, port, started_at }`. Čuvaj ga u bazi (nova migracija u
   `crates/core/src/migrations`, tabela `started_apps`), da preživi restart daemona.
2. Zapis je važeći samo dok proces sa tim pid-om radi i dok je to i dalje ista aplikacija:
   komandna linija iz `process::list` mora da odgovara izvršnom fajlu (vidi `find_running`).
   Pid se reciklira, pa je ova provera obavezna. Nevažeći zapisi se brišu pri čitanju.
3. `manage::stop` posle uspešnog gašenja briše zapis, bilo da je gašenje pokrenuo korisnik,
   install ili daemon.
4. Nova metoda daemona `apps.stop_started { force? }` redom čisto gasi (`manage::stop`, bez
   `force` osim ako je zadat) sve važeće zapise i vraća rezultat po aplikaciji: ugašena, i
   dalje radi (pita korisnika), greška.
5. CLI: `craftcrew apps stop --started` (uz `--force`). Ekran Aplikacije u desktop aplikaciji
   dobija dugme „Quit apps CraftCrew started“, koje je aktivno samo kada ima šta da se ugasi.
   Uz svaku takvu aplikaciju ide mala oznaka „started by CraftCrew“.
6. `AppStatus` dobija `started_by_craftcrew: bool` (serde default `false`).

## Details
- UI je tanak: samo proto i ipc, bez logike u `craftcrew-ui-egui`. Ekran pokrij
  `egui_kittest` testom.
- Audit: svako gašenje preko `apps.stop_started` se upisuje u `audit` (`app_stop`, razlog
  `started_by_craftcrew`).
- Testovi koriste fake-craft (`make_fake_app_bundle`) i privremene `CRAFTCREW_HOME`/
  `CRAFTCREW_WORKSPACE`: aplikacija koju je pokrenuo CraftCrew se gasi; aplikacija pokrenuta
  „ručno“ (fake-craft pokrenut direktno iz testa) ostaje; recikliran pid se ne gasi.
- Ažuriraj `docs/APPS.md` › How CraftCrew launches and quits apps i `docs/ARCHITECTURE.md`
  (tabela, metoda).

## Out of scope
Automatsko gašenje pri zaustavljanju daemona i posle neaktivnosti (sledeća jedinica). Način
gašenja na Linuxu i Windowsu (posebne jedinice).

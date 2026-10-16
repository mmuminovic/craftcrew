---
schema_version: 1
id: 9f086120-4235-4290-8867-e21fa6856475
slug: sessions-ekran-agenti-sesije
title: 'Sessions ekran: agenti sesije'
order: 3
status: done
current_iteration: 1
unit_base: 36008f9eb3f68403c568e2b949194a101eddccef
git_base: 36008f9eb3f68403c568e2b949194a101eddccef
acceptance:
  - >-
    Prekidač "One agent / Agent per app" u zaglavlju sesije (i za novu sesiju uz
    prvu poruku) šalje `sessions.set_mode` / `sessions.send {mode}`
  - >-
    U `per_app` sesiji chipovi traka (aplikacija, poruke, context, stanje) sa
    filtriranjem chata po traci
  - >-
    Prompt bar u `per_app` sesiji traži aplikaciju i objašnjava da li poruka ide
    agentu aplikacije ili koordinatoru
  - >-
    Poruka sa koordinatorom se prikazuje kao jedna: plan sa stanjem svakog
    koraka, sklopljeni događaji koraka, konačan odgovor, potrošnja po koraku i
    ukupno
  - >-
    Demo sesija i kittest testovi za prekidač, chipove, plan i prompt bar;
    rezultat provjeren screenshotom preko `--control 7990`
  - >-
    `docs/GUIDE.md` 6.7 opisuje režim, trake i koordinatora; `cargo xtask ci`
    prolazi
priority: normal
tags:
  - sessions
  - ui
estimate: null
depends_on: []
checks: []
---

## Context
Backend za sesije sa agentom po aplikaciji i koordinatorom postoji (unitovi "Agent po
aplikaciji u sesiji" i "Koordinator za poruke koje traže više aplikacija"): sesija ima
`mode` (`single` | `per_app`), `SessionSummary.agents` (trake: app, agent, broj
poruka, `context_tokens`, stanje), a taskovi poruke nose `crew_role` (`coordinator` |
`step` | `merge`) i dijele `batch_id`. Desktop aplikacija to još ne prikazuje. UI je
tanak: `craftcrew-ui-egui` zavisi samo od `craftcrew-proto` i `craftcrew-ipc`.

## What to do
1. Zaglavlje sesije (`crates/ui-egui/src/sessions_screen.rs`): prekidač "One agent /
   Agent per app" (`sessions.set_mode`), sa tooltipom koji objašnjava razliku
   ("Agent per app: each app has its own agent and conversation; messages for several
   apps go through a coordinator"). Za novu sesiju izbor ide uz prvu poruku
   (`sessions.send {mode}`), kao izbor skillova.
2. U `per_app` sesiji, ispod zaglavlja red "agent chips": po traci aplikacija (ime i
   boja aplikacije kao drugdje u UI-ju), broj poruka, `context 120K` (ako postoji) i
   stanje (spinner dok radi). Klik na chip filtrira chat na poruke te trake (ponovni
   klik skida filter).
3. Prompt bar u `per_app` sesiji: izbor aplikacija je obavezan; hint ispod: jedna
   aplikacija → "Goes to the <App> agent", više → "A coordinator plans it and the app
   agents do the steps".
4. Poruka sa koordinatorom (taskovi istog `batch_id`): prikazati kao jednu poruku —
   korisnikov tekst, sklopiv blok "Plan" sa koracima (id, aplikacija, kratko prompt,
   stanje: waiting / running / done / failed / skipped), ispod svakog koraka njegovi
   događaji i screenshotovi sklopljeni (postojeće komponente za događaje), pa konačan
   odgovor (merge) kao odgovor poruke. Red potrošnje (vrijeme, tokeni, context, cache)
   po koraku i zbir za poruku.
5. Linija "New agent conversation …" (unit o svježem startu) i dnevnik ostaju kako jesu.
6. `demo.rs`: demo sesija u `per_app` režimu sa dvije trake i jednom porukom sa
   koordinatorom (plan sa dva koraka), da se vidi u demo modu i u testovima.
7. Kittest (`crates/ui-egui/tests/sessions_screen.rs`, lažni daemon preko
   `craftcrew_ipc::Server`): prekidač šalje `sessions.set_mode`; chipovi traka se
   prikazuju i filtriraju; poruka sa planom prikazuje korake i konačan odgovor; prompt
   bar u `per_app` bez aplikacije ne šalje i pokazuje razlog.
8. Pogledati rezultat: pokrenuti aplikaciju sa `--control 7990`, poslati
   `{"id":1,"method":"ui.screenshot","params":{"path":"/tmp/craftcrew.png"}}` i pročitati
   PNG (demo sesija); popraviti ono što ne izgleda dobro.
9. `docs/GUIDE.md` 6.7: režim sesije, trake, koordinator, sa kratkim primjerom.

## Details
- Stil i komponente kao postojeći Sessions ekran i skica dizajna iz `AGENTS.md`
  (https://claude.ai/artifact/HN8PgRUxtcBiDSzCi9NHeB).
- Push događaji (`Push::Task`, `Push::Session`) već osvježavaju poruke; koraci se
  pridružuju poruci po `batch_id`.
- Pravila iz `AGENTS.md` (UI samo preko `craftcrew-proto` i `craftcrew-ipc`, sav tekst
  na engleskom, bez panike u isporučenom kodu); `cargo xtask ci` mora proći (na Linuxu
  `craftcrew-app` ne može da se izgradi, kittest u `craftcrew-ui-egui` može); commit na
  `main`, bez pusha.

## Out of scope
Backend (prethodni unitovi), Tasks ekran (taskovi koraka se tamo vide kao obični
taskovi), izmjena plana ruku prije izvršenja.

---
schema_version: 1
id: bd939a70-b823-40c6-9c1f-f37b6c7e3cc4
slug: auto-accept-auto-next-i-pregled-poslije-automatskog-prolaza
title: 'Auto-accept, Auto-next i pregled poslije automatskog prolaza'
order: 4
status: done
current_iteration: 1
unit_base: 7d1c79c5316dde56e69268fac1922179f41648af
git_base: 7d1c79c5316dde56e69268fac1922179f41648af
acceptance:
  - >-
    Auto-accept sam odobrava plan i uspješne faze; Auto-next sam pokreće
    sljedeću fazu poslije odobrenja; oba zajedno idu do kraja bez odluka
  - >-
    Config `sessions.auto_accept`/`sessions.auto_next`, nadjačavanje po poruci i
    `phases.set_auto` u toku projekta
  - >-
    Automatski prolaz staje na padu/otkazivanju, kvizu u fazi, promjeni
    zaključanog fajla i neispravnom izvještaju, s razlogom u `stopped_reason`
  - Approvals rizičnih akcija se nikad ne odobravaju automatski
  - >-
    Improve ili Decline već odobrene faze (i kad je projekat done) ponovo
    pokreće nju i samo njene zavisne faze; nezavisne ostaju
  - >-
    Automatski odobrene faze su označene i prebrojane u ProjectInfo; dvostruka
    odluka ne pokreće fazu dvaput
  - >-
    Integracioni testovi s fake-agent za sve gore; GUIDE opisuje tačna značenja;
    `cargo xtask ci` prolazi
priority: high
tags:
  - phases
  - daemon
  - auto
estimate: null
depends_on: []
checks: []
---

## Context
Korisnik često ne zna tačno šta hoće: tada želi da CraftCrew sam odobri plan i svaku
fazu i ide do kraja, a on sve pregleda na kraju — i da i dalje može popraviti ili
odbiti bilo koju fazu. Prethodni unit (daemon, `crates/daemon/src/phases.rs`, tabele
`projects`/`phases` sa kolonama `auto_accept`, `auto_next`) daje plan, faze i odluke;
ovaj unit dodaje automatske modove po uzoru na StepNotch i "kasni pregled".

## What to do
1. Značenje (napiši ga tačno ovako u `docs/GUIDE.md`):
   - **Auto-accept**: plan i svaka faza koja uspješno završi odobravaju se sami (kao
     Approve; zaključavanje heševima isto).
   - **Auto-next**: nakon odobrenja (ručnog ili automatskog) sljedeća faza kreće sama;
     bez njega čeka `phases.start_next`.
   - Oba: CraftCrew radi od plana do zadnje faze bez zaustavljanja.
2. Postavke: config `sessions.auto_accept = false`, `sessions.auto_next = false`
   (default za nove projekte, `crates/core/src/config.rs`, s `Kind::Bool` unosom kao
   `sessions.ask_first`); po poruci `SendParams.auto_accept/auto_next` nadjačava; u toku
   projekta nova metoda `phases.set_auto {session, auto_accept?, auto_next?}` (važi od
   sljedeće odluke; isključivanje Auto-accept zaustavlja na sljedećem izvještaju).
3. Automatsko zaustavljanje (projekat prelazi u `phase_review` i ne ide dalje, s
   razlogom u `ProjectInfo.stopped_reason`): faza `failed` ili otkazana; agent je u fazi
   postavio kviz (`craftcrew-questions` blok); izvještaj prijavljuje promjenu
   zaključanog fajla; izvještaj nedostaje ili je neispravan; plan nevažeći i poslije
   ispravke. Zahtjev za odobrenje rizične akcije (postojeći approvals) NE odobrava se
   automatski — task čeka kao i inače, Auto modovi ne zaobilaze approvals.
4. Uz Auto-accept, plan task se pokreće s uputstvom "do not ask questions; write your
   assumptions in plan.md" (kviz se ne prikazuje).
5. Kasni pregled: svaka automatski odobrena faza dobija oznaku `auto_approved = true`
   (kolona u `phases`) i ostaje pregledljiva. `phases.decide` na već odobrenoj fazi k
   (bilo kad, i kad je projekat `done`):
   - Improve → nova iteracija faze k; sve faze iz `craftcrew_proto::phases::dependents`
     postaju `stale` i nakon odobrenja k ponovo se pokreću redom (po trenutnim
     auto postavkama), svaka kao nova iteracija; nezavisne faze ostaju.
   - Decline → verzijski folderi faze k u `_declined/`, faza `declined`, zavisne
     `stale`; projekat čeka odluku za k (Improve) — zavisne se ne pokreću na
     odbijenoj osnovi.
   Zaključavanje: ponovno pokretanje faze k otključava samo nju i njene zavisne.
6. Projekat `done` kad su sve faze `approved` (ručno ili auto); `ProjectInfo` dobija
   `auto_approved_count` da UI kaže "4 phases approved automatically — review them".

## Details
- Nastavi koristiti fake-agent integracione testove (privremeni `CRAFTCREW_HOME`,
  `CRAFTCREW_WORKSPACE`): pun prolaz s oba moda (plan + 3 faze bez ijedne odluke);
  samo Auto-next (čeka odobrenje pa sam kreće); samo Auto-accept (odobri pa čeka
  start_next); zaustavljanje na padu, kvizu, zaključanom fajlu; approval rizične
  akcije ostaje na čekanju; Improve faze 2 od 4 nakon `done` ponovo pokreće 3 i 4 (kad
  zavise) a ne 1; Decline faze 2 ostavlja 3 i 4 `stale`.
- Redoslijed i stanja moraju biti idempotentni: dvostruki `phases.decide` za istu
  odluku ne pokreće fazu dvaput (provjera stanja u transakciji).
- Bez panike u isporučenom kodu.

## Out of scope
Osnovni tok plana i faza, migracija i IPC metode `phases.get/decide/start_next/cancel`
(prethodni unit); UI kontrole za modove (unit "Desktop aplikacija"); CLI zastavice i
MCP (unit "CLI i MCP").

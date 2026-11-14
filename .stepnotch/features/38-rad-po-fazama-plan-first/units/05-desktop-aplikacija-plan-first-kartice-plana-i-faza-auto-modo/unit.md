---
schema_version: 1
id: 9653efc8-9a15-4739-92cd-f667c1b70ac0
slug: desktop-aplikacija-plan-first-kartice-plana-i-faza-auto-modo
title: 'Desktop aplikacija — Plan first, kartice plana i faza, auto modovi'
order: 5
status: done
current_iteration: 1
unit_base: 503405c3d8742613aecabe8832f92e3ab3b9a98d
git_base: 503405c3d8742613aecabe8832f92e3ab3b9a98d
acceptance:
  - >-
    Prompt bar ima Plan first, Auto-accept i Auto-next s hover značenjem;
    vrijednosti idu u sessions.send; prijedlog za velike zahtjeve uključuje Plan
    first
  - >-
    Kartica plana prikazuje brief, faze, materijal koji fali i pretpostavke, s
    Approve plan / Improve / Decline
  - >-
    Traka faza prikazuje sva stanja (uključujući approved automatically i
    stale), prekidače auto modova i Cancel project
  - >-
    Kartica faze prikazuje Done, istaknut Not done, fajlove, sličice previewa i
    akcije; Improve traži komentar; automatski odobrene faze se i dalje mogu
    popraviti ili odbiti
  - >-
    Send postaje "Improve phase N" dok faza čeka odluku; razlog zaustavljanja i
    završni sažetak su vidljivi
  - >-
    egui_kittest testovi pokrivaju sve gore; screenshot preko `--control 7990`
    pregledan; `cargo xtask ci` prolazi
priority: normal
tags:
  - phases
  - ui
estimate: null
depends_on: []
checks: []
---

## Context
Daemon zna raditi po fazama (`phases.get/decide/start_next/cancel/set_auto`,
`SendParams.plan_first/auto_accept/auto_next`, `SessionInfo.project`). Desktop
aplikacija (`crates/ui-egui`, tanka: zavisi samo od `craftcrew-proto` i
`craftcrew-ipc`) to treba prikazati u Sessions ekranu. Postojeći uzori: prekidač
"Fresh start" u `prompt_bar.rs`, kartica "Plan · N steps" koordinatora i kviz
(`quiz.rs`) u `sessions_screen.rs`, sličice u `thumbs.rs`.

## What to do
1. Prompt bar (`crates/ui-egui/src/prompt_bar.rs`): prekidači **Plan first**,
   **Auto-accept**, **Auto-next** u redu s "Fresh start" (Auto-* aktivni samo uz Plan
   first; početne vrijednosti iz configa `sessions.auto_accept/auto_next`), s hover
   tekstom tačnog značenja. Šalju se u `sessions.send`. Prijedlog: kad je Plan first
   isključen, a prompt ima više od 40 riječi ili ide u ≥ 2 aplikacije, ispod polja
   diskretna linija "Big request — work in phases?" s dugmetom koje uključi Plan first.
2. Kartica plana u poruci: brief, faze (broj, naslov, aplikacije, deliverable, šta se
   pregleda), materijal koji fali, pretpostavke; dugmad **Approve plan**, **Improve**
   (otvara polje za komentar), **Decline**.
3. Traka faza na vrhu sesije: kružić po fazi (pending, running sa spinnerom, review,
   approved, approved automatically — druga ikona, declined, failed, stale), klik
   skroluje na fazu; desno prekidači Auto-accept/Auto-next (`phases.set_auto`) i
   **Cancel project**.
4. Kartica faze (za svaku iteraciju): sažetak, "Done", "**Not done**" (istaknuto),
   fajlovi (Show / Transfer to… kao u panelu fajlova), sličice previewa (klik otvara
   veliku sliku), napomene (npr. promijenjen zaključan fajl); dugmad **Approve**,
   **Improve** (komentar obavezan), **Decline**; kad je odobrena a Auto-next isključen:
   **Start next phase**. Na automatski odobrenoj fazi ista dugmad ostaju (kasni
   pregled), s natpisom "Approved automatically".
5. Kad projekat čeka odluku, Send u prompt baru postaje "Improve phase N" (tekst ide
   kao komentar Improve); kad je `stopped_reason` postavljen, iznad prompt bara traka
   s razlogom.
6. Po završetku: sažetak "N phases, M approved automatically — review them" s linkom
   na prvu automatski odobrenu fazu.
7. `egui_kittest` testovi u `crates/ui-egui/tests/` (novi `phases.rs`, po uzoru na
   `sessions_screen.rs`/`prompt_bar.rs`): prekidači i šta šalju; kartica plana i tri
   akcije; traka faza sa svim stanjima; kartica faze s Not done, sličicama i
   akcijama; Improve bez komentara onemogućen; kasni pregled automatski odobrene faze;
   Send kao "Improve phase N".
8. Pogledaj rezultat: pokreni aplikaciju s `--control 7990`, pošalji
   `{"id":1,"method":"ui.screenshot","params":{"path":"/tmp/craftcrew.png"}}` i pročitaj
   PNG (demo podaci u `demo.rs` treba da imaju projekat u fazama).

## Details
- UI ne sadrži logiku stanja: sve iz `SessionInfo.project` i akcije kao `Action`
  varijante koje šalju IPC metode.
- Tekstovi UI-ja na engleskom; boje i komponente iz `theme.rs`/`kit.rs`.
- Uska prozor: prekidači se prelamaju kao postojeći red modela/effort/permission.
- Bez panike.

## Out of scope
Daemon logika i auto modovi (prethodni unitovi); CLI i MCP; `## Phases` u skillovima.

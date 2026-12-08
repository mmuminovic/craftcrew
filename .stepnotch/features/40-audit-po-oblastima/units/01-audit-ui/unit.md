---
schema_version: 1
id: 337555b4-9f84-41c3-849b-dd315e00d9e9
slug: audit-ui
title: 'Audit: desktop aplikacija (UI/UX, egui)'
order: 1
status: done
current_iteration: 1
unit_base: b5652079f4eca08b15c9a569a2c4b54622ac5a69
git_base: b5652079f4eca08b15c9a569a2c4b54622ac5a69
acceptance:
  - >-
    Izvještaj `iterations/01/report.md` postoji i ima odjeljke Summary, What
    works well, Findings, Gaps toward the goal, Proposed tasks, Not verified
  - >-
    Svaki nalaz ima ID, težinu (critical/high/medium/low), tip i dokaz
    (`fajl:linija`, komanda i njen izlaz, ili screenshot)
  - >-
    Svaki predloženi task je samostalan: naslov, zašto, šta, fajlovi, kriteriji
    prihvatanja, veličina (S/M/L), zavisnosti
  - U repou nije mijenjano ništa osim izvještaja i statusa ovog taska
  - Svaki ekran je slikan ili je navedeno zašto nije
  - >-
    Izvještaj ima listu ekrana s ocjenom i listu onoga što fali za rad sa
    slikama i videom
priority: high
tags:
  - audit
  - ui
estimate: null
depends_on: []
checks: []
---

## Context
Desktop aplikacija je `crates/ui-egui` (L5: zavisi samo od `craftcrew-proto` i `craftcrew-ipc`) i `apps/craftcrew-app`.
Ekrani: Apps, Sessions, Tasks, Recipes, Transfer, Updates, Settings, Audit, History; uz njih prompt bar, kartice plana i
faza, kviz, izbor modela, glasa, templatea i dozvola. Korisnik je tražio audit "ove desktop aplikacije", pa je ovo glavna
oblast.

## What to do
1. Pročitaj `lib.rs`, `shell.rs`, `state.rs`, `kit.rs`, `theme.rs` i svaki ekran; zapiši kako ekran dobija podatke i šta
   radi kad daemon ne odgovara, kad je lista prazna i kad je dugačka.
2. Pokreni aplikaciju u demo modu i slikaj svaki ekran (vidi Details), pa pogledaj slike: raspored, poravnanja, odsječen
   tekst, kontrast, prazna stanja, greške, konzistentnost s `craft-ui` i sa skicom iz `AGENTS.md`.
3. UX: koliko koraka treba za tipičan posao (nova sesija → prompt → pregled rezultata → ispravka), tastatura, fokus, povratne
   informacije za duge poslove, poruke o greškama, što je sakriveno preduboko.
4. Šta fali za rad sa slikama i videom: pregled rezultata (galerija, veliki pregled, prije/poslije, verzije `v<K>`), pregled
   videa i zvuka, napredak dugog rendera, prevlačenje fajlova, stanje zavisnosti (ffmpeg…), mjesto za AI generisanje.
5. Pokrivenost `egui_kittest` testovima po ekranu i šta je nepokriveno.
6. Performanse: blokirajući IO ili IPC u UI niti, nepotrebni repaint, velike liste, učitavanje sličica (`thumbs.rs`).

## Details
- Fajlovi: `crates/ui-egui/src/*.rs`, `crates/ui-egui/tests/`, `apps/craftcrew-app/src/`.
- Pokretanje (ne diraj korisnikov `~/.craftcrew`): `CRAFTCREW_HOME=<scratchpad>/ui/h CRAFTCREW_WORKSPACE=<scratchpad>/ui/w
  cargo run -p craftcrew-app -- --demo --control 7991`; zatim na `127.0.0.1:7991` pošalji JSON liniju
  `{"id":1,"method":"ui.screenshot","params":{"path":"<scratchpad>/ui/shots/<ekran>.png"}}` i pročitaj PNG. Kako se mijenja
  ekran kroz kontrolni kanal piše u `crates/ui-egui/src/control.rs`. Ako je ekran Maca zaključan, `ui.screenshot` vraća
  "no frame was presented": zapiši to u Not verified i osloni se na kittest snimke.
- Putanja `CRAFTCREW_HOME` mora biti kratka (socket ≤ 103 bajta). Na kraju ugasi samo proces koji si ti pokrenuo.
- `cargo` dijeli `target` s drugima; build može čekati na zaključavanje.

## Out of scope
Logika daemona, agenata i aplikacija (drugi audit taskovi). Ovdje samo ono što korisnik vidi i dira.

## Izvještaj
`iterations/01/report.md`, na engleskom, najviše oko 400 linija, s ovim odjeljcima:
- `## Summary` — 5 do 10 rečenica: stanje oblasti i najvažnije.
- `## What works well` — kratko, da se dobro ne pokvari.
- `## Findings` — tabela `| ID | Severity | Type | Where | What is wrong | Suggested fix | Size |`; ID s prefiksom oblasti
  (`UI-01`…), Type: bug / gap / ux / debt / security / perf / docs.
- `## Gaps toward the goal` — šta ovoj oblasti fali do cilja plana (kompletno editovanje slika, editovanje videa, AI kreiranje
  slika i videa kroz Claude, Codex i Antigravity).
- `## Proposed tasks` — poredani po vrijednosti; svaki: naslov, zašto, šta tačno, fajlovi koje dira, kriteriji prihvatanja,
  veličina, zavisnosti, i s čim može ići paralelno.
- `## Not verified` — šta nisi mogao provjeriti i zašto.

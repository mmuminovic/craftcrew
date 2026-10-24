---
schema_version: 1
id: ecf37c0d-3eee-4bcb-9578-11f4269aa9a9
slug: zatvorena-konekcija-bez-id-greske
title: 'Klijent kanala: greška bez id-a pa zatvaranje = zatvorena konekcija'
order: 1
status: done
current_iteration: 1
unit_base: fdb8517abf4122a8ba4caec4d1aa442015024614
git_base: fdb8517abf4122a8ba4caec4d1aa442015024614
acceptance:
  - >-
    Kad aplikacija pošalje liniju `{"ok": false, "error": …}` bez `id` (ili s
    `id: null`) i zatim zatvori konekciju, `ControlClient` to prije slanja
    sljedećeg zahtjeva prepoznaje kao zatvorenu konekciju i šalje zahtjev odmah
    na novu konekciju, bez prvog neuspjelog pokušaja i bez ponavljanja u
    daemon-u
  - >-
    Test s `fake-craft` (ili lokalnim `TcpListener`-om u testu) koji oponaša
    LightCraft 0.12+: posle neaktivnosti pošalje grešku bez id-a, zatvori
    konekciju; sljedeći poziv uspijeva iz prvog pokušaja, a brojač konekcija
    (`connections`) poraste za tačno 1
  - >-
    Greška bez id-a koja stigne dok čekamo odgovor na poslat zahtjev (granica
    broja konekcija, predugačka linija) i dalje daje `ControlError::NotSent`,
    kao danas; postojeći testovi `control.rs` prolaze
  - >-
    Linija koja nije greška bez id-a (npr. zakašnjeli odgovor s tuđim `id`) ne
    proglašava konekciju zatvorenom ako je aplikacija nije zatvorila
  - >-
    `catalog.rs` se ne mijenja zbog LightCraft-a (`closes_idle` ostaje kakav
    jeste); doc-komentar na vrhu `control.rs` i § How CraftCrew sends requests u
    `docs/APPS.md` opisuju novo ponašanje
  - '`cargo xtask ci` i `cargo xtask check-windows` prolaze'
priority: normal
tags:
  - craft
  - control-channel
estimate: null
depends_on: []
checks: []
---

## Context
CraftCrew drži jednu TCP konekciju po aplikaciji prema njenom kontrolnom kanalu
(`crates/craft/src/control.rs`, `ControlClient`). Prije svakog slanja provjerava da li je
aplikacija zatvorila konekciju (`peer_closed`, oko reda 267): neblokirajući `peek` jednog bajta;
`Ok(0)` znači zatvoreno, bilo kakvi podaci znače „živo“.

**LightCraft od 0.12.0** (instalirano je 0.13.0) zatvara konekciju posle **5 minuta** bez
dolaznih bajtova. Prije zatvaranja pošalje jednu liniju bez `id`:
`{"ok": false, "error": "control connection idle read timed out; closing the connection"}`
(izvor: `storytold/lightcraft` v0.13.0, `apps/lightcraft/src/control_server.rs`, `IDLE_TIMEOUT =
5*60 s`; `docs/control-protocol.md` § iza „Requests time out“: „Reconnect before sending another
request after an idle close“).

Šta se danas desi: `peek` vidi bajtove te linije → `peer_closed` vraća `false` → zahtjev se piše u
već zatvoren socket → `read_reply` pročita staru grešku bez id-a → `Reply::Refused` →
`ControlError::NotSent` → daemon ponavlja zahtjev jednom na novoj konekciji. Radi, ali svaki poziv
posle pauze duže od 5 min prvo propadne, a log dobija lažnu grešku. Isto ponašanje može uvesti bilo
koja buduća verzija bilo koje aplikacije; cilj je da klijent to podnese **sam, bez novog unosa u
`catalog.rs`** (feature: nove verzije bez ručnog dopisivanja).

## What to do
1. U `control.rs` proširi provjeru prije slanja: ako u baferu čitača (`Conn.reader`, `BufReader`)
   ili u socketu čekaju podaci **prije nego što smo išta poslali**, pročitaj ih bez blokiranja.
   - Kompletna linija koja je greška bez `id` / s `id: null` → aplikacija je odustala od
     konekcije: odbaci konekciju (`self.conn = None`) i otvori novu. Logiraj na `debug`/`info`
     („<App> closed the idle connection: <error>“), ne kao upozorenje.
   - Linija s nekim `id` (zakašnjeli odgovor na raniji zahtjev koji je istekao, vidi
     `MaybeApplied … "no reply"` granu u `exchange`) → preskoči je, kao i danas u `read_reply`.
   - EOF posle tih linija → zatvoreno (kao danas `Ok(0)`).
   - Nepotpuna linija → ostavi je; ne blokiraj.
2. Pazi da `BufReader` možda već drži bajtove koje `peek` na `TcpStream` ne vidi; provjeri
   `reader.buffer()` prije socketa.
3. Neblokirajući režim uvijek vrati na blokirajući (kao `peer_closed` danas), i kad čitanje
   vrati grešku.
4. Testovi u `control.rs` (`#[cfg(test)]`) sa `TcpListener::bind("127.0.0.1:0")` u niti koja
   oponaša aplikaciju:
   - odgovori na prvi zahtjev, pa pošalji grešku bez id-a i zatvori → drugi `call` uspijeva iz
     prvog pokušaja na novoj konekciji, `connections` == 2;
   - greška bez id-a kao odgovor na poslat zahtjev (granica konekcija) → i dalje `NotSent`;
   - zakašnjeli odgovor s drugim id-om na živoj konekciji → konekcija se ne mijenja.
   Ako je zgodnije, dodaj `fake-craft` opciju (`crates/testkit`) za „idle close posle N ms“ i
   koristi je u testu daemon-a; nije obavezno.
5. Ažuriraj doc-komentar na vrhu `control.rs` (red 13 danas kaže „PhotoCraft does after 30 s idle“)
   i `docs/APPS.md` § How CraftCrew sends requests (stavka „before sending it checks…“) i
   § Connection limits / tačku 2 u § Where the code differs (danas: „holds only for PhotoCraft“):
   LightCraft 0.12+ zatvara posle 5 min i šalje grešku bez id-a.

## Details
- Ključni tipovi: `Conn { reader: BufReader<TcpStream>, writer: TcpStream, last_used }`,
  `Reply::{Ok, Err, Refused}`, `ReadError`, `ControlError::{NotSent, MaybeApplied, AppError}`.
- `IDLE_RECONNECT` (25 s) i `closes_idle` ostaju za PhotoCraft i FigCraft (oni zatvaraju bez
  ikakve poruke ili ranije); ne uklanjaj ih.
- Zabranjeni `unwrap`/`expect`/`panic!` izvan testova; `unsafe` zabranjen. Indeksiraj sa `.get()`.
- Windows: kod mora proći `cargo xtask check-windows` (neblokirajući `peek`/`read` postoje i tamo).
- Testovi ne diraju prave aplikacije ni pretplatu (`AGENTS.md`).

## Out of scope
- Provjera kanala posle ažuriranja i povlačenje komandi posle instalacije (jedinica 03).
- Mijenjanje `catalog.rs` ili vremena `IDLE_RECONNECT`.
- Ostale izmjene `docs/APPS.md` za nove verzije (jedinica 05) — ovdje samo rečenice o konekcijama.

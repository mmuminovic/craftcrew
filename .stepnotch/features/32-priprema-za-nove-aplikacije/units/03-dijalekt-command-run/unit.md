---
schema_version: 1
id: 5725fa8a-8153-4bc1-a94f-7b4ae1ac77b6
slug: dijalekt-command-run
title: 'Dijalekt kanala command.run (TextureCraft, MaterialCraft)'
order: 3
status: done
current_iteration: 1
unit_base: 7d5c86be9dfbdb4533ecdb6a41e62fa9885cc682
git_base: 7d5c86be9dfbdb4533ecdb6a41e62fa9885cc682
acceptance:
  - >-
    Katalog ima `dialect` (Engine / CommandRun); za CommandRun klijent šalje
    `command.run {id, params}` umjesto `engine.execute {command, params}` i
    `command.list` umjesto `engine.commands`, a ostatak CraftCrew-a (hub,
    adapteri, capabilities, policy) i dalje govori `engine.execute`
  - >-
    `ui.screenshot` koji vraća samo base64 (bez `path` parametra) CraftCrew sam
    upisuje u fajl tamo gdje bi ga upisala aplikacija; `app_screenshot` radi
    isto za oba dijalekta
  - >-
    `fake-craft` ima CommandRun način i testovi pokrivaju execute, listu
    komandi, screenshot i grešku nepoznate metode
  - '`cargo xtask ci` prolazi'
priority: high
tags:
  - apps
  - control-channel
estimate: null
depends_on: []
checks:
  - cargo xtask ci
---

## Context
TextureCraft 0.4.0 i MaterialCraft 0.2.0 (`.stepnotch/research/texturecraft/facts.md`, `.../materialcraft/facts.md`
§ 2–3) nemaju `engine.execute` ni `engine.commands`: komande idu kroz `command.run {id, params}`, spisak kroz
`command.list {filter?}`. Ostale metode: `ping`, `session.inspect`, `ui.inspect`, `ui.menu.list`, `ui.menu.invoke`,
`ui.set`, `ui.input`, `view.screenshot`, `ui.screenshot` (bez parametara, vraća base64), `ui.resize`. Nema
`app.open/save/export`. Odgovori su isti oblik `{id, ok, result|error}`.

## What to do
1. `crates/craft/src/catalog.rs`: `pub enum Dialect { Engine, CommandRun }`, polje `dialect` (svih osam postojećih: Engine).
2. `crates/craft/src/control.rs`: prevod na jednom mjestu (u `call`/`exchange`): `engine.execute {command, params}` →
   `command.run {id: command, params}`; `engine.commands {filter?}` → `command.list {filter?}`. Odgovor `command.list`
   pretvoriti u oblik koji `capabilities::parse` već čita (pogledati `.stepnotch/research/texturecraft/commands.json`).
3. Screenshot (`crates/daemon/src/app_calls.rs` oko 230–270): kad aplikacija ne prima `path`, dekodirati base64
   (`control::base64_decode`) i upisati PNG.
4. `fake-craft`: dijalekt CommandRun (opcija ili fixture-zavisno ponašanje).
5. `docs/APPS.md` › Common protocol: tabela metoda dobija red/napomenu za CommandRun.

## Details
- Pravila iz `AGENTS.md`: kod ArtCraft aplikacija se ne mijenja; bez API-ja; bez `unwrap`/`expect`/
  `panic!`/`unreachable!` u isporučenom kodu (`?`, `let … else`, `.get()`); `unsafe` zabranjen; sav kod,
  komentari, UI i CLI tekst na engleskom; UI (`craftcrew-ui-egui`) zavisi samo od `craftcrew-proto` i
  `craftcrew-ipc`; `mv`/`cp` su interaktivni aliasi — `/bin/mv -f`, `/bin/cp -f`.
- Testovi ne koriste pretplatu i ne diraju prave aplikacije: `fake-agent`, `fake-craft` iz
  `craftcrew-testkit`, `CRAFTCREW_HOME`/`CRAFTCREW_WORKSPACE` u privremenim folderima. GUI aplikacije iz
  `/Applications` se u ovom unitu **ne pokreću**; smije se pokrenuti samo zvanični `<app>-cli` headless sa
  `HOME` i profilom u privremenom folderu.
- Repoi aplikacija se samo čitaju (plitki klon na tagu izdanja u privremeni folder, npr.
  `git clone --depth 1 --branch v<ver> https://github.com/<owner>/<app>`); nikad `cargo` u njima.
- Na kraju `cargo xtask ci` mora proći (ovaj Mac). Grana `new-artcraft-apps`; commit i push radi
  StepNotch (autoCommit/autoPush).
- WAIT_METHODS u `control.rs:42` i jobs logika ostaju za Engine; CommandRun nema jobove (bake/export rade sinhrono
  do 120 s — reply timeout za ove aplikacije postaviti na ≥ 120 s ako je potrebno).

## Out of scope
Unosi TextureCraft/MaterialCraft u katalog (feature 34).

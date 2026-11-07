---
schema_version: 1
id: aed4e604-5a89-4ba8-bdaf-3d5067835a67
slug: aplikacije-koje-rade-headless-pdfcraft
title: Aplikacije koje agent koristi headless (PdfCraft)
order: 4
status: done
current_iteration: 1
unit_base: 8594254e05d12b4bc1a8428d2a83dfd995e8d3b4
git_base: 8594254e05d12b4bc1a8428d2a83dfd995e8d3b4
acceptance:
  - >-
    Katalog može označiti aplikaciju čiji desktop kanal nije za agente (`work:
    Headless`): CraftCrew za nju ne pokreće prozor kad agent radi, nego zvanični
    `<app>-cli mcp` headless, ograničen na folder zadatka/sesije i folder
    razmjene (`--automation-read-root`/`--automation-write-root`)
  - >-
    Hub (`craftcrew mcp --task`) daje agentu alate tog headless servera sa istom
    politikom dozvola, odobrenjima i auditom kao ostale zvanične alate; jedan
    proces po zadatku (ne dijeli se među zadacima jer su korijeni različiti);
    proces se gasi kad se zadatak završi
  - >-
    `apps_list` / `apps.list` i ekran Aplikacije kažu za takvu aplikaciju da
    radi bez prozora (stanje „Ready (headless)“ kad je CLI instaliran, inače
    „CLI missing“), a pokretanje/gašenje prozora za nju nije uslov za rad
  - >-
    `craftcrew app <app> commands` i `capabilities` rade preko headless liste
    (`HeadlessList`) i za takvu aplikaciju
  - >-
    Testovi sa lažnim headless MCP serverom (testkit) pokrivaju: alati se vide,
    poziv prolazi kroz politiku, korijeni su folder zadatka, proces se gasi
  - '`cargo xtask ci` prolazi'
priority: high
tags:
  - apps
  - mcp
  - headless
estimate: null
depends_on: []
checks:
  - cargo xtask ci
---

## Context
PdfCraft 0.19.0 (`.stepnotch/research/pdfcraft/facts.md`): desktop kanal se pali sa `--control <file>` (aplikacija sama
bira nasumičan port i u fajl piše `{port, token, pid}`), govori **JSON-RPC 2.0**, ima samo `ui.*` metode, a Save As,
izvoz i spajanje otvaraju sistemski prozor koji agent ne može da popuni. `pdfcraft-cli mcp` ne može da se spoji na
pokrenutu aplikaciju (`--connect` je nepoznata opcija). Sav stvarni rad sa PDF-om (195 alata: `doc_open`, `doc_create`,
`doc_save {path}`, `doc_export_images`, `doc_export_office`, `page_insert_file`, `page_add_image`, …) radi samo headless,
ograničen sa `--automation-read-root`/`--automation-write-root` (samo flagovi). Zato PdfCraft u CraftCrew-u radi kao
**headless aplikacija**: agent radi na fajlovima u folderu zadatka, a gotov PDF korisnik otvara sam.

## What to do
1. `crates/craft/src/catalog.rs`: `work: Work::{Window, Headless}` (svih osam postojećih: Window).
2. Daemon: za Headless aplikaciju `official` server se pravi **po zadatku**: `<cli> mcp --automation-read-root <task dir>
   --automation-read-root <exchange> --automation-write-root <task dir>` (provjeriti u `pdfcraft-cli mcp --help` da li
   flag smije da se ponovi; ako ne, samo folder zadatka), `HOME` i profil iz izolovanog foldera CraftCrew-a; nema
   `--connect`. Pogledati kako hub danas spaja zvanične alate (`crates/core/src/hub.rs`, `crates/daemon/src/official.rs`,
   `apps/craftcrew/src/mcp_bridge.rs`) i dodati granu.
3. Politika: alati se klasifikuju kao danas (`capabilities::classify_tool`); za PdfCraft dodati listu rizičnih alata
   u feature 33 — ovdje samo mehanizam.
4. Status: `AppStatus` (proto `ipc.rs`) dobija način da kaže „headless“ (novo stanje ili polje); UI kartica to prikazuje
   kratko (tekst + bez dugmeta Start), CLI `craftcrew app` isto.
5. `crates/testkit`: lažni headless MCP server (može biti `fake-craft` u MCP načinu, `crates/testkit/src/fake_craft/mcp.rs`).
6. `docs/ARCHITECTURE.md` (dijagram i „How CraftCrew talks to the ArtCraft apps“) i `docs/APPS.md` (How CraftCrew forwards
   the official MCP): novi način.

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
- Desktop PdfCraft se ne pokreće za agente; ako korisnik ručno otvori PdfCraft, CraftCrew ga samo prikazuje kao
  pokrenut (bez kanala) — ne nudi „Restart with channel“ za Headless aplikaciju.

## Out of scope
Unos PdfCraft u katalog i njegove rizične komande (feature 33, unit PdfCraft).

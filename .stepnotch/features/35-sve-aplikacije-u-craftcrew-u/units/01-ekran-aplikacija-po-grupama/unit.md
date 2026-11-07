---
schema_version: 1
id: 9741fcff-4e48-40a3-acb6-1679931d349d
slug: ekran-aplikacija-po-grupama
title: Ekran Aplikacije i izbor aplikacija po grupama
order: 1
status: done
current_iteration: 1
unit_base: 0a9f3e75084583e3602e152b8ba246127bba60d4
git_base: 0a9f3e75084583e3602e152b8ba246127bba60d4
acceptance:
  - >-
    Ekran Aplikacije prikazuje kartice po grupama (`CraftApp::group()`), sa
    naslovom grupe i brojem instaliranih/pokrenutih; filter iznad ima i izbor
    grupe; redoslijed u grupi = redoslijed kataloga
  - >-
    Izbor aplikacija u prompt baru (i svuda gdje se biraju aplikacije: sesije,
    recepti) je grupisan i ostaje upotrebljiv sa 16 aplikacija (bez vodoravnog
    skrolovanja; pretraga ili grupe)
  - >-
    Headless aplikacija (PdfCraft) ima jasnu karticu: „Works without a window“,
    bez dugmeta Start/Restart, sa stanjem CLI-ja
  - >-
    `egui_kittest` testovi pokrivaju grupe i headless karticu; snimak ekrana
    pravog prozora (`--control 7990`, `ui.screenshot`) je pogledan i opisan u
    izvještaju
  - '`cargo xtask ci` prolazi'
priority: normal
tags:
  - ui
  - apps
estimate: null
depends_on: []
checks:
  - cargo xtask ci
---

## Context
Posle featurea 32–34 CraftCrew ima 16 aplikacija u četiri grupe. Ekran Aplikacije (`crates/ui-egui/src/apps_screen.rs`, mreža
kartica, 4 kolone na širokom prozoru) i prompt bar (`crates/ui-egui/src/prompt_bar.rs` ili gdje je izbor aplikacija — `git grep
-n "CraftApp::ALL" crates/ui-egui`) su pravljeni za osam. Skica dizajna: https://claude.ai/artifact/HN8PgRUxtcBiDSzCi9NHeB
(`craftcrew-redesign.fig` › `02-apps`).

## What to do
1. `apps_screen.rs`: sekcije po grupi (naslov, broj „3 of 4 installed · 1 running“), filter grupe pored postojećeg filtera,
   prazna grupa se ne prikazuje kad filter „Installed“ ne nađe ništa u njoj.
2. Prompt bar / izbor aplikacija: grupisan meni ili čipovi po grupama, pretraga po imenu; `all apps` i dalje radi.
3. Headless kartica (stanje iz featurea 32 unit 4).
4. Slova i boje novih aplikacija su već dodani u njihovim unitima — provjeriti da su različite i čitljive u svijetloj i tamnoj temi.
5. Pokrenuti `cargo run -p craftcrew-app -- --control 7990`, poslati
   `{"id":1,"method":"ui.screenshot","params":{"path":"/tmp/craftcrew.png"}}` (npr. `nc 127.0.0.1 7990`), pogledati PNG (Read
   tool) za Apps ekran u širokom i uskom prozoru, popraviti šta ne valja; aplikaciju zatvoriti na kraju. (CraftCrew-ova aplikacija
   smije da se pokrene; ArtCraft aplikacije ne.)
6. Testovi u `crates/ui-egui/tests/apps_screen.rs`, `prompt_bar.rs`.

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

## Out of scope
Skillovi (feature 36); promjene daemon-a osim onoga što UI-ju treba kroz `craftcrew-proto`.

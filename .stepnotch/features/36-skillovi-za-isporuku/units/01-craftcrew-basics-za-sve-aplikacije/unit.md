---
schema_version: 1
id: 70cd6818-a3e3-4983-8994-4478d387154a
slug: craftcrew-basics-za-sve-aplikacije
title: 'craftcrew-basics: koja aplikacija za šta'
order: 1
status: done
current_iteration: 1
unit_base: 979dcf885c8b5a5a9eea64f0f978e207199fb90b
git_base: 979dcf885c8b5a5a9eea64f0f978e207199fb90b
acceptance:
  - >-
    `skills/craftcrew-basics/SKILL.md` nabraja svih 16 aplikacija u
    `description` i ima tabelu „which app for which deliverable“ (zadatak →
    aplikacija → nativni format → izvozni formati), uključujući headless
    PdfCraft
  - >-
    Novi `skills/craftcrew-basics/reference.md`: formati koje svaka aplikacija
    čita i piše i najkraći put između aplikacija (npr. GridCraft tabela →
    DeckCraft; DeckCraft → PDF → PdfCraft; SolidCraft → OBJ/GLB → TextureCraft →
    PNG → PhotoCraft) uz `transfer` gdje adapter postoji
  - >-
    Pravila za predaju: verzije `-v1`, nikad pisanje preko fajla, putanje uvijek
    zadate (komande bez putanje otvaraju dijalog koji blokira kanal), headless
    aplikacije rade samo u folderu zadatka
  - '`cargo xtask ci` prolazi'
priority: normal
tags:
  - skills
estimate: null
depends_on: []
checks:
  - cargo xtask ci
---

## Context
`craftcrew-basics` danas zna za osam aplikacija; svaki agent ga dobija. Posle featurea 33–34 agent mora da zna za DeckCraft, GridCraft, WordCraft, PdfCraft, CADCraft, SolidCraft, TextureCraft i MaterialCraft i kada koju da izabere.

## What to do
1. Proširiti SKILL.md (ostaje kratak: koraci + tabela). 2. `reference.md` sa matricom formata i putevima. 3. Test u `skills.rs` (ako postoji provjera da `reference.md` ima link iz SKILL.md).

## Details
- Format skilla (`skills/README.md`): YAML frontmatter `name` (= ime foldera) i `description` (≤ 1024 znaka, šta radi i
  **kada ga koristiti**), jedan red svako; zatim „When to use“, koraci, provjera kvaliteta, imena fajlova
  (`<project>_<what>_<size>.<ext>`), šta reći u sažetku. Bez skripti i drugih programa; samo CraftCrew alati (`apps_list`,
  `app_commands`, `app_execute`, `app_inspect`, `app_screenshot`, `app_ui`, `app_call`, `transfer`, `workspace_info`, `narrate`,
  `narration_voices`) i zvanični alati aplikacija.
- Dodati u `crates/core/src/skills.rs` `BUILTIN` (i `COMPANIONS` kad pravi vizuelni rezultat sa tekstom → `typography`);
  postojeći testovi (`cargo test -p craftcrew-core skills`, `cargo test -p craftcrew --test skills`) provjeravaju frontmatter i alate.
- Činjenice o aplikacijama: `docs/APPS.md` (poglavlja novih aplikacija iz featurea 33–34) i `.stepnotch/research/<app>/facts.md`
  § 5, 8, 9 (komande, fontovi, upotreba za isporuku, zamke). Ne izmišljati komande; gdje nešto ne postoji (npr. GridCraft nema
  izvoz grafikona u PNG, PdfCraft novi tekst samo zapadnoevropski znakovi), skill to kaže i daje zaobilazni put kroz drugu aplikaciju.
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
Drugi skillovi ovog featurea (svaki ima svoj unit); kod aplikacija i CraftCrew-a osim `skills.rs` i testova skillova.

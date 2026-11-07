---
schema_version: 1
id: 68c030a7-7826-4a48-b260-78180fde8ca9
slug: skill-data-report
title: Skill data-report (GridCraft)
order: 4
status: done
current_iteration: 1
unit_base: c59424490cb301f1b6b10e92f1e4e2cdfb9dfd59
git_base: c59424490cb301f1b6b10e92f1e4e2cdfb9dfd59
acceptance:
  - >-
    `skills/data-report/SKILL.md` + `reference.md`: podaci u GridCraft-u (uvoz
    CSV/JSON `data.getData`, tabela, formule, provjera ukupnih zbirova),
    grafikon (`insert.chart`), stranica za štampu (`pageLayout.*`, `printArea`),
    izvoz `.xlsx` + `.csv` + `.pdf`
  - >-
    Skill kaže da GridCraft nema izvoz grafikona u PNG i daje put: isti grafikon
    u DeckCraft-u/WordCraft-u iz podataka (njihovi `insert.chart`), ili PDF
    stranica → PdfCraft `doc_export_images`; brojevi u tekstu sažetka moraju da
    se slažu sa tabelom
  - U `BUILTIN` (i `COMPANIONS` sa `typography` ako pravi vizuelne izvoze)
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
Izvještaji (KPI, budžet, cjenovnik, rezultati kampanje) traže tačne brojeve i grafikone; GridCraft (feature 33) to može, sa zamkama iz `.stepnotch/research/gridcraft/facts.md` § 9.

## What to do
1. SKILL.md. 2. reference.md: koji grafikon za koje pitanje, formatiranje brojeva/valuta/datuma, provjere (zbir, prazne ćelije, `#REF!`), PDF sa 14 standardnih fontova (brend fontovi ne prolaze). 3. `skills.rs`.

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

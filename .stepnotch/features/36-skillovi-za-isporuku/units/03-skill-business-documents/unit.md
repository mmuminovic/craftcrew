---
schema_version: 1
id: a80240e5-8672-4ac8-ab44-703605bcd8c0
slug: skill-business-documents
title: Skill business-documents (WordCraft → PDF)
order: 3
status: done
current_iteration: 1
unit_base: 84b0745319bf9d2faaeea29d64c6c6078ea40711
git_base: 84b0745319bf9d2faaeea29d64c6c6078ea40711
acceptance:
  - >-
    `skills/business-documents/SKILL.md` + `reference.md`: ponuda, brief, case
    study, one-pager, izvještaj, pismo — struktura svakog, stilovi naslova
    umjesto ručnog formatiranja, sadržaj, zaglavlje/podnožje, slike i tabele u
    WordCraft-u
  - >-
    Predaja: `.docx` + `.pdf` (`file.exportPdf`), po potrebi PNG prve strane
    (`file.exportPng`) za pregled; provjera stranica screenshotom/renderom,
    pravopisa (`review.*`/proof komande ako postoje), fontova; kad je dokument
    više dizajn nego tekst → DesignCraft (skill to kaže)
  - U `BUILTIN` i `COMPANIONS` (`typography`)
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
WordCraft (feature 33) daje DOCX/PDF dokumente; agentu treba način kako da napravi uredan poslovni dokument i preda ga u formatima koje klijent očekuje.

## What to do
1. SKILL.md. 2. reference.md: strukture dokumenata, tipografska skala za A4/Letter, margine, pravila za tabele i slike, šta ide u PDF metapodatke. 3. `skills.rs`.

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

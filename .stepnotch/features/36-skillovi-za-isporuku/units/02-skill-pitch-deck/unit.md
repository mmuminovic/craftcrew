---
schema_version: 1
id: dfb8e15c-9d15-4350-a06e-e23376e66604
slug: skill-pitch-deck
title: Skill pitch-deck (DeckCraft)
order: 2
status: done
current_iteration: 1
unit_base: 47e735ee2a59d7fd2f4d22f06cf8103a3f71dfcd
git_base: 47e735ee2a59d7fd2f4d22f06cf8103a3f71dfcd
acceptance:
  - >-
    `skills/pitch-deck/SKILL.md` + `reference.md`: od briefa do prezentacije u
    DeckCraft-u — struktura (problem, rješenje, proizvod, tržište, model,
    traction, tim, poziv), 1 poruka po slajdu, raspored, slike iz
    PhotoCraft/VectorCraft/FigCraft, grafikoni (DeckCraft-ov `insert.chart` ili
    GridCraft podaci), bilješke govornika
  - >-
    Predaja: `.deckcraft` + `.pptx` + `.pdf` (i PNG slajdova za društvene mreže
    po potrebi) sa `file.export`; provjera: `app_screenshot`/`file.render`
    svakog slajda, nedostajući fontovi iz `file.open` (`missingFonts`),
    čitljivost (minimalne veličine iz `typography`)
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
Prezentacija je najčešća isporuka agencije i produktnog tima; DeckCraft (feature 33) je ima, ali agent ne zna kako izgleda dobar deck niti kako ga predati.

## What to do
1. SKILL.md (koraci, checklist). 2. reference.md: šabloni dekova (pitch, quarterly, case study, webinar), veličine (16:9 1920×1080 → `size` u pt), pravila teksta po slajdu, izvozne opcije (`layout: notes|handouts`, `perPage`). 3. `skills.rs`.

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

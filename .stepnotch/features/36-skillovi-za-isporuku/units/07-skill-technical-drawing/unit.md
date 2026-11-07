---
schema_version: 1
id: 9fbd2659-5dd2-4706-8a5d-1a5475d082ec
slug: skill-technical-drawing
title: Skill technical-drawing (CADCraft)
order: 7
status: done
current_iteration: 1
unit_base: a069138cba26d0057da8fbf6221c0ea19c39ee97
git_base: a069138cba26d0057da8fbf6221c0ea19c39ee97
acceptance:
  - >-
    `skills/technical-drawing/SKILL.md` + `reference.md`: tehnički crtež u
    CADCraft-u — jedinice (`metric:true`), slojevi, linije i kote, tekst stilovi
    (font koji postoji; nema komande za listu fontova), okvir i sastavnica,
    layout za štampu
  - >-
    Primjeri isporuke: tlocrt prostora/štanda, crtež dijela sa kotama (iz
    SolidCraft modela gdje ima smisla), dieline ambalaže (rezne/pregibne linije
    na posebnim slojevima) → PDF + DXF/DWG (+ SVG ako CADCraft izvozi) za
    štampariju
  - >-
    Provjera: mjera 1:1, zatvorene konture za rez, render sa bijelom pozadinom
    (`background:"white"`); AutoLISP i skripte samo uz odobrenje; u `BUILTIN` i
    `COMPANIONS` (`typography`)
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
CADCraft (feature 34) daje precizne crteže koje VectorCraft ne može (kote, mjerilo, DXF za mašine i štampariju).

## What to do
1. SKILL.md. 2. reference.md: standardne debljine linija, veličine papira, slojevi za dieline, kotiranje. 3. `skills.rs`.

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

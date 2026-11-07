---
schema_version: 1
id: bdf530b5-c9c1-4feb-ad58-8437ccc770ac
slug: skill-pdf-delivery
title: Skill pdf-delivery (PdfCraft)
order: 5
status: done
current_iteration: 1
unit_base: 095b3549942a84f57f9fd7fe64fa371e90bbc4b3
git_base: 095b3549942a84f57f9fd7fe64fa371e90bbc4b3
acceptance:
  - >-
    `skills/pdf-delivery/SKILL.md` + `reference.md`: završni PDF u PdfCraft-u
    (headless): spajanje (`doc_combine`, `page_insert_file`), redoslijed i
    rotacija stranica, bookmarks, metapodaci (naslov, autor), brojevi
    stranica/zaglavlja ako postoje, smanjenje veličine, zaštita lozinkom samo na
    zahtjev, `doc_save` u novu verziju
  - >-
    Provjera prije predaje: broj stranica, render stranica u PNG
    (`doc_export_images`/`page_render`) i pregled, fontovi ugrađeni, linkovi;
    ograničenje novog teksta (samo zapadnoevropski znakovi u
    Helvetici/Times/Courier) i zaobilazni put (tekst u izvornoj aplikaciji)
  - U `BUILTIN`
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
Gotovo svaka isporuka završava kao PDF (prezentacija, ponuda, katalog, crtež). PdfCraft (feature 33) radi headless u folderu zadatka.

## What to do
1. SKILL.md. 2. reference.md: checklist za print i za ekran, PDF/A ako postoji, imenovanje, veličine. 3. `skills.rs`.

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

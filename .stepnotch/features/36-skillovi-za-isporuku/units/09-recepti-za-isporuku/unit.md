---
schema_version: 1
id: 5b2e86cc-f936-4bdc-92fe-18ab969d3fa9
slug: recepti-za-isporuku
title: 'Recepti za isporuku (deck, izvještaj, ponuda, 3D proizvod)'
order: 9
status: done
current_iteration: 2
unit_base: 57c35bce609a15193801614b748ef2b6a18b0acd
git_base: 57c35bce609a15193801614b748ef2b6a18b0acd
acceptance:
  - >-
    Novi ugrađeni recepti u `recipes/` i `craftcrew_recipes::catalog::BUILTIN`:
    `pitch-deck` (DeckCraft + pdf-delivery), `report-pack` (GridCraft →
    DeckCraft/WordCraft → PdfCraft), `proposal-pdf` (WordCraft → PdfCraft),
    `product-render` (SolidCraft → TextureCraft → PhotoCraft); svaki kaže agentu
    koji skill da prati, ali radi i bez njega
  - >-
    Svaki recept prolazi `craftcrew recipe show` / `--dry-run` bez grešaka;
    korak čija aplikacija nije instalirana se preskače (kao danas); testovi u
    `crates/recipes/tests/recipes.rs` i `apps/craftcrew/tests/recipes.rs`
  - >-
    `recipes/schema.json` ažuran (`cargo xtask recipe-schema`); `docs/GUIDE.md`
    i `docs/ARCHITECTURE.md` (spisak ugrađenih recepata) ažurni
  - '`cargo xtask ci` prolazi'
priority: normal
tags:
  - skills
  - recipes
estimate: null
depends_on: []
checks:
  - cargo xtask ci
---

## Context
Recepti (`docs/ARCHITECTURE.md` › Recipes) kombinuju aplikacije; ugrađeni danas pokrivaju slike i video. Isporuke iz units 2–8 traže više aplikacija redom.

## What to do
1. Četiri TOML recepta po uzoru na `recipes/creative-audit.toml` i `raw-to-pdf.toml` (varijable: `brief`, `brand`, `data`…). 2. `catalog::BUILTIN`. 3. Testovi i šema.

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

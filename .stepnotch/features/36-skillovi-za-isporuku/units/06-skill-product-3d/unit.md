---
schema_version: 1
id: 210c6631-f282-4ec9-ae9f-c33b9a5141d8
slug: skill-product-3d
title: 'Skill product-3d (SolidCraft, MaterialCraft, TextureCraft)'
order: 6
status: done
current_iteration: 1
unit_base: 6991c0ed6d6eb137262ffd45d1c032e167726369
git_base: 6991c0ed6d6eb137262ffd45d1c032e167726369
acceptance:
  - >-
    `skills/product-3d/SKILL.md` + `reference.md`: 3D prikaz proizvoda — model
    (SolidCraft: skica → izvlačenje → zaobljenja, ili uvoz STEP/OBJ), materijal
    (MaterialCraft PBR mape), bojenje/etikete/logo (TextureCraft na meshu),
    render/snimak (SolidCraft `render.*`/snapshot, TextureCraft prikaz), dorada
    u PhotoCraft-u (pozadina, sjenka, kompozicija za oglas)
  - >-
    Predaja: PNG renderi (hero, 3/4, detalj, providna pozadina), GLB/USDZ za
    AR/web (`file.exportMesh`), STEP/STL za proizvodnju kad treba; provjera:
    mjerila, ivice, rezolucija, da se logo ne razvlači
  - >-
    Skill izričito zabranjuje `file.open_in_easyprint`, `file.send_to_slicer` i
    `ui.agent_chat` (van računara) osim kad korisnik to traži; u `BUILTIN` i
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
Produkt shotovi i 3D mockupi su česta isporuka (`product-photo` skill radi sa fotografijama). Nove 3D aplikacije (feature 34) omogućavaju render proizvoda bez fotografisanja.

## What to do
1. SKILL.md. 2. reference.md: kadrovi i rasvjeta, rezolucije po kanalu (veza sa `social-formats`), materijali (metal, plastika, staklo, papir), lanac formata među aplikacijama. 3. `skills.rs`.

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

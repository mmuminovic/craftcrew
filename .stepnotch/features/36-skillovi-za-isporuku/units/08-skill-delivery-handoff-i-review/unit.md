---
schema_version: 1
id: 78301614-4aec-448e-843b-3ba91315d8e8
slug: skill-delivery-handoff-i-review
title: 'Skill delivery-handoff i creative-review za dokumente, prezentacije i 3D'
order: 8
status: done
current_iteration: 1
unit_base: 2c4a5cd27cf96c648748f5b695e03342d6448739
git_base: 2c4a5cd27cf96c648748f5b695e03342d6448739
acceptance:
  - >-
    Novi `skills/delivery-handoff/SKILL.md` + `reference.md`: završni paket za
    klijenta iz svih aplikacija — struktura foldera (`01_source`, `02_print`,
    `03_digital`, `04_preview`), matrica formata po vrsti isporuke, imena i
    verzije, pregledni PDF (contact sheet) u PdfCraft-u ili DeckCraft-u,
    `README`/sažetak (šta je, za šta, koje dimenzije), provjera da su svi
    fajlovi tu i otvaraju se
  - >-
    `skills/creative-review` dobija kriterijume za prezentacije, dokumente,
    tabele i 3D rendere (u `reference.md`), sa napomenom kad kriterijum ne važi;
    postojeći kriterijumi za slike i video ostaju
  - >-
    Oba u `BUILTIN`; `delivery-handoff` u `COMPANIONS` sa `typography` ako pravi
    contact sheet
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
„Da deliveramo sve kako treba“: posao nije gotov dok nije predat u pravim formatima, uredno imenovan i provjeren. Danas nijedan skill ne pokriva završnu predaju, a `creative-review` ocjenjuje samo slike i video.

## What to do
1. `delivery-handoff`. 2. Proširiti `creative-review/reference.md` i SKILL.md (koraci za nove vrste). 3. `skills.rs`.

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

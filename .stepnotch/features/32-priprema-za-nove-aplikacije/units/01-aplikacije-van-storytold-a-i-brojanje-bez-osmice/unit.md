---
schema_version: 1
id: 8d2e4f60-1a3b-4c5d-9e7f-0a1b2c3d4e01
slug: aplikacije-van-storytold-a-i-brojanje-bez-osmice
title: Aplikacije van storytold-a i brojanje bez osmice
order: 1
status: done
current_iteration: 2
unit_base: 83256b8aa6b002fd71bbbe1118c4527e6b8ba803
git_base: 83256b8aa6b002fd71bbbe1118c4527e6b8ba803
acceptance:
  - >-
    `CatalogEntry` ima polje `owner` (GitHub nalog izdanja i izvornog koda;
    `storytold` za današnjih osam), a `CraftApp::group()` u `craftcrew-proto`
    vraća `AppGroup` (Images, VideoAudio, Documents, ThreeD) sa `label()`;
    `docs/APPS.md` › Summary table ih objašnjava
  - >-
    `updates.release_url` i `release_tag_url` primaju `{owner}`; podrazumijevano
    `https://api.github.com/repos/{owner}/{app}/…`; stari `config.toml` sa
    `storytold` u URL-u i dalje radi (test); `source::default_repo` koristi
    vlasnika iz kataloga
  - >-
    Test `names_follow_the_pattern` dozvoljava bundle id van
    `ai.storyteller.<id>` samo za unos čiji `owner` nije `storytold`; ostala
    pravila imena ostaju
  - >-
    Nijedan test ni tekst ne broji aplikacije brojem 8 / „eight“: testovi
    koriste `CraftApp::ALL.len()`, CLI pomoć (`craftcrew app`, `craftcrew
    updates`) ne nabraja ručno osam imena, doc komentari kažu „every app“
  - '`cargo xtask ci` prolazi'
priority: high
tags:
  - apps
  - refactor
estimate: null
depends_on: []
checks:
  - cargo xtask ci
---

## Context
Plan „Nove ArtCraft aplikacije“ dodaje osam aplikacija; CraftCrew danas ima osam (VectorCraft,
PhotoCraft, LightCraft, DesignCraft, EffectCraft, FilmCraft, FigCraft, SoundCraft). Ovaj unit sklanja
pretpostavke koje bi inače svaki sljedeći unit krpio. Nijedna nova aplikacija se ovdje ne dodaje.
SolidCraft (sljedeći feature) je aplikacija zajednice: `github.com/tangency-labs/solidcraft`, bundle id
`io.tangencylabs.solidcraft` (ArtCraft Launcher je vodi u istom paketu, `storytold/craft-launcher`
`crates/core/src/catalog.rs`).

## What to do
1. `crates/proto/src/lib.rs` (`CraftApp`, `named_enum!` oko reda 185): `pub const fn group(self) -> AppGroup`
   i novi `named_enum!` `AppGroup` (`images`, `video-audio`, `documents`, `3d`) sa `label()`: „Images & design“,
   „Video & audio“, „Documents“, „3D & CAD“. Današnje: VectorCraft, PhotoCraft, LightCraft, FigCraft → Images;
   EffectCraft, FilmCraft, SoundCraft → VideoAudio; DesignCraft → Documents. ThreeD je za sada prazna grupa.
2. `crates/craft/src/catalog.rs`: polje `owner: &'static str`, svih osam `"storytold"`.
3. `crates/core/src/config.rs` (oko 200 i šablon oko 448–463): `{owner}` u podrazumijevanim URL-ovima;
   `crates/craft/src/releases.rs::release_url` (i gdje se pravi tag URL) zamjenjuje `{owner}` i `{app}`.
   URL bez `{owner}` ostaje kakav jeste.
4. `crates/craft/src/source.rs::default_repo`: `https://github.com/{owner}/{app}`.
5. Brojanje (grep `eight|, 8)|len(), 8|all 8`): `crates/craft/tests/adapters.rs:1`, `crates/craft/src/lib.rs:8`,
   `crates/craft/tests/scan.rs:121`, `crates/craft/src/catalog.rs:1`, `crates/craft/src/adapters.rs:180`,
   `crates/craft/src/scan.rs:114`, `crates/proto/src/ipc.rs:1081`, `crates/daemon/src/doctor.rs:1`,
   `crates/daemon/src/methods.rs:981`, `crates/ui-egui/src/demo.rs:1102`, `crates/daemon/tests/daemon.rs:360`,
   `apps/craftcrew/tests/updates.rs:51,59`, `apps/craftcrew/tests/apps.rs:156`, `apps/craftcrew/tests/doctor.rs:66,68`,
   `apps/craftcrew/src/lib.rs:401,441` (clap `after_help` — napisati bez nabrajanja ili ga graditi iz
   `CraftApp::ALL`), `docs/GUIDE.md:185`, uvod `docs/APPS.md`. `capabilities.rs:1015` (`vector.added.len(), 8`)
   provjeriti — vjerovatno nije broj aplikacija.
6. `docs/ARCHITECTURE.md`: izdanja su na `github.com/<owner>/<app>` (storytold za zvanične, tangency-labs za SolidCraft).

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
- Testovi: `{owner}` u URL-u; stari URL bez `{owner}`; `default_repo(VectorCraft)` ostaje
  `https://github.com/storytold/vectorcraft`; `group()` za svaku aplikaciju.

## Out of scope
Nove aplikacije, grupisanje kartica u UI-ju (feature „Sve aplikacije u CraftCrew-u“), skillovi.

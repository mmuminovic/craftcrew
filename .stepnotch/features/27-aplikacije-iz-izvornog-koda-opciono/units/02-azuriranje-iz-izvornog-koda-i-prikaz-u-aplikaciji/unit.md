---
schema_version: 1
id: 20046638-b15d-4cd3-987c-59274d71ce3f
slug: azuriranje-iz-izvornog-koda-i-prikaz-u-aplikaciji
title: Ažuriranje iz izvornog koda i prikaz u aplikaciji
order: 2
status: done
current_iteration: 1
unit_base: 3aa7b66792ed0ee560fa93aacda3a4b5105c4239
git_base: 3aa7b66792ed0ee560fa93aacda3a4b5105c4239
acceptance:
  - >-
    `craftcrew update <app>` za `source = "git"` gradi novi tag, čisto gasi i
    ponovo pokreće aplikaciju koja radi (test sa lažnim git-om i cargo-om)
  - '`rollback` vraća prethodnu verziju bez obzira na izvor'
  - >-
    Ekran Ažuriranja pokazuje „from source“, „Build v<nova>“, korake i link na
    log (`egui_kittest`)
  - Podešavanja menjaju `apps.<app>.source`
  - Izgradnja se upisuje u `updates` i `audit`
priority: low
tags:
  - source
estimate: null
depends_on: []
checks: []
---

## Context
`craftcrew build <app>` gradi aplikaciju iz git taga u `~/.craftcrew/apps/<app>/<v>-src/`
(modul `crates/craft/src/source.rs`, `prepare_build`/`execute_build`, log u
`~/.craftcrew/logs/build/`), kada je `apps.<app>.source = "git"`. Ažuriranja
(`craftcrew update`, daemon `crates/daemon/src/updates.rs` i `install.rs`, ekran Ažuriranja
u desktop aplikaciji) danas znaju samo za zvanične pakete. Ova jedinica uključuje režim iz
izvornog koda u postojeći tok ažuriranja.

## What to do
1. `craftcrew update <app>` i `update --all`: za aplikaciju sa `source = "git"` uzimaju
   najnovije izdanje kao i do sada (`releases::check`). Ako je novije od instalirane verzije,
   prave plan izgradnje taga `v<nova>` umesto preuzimanja. Pre izgradnje pokrenuta aplikacija
   se čisto gasi, a posle se ponovo pokreće, isto kao kod instalacije.
2. Vraćanje verzije menja `current` na prethodni folder (`<v>-src` ili `<v>`); izvor nije
   bitan.
3. `AppStatus` i spisak ažuriranja dobijaju `source: "release" | "git"` i, za git, kratak
   `commit`.
4. Ekran Ažuriranja u desktop aplikaciji:
   - oznaka „from source“ uz verziju;
   - dugme za ažuriranje kaže „Build v<nova>“ umesto „Update“;
   - tokom izgradnje se vide koraci iz `Reporter`-a (clone/checkout/build/copy) i link
     „Open build log“.
5. Podešavanja › aplikacija: izbor „Official package / Build from source“, koji upisuje
   `apps.<app>.source`.

## Details
- UI je tanak (samo proto + ipc). Ekrane pokrij `egui_kittest` testovima, a izgled proveri
  screenshot-om preko `--control 7990` i `ui.screenshot`.
- Testovi koriste lažni git i cargo iz prethodne jedinice i privremeni `CRAFTCREW_HOME`.
- Audit: `build` kao nova vrsta zapisa u `audit` i `updates` (`started` → `ok`/`failed`).
- Ažuriraj `docs/APPS.md` › Building from source (ažuriranje) i `docs/GUIDE.md`, ako opisuje
  ekran Ažuriranja.

## Out of scope
Sama izgradnja (prethodna jedinica). Pakovanje CraftCrew-a. Zvanične prenosive instalacije.

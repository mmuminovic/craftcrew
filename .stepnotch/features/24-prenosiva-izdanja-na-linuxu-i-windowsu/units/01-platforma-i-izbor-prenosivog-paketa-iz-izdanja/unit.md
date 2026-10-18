---
schema_version: 1
id: ba2e0dcc-9370-44f4-bc61-16c9d5d0f4a5
slug: platforma-i-izbor-prenosivog-paketa-iz-izdanja
title: Platforma i izbor prenosivog paketa iz izdanja
order: 1
status: done
current_iteration: 1
unit_base: dbcb4121e2fad2b54f8d8f71fe02729420605898
git_base: dbcb4121e2fad2b54f8d8f71fe02729420605898
acceptance:
  - >-
    `Platform::current()` vraća tačnu platformu na macOS-u i Linuxu, a nepoznatu
    kombinaciju vraća kao `None` bez panike
  - >-
    `parse_for` za svih 8 fixture-a bira tačan `linux-x86_64.tar.gz`,
    `linux-aarch64.tar.gz` i `windows-x64-portable.zip` (unit testovi)
  - >-
    `Release` sa poljem `portable` se serde round-trip-uje, a stari JSON bez tog
    polja se i dalje čita
  - 'Kada paket za platformu nedostaje, poruka imenuje platformu i verziju'
  - '`docs/APPS.md` i `docs/ARCHITECTURE.md` su ažurirani'
priority: normal
tags:
  - linux
  - windows
estimate: null
depends_on: []
checks: []
---

## Context
CraftCrew trenutno zna samo za macOS. `crates/craft/src/releases.rs::parse` iz GitHub izdanja
bira `<app>-<v>-macos-universal.dmg` i `<app>-cli-<v>-macos-universal.zip`. Na Linuxu i
Windowsu koristićemo zvanične prenosive pakete iz istog izdanja. Svako izdanje ima 24 fajla
(`docs/APPS.md` › Packages and releases). Imena su opisana u
`~/Desktop/experiments/vectorcraft/docs/releasing.md`, koji se samo čita, nikad ne menja:
- Linux: `<app>-<v>-linux-x86_64.tar.gz`, `<app>-<v>-linux-aarch64.tar.gz` (i riscv64). Svaki
  tar.gz je stablo `bin/` + `share/` i u `bin/` ima i aplikaciju i `<app>-cli`.
- Windows: `<app>-<v>-windows-x64-portable.zip`, `-x86-portable.zip`, `-arm64-portable.zip`.
  Sadrže `<app>.exe` (GUI) i `<app>-cli.exe` (konzola).
Ova jedinica je prvi korak: CraftCrew zna na kojoj je platformi i koji paket mu treba. Ništa
se još ne instalira.

## What to do
1. U `craftcrew-proto` (`crates/proto/src/ipc.rs`, blizu `Release`) dodaj
   `Platform { os: Os, arch: Arch }`, gde je `Os` jedno od `MacOs`/`Linux`/`Windows`, a `Arch`
   jedno od `X86_64`/`Aarch64`/`X86`/`Riscv64`. Dodaj `Platform::current()` iz
   `std::env::consts::{OS, ARCH}`. Nepoznata kombinacija daje `None`, bez panike.
2. U `Release` dodaj polje `portable: Option<ReleaseAsset>` sa serde default-om, tako da stari
   JSON i dalje može da se pročita.
3. U `releases.rs` dodaj `parse_for(app, json, platform)`. Za macOS popunjava `dmg`/`cli_zip`
   kao danas. Za Linux popunjava `portable` sa `<app>-<v>-linux-<arch>.tar.gz`, a za Windows
   sa `<app>-<v>-windows-<arch>-portable.zip`. Na Windowsu se `x86_64` zove `x64`, a `aarch64`
   se zove `arm64`. Postojeći `parse` poziva `parse_for` sa `Platform::current()`. Imena se
   porede bez obzira na velika i mala slova, kao danas.
4. U `crates/testkit/fixtures/releases/*.json` dodaj imena koja nedostaju
   (`…-windows-x64-portable.zip`, `…-linux-aarch64.tar.gz`), sa istim `browser_download_url`
   obrascem, da bi testovi pokrili sve platforme. Fixture-i su skraćeni; trenutno imaju samo
   `linux-x86_64.tar.gz` i `windows-x64.msi`.
5. `craftcrew update --check` i ekran Ažuriranja pokazuju paket za trenutnu platformu. Ako ga
   nema, poruka je jasna, npr. „no package for linux-riscv64 in VectorCraft v0.9.0“.

## Details
- Nijedan kod ne sme da paniči. Spoljni JSON se čita sa `.get()`.
- Testovi: `parse_for` za sve tri platforme i za sve fixture-e, uz slučaj kada paket nedostaje.
  Testovi ne idu na mrežu (`write_releases` daje `file://` URL-ove).
- Ažuriraj `docs/APPS.md` › Packages and releases (koji paket CraftCrew koristi po platformi)
  i `docs/ARCHITECTURE.md` (red za `Platform` u proto).

## Out of scope
Preuzimanje, raspakivanje i instalacija (sledeća jedinica „Instalacija, ažuriranje i vraćanje
prenosivog paketa“). Otkrivanje već raspakovanih aplikacija (jedinica „Raspored prenosive
instalacije i otkrivanje“). Windows build CraftCrew-a.

---
schema_version: 1
iteration: 1
intent: initial
summary: Platform u proto, parse_for bira DMG na macOS-u i prenosivi paket na Linuxu/Windowsu; CLI i ekran Ažuriranja javljaju kad paketa nema
created_at: 2026-10-19T10:00:00Z
criteria_met: [1, 2, 3, 4, 5]
follow_ups:
  - Instalacija na Linuxu/Windowsu i dalje traži `release.dmg` (`install::prepare`, poruka „DMG for macOS“); to menja jedinica „Instalacija, ažuriranje i vraćanje prenosivog paketa“, koja treba da koristi `Release::package()` i `missing_package()`.
  - Unosi `linux-aarch64.tar.gz` i `windows-x64-portable.zip` u fixture-ima su dodati ručno (prava imena i URL-ovi, `size` 1), nisu iz pravog GitHub odgovora.
  - Testovi su pokrenuti samo na macOS-u (ciljano); Linux grana `Platform::current()` je pokrivena `cfg!` proverom koja se izvršava tek u `.stepnotch/ci-linux.sh`.
---

## Šta je urađeno

**Proto (`crates/proto/src/ipc.rs`)**
- `Os { MacOs, Linux, Windows }`, `Arch { X86_64, Aarch64, X86, Riscv64 }`, `Platform { os, arch }`.
  Serde imena su kao `std::env::consts` (`"macos"`, `"x86_64"`, …).
- `Platform::current()` i `Platform::from_consts(os, arch)` vraćaju `None` za nepoznatu kombinaciju,
  bez panike. `Display` daje `linux-riscv64`.
- `Release` je dobio `portable: Option<ReleaseAsset>` i `platform: Option<Platform>`, oba sa
  `#[serde(default)]`. Stari keširani JSON se čita kao macOS izdanje.
- `Release::package()` daje DMG na macOS-u (i za stare zapise bez `platform`), a drugde prenosivi
  paket. `Release::missing_package(app)` daje „no package for linux-riscv64 in VectorCraft v0.9.0“.
- Testovi: `platforms`, `releases_old_and_new` (round-trip i stari JSON bez novih polja).

**Craft (`crates/craft/src/releases.rs`)**
- `portable_name(app, version, platform)`: Linux `<app>-<v>-linux-<arch>.tar.gz`, Windows
  `<app>-<v>-windows-<x64|x86|arm64|riscv64>-portable.zip`, a macOS `None`.
- `parse_for(app, json, platform)` popunjava `dmg`/`cli_zip` samo na macOS-u, a `portable` samo na
  Linuxu i Windowsu, uz `sums` i `platform`. Imena se porede bez obzira na velika i mala slova.
- `parse` koristi `host_platform()`: `CRAFTCREW_PLATFORM=<os>-<arch>` ako je postavljen, inače
  `Platform::current()`, a za nepoznatu platformu macOS (jedan paket za sve). Na Macu se ponašanje
  ne menja.
- Testovi: `the_package_for_each_platform` prolazi kroz svih 8 fixture-a za linux-x86_64,
  linux-aarch64 i windows-x64 (ime, URL, `package()`, bez macOS fajlova) i kroz slučajeve kad paket
  nedostaje (linux-riscv64, windows-arm64, windows-riscv64), uz poruku. `portable_names` pokriva sva
  imena i poređenje bez obzira na velika i mala slova. `a_github_release` sada eksplicitno koristi
  macOS.

**Fixture-i**: u svih 8 `crates/testkit/fixtures/releases/*.json` dodati su
`<app>-<v>-linux-aarch64.tar.gz` i `<app>-<v>-windows-x64-portable.zip`. Napomena o tome je u
doc komentaru `crates/testkit/src/releases.rs`.

**CLI (`craftcrew updates`)**: na macOS-u je tabela ista kao do sada (`DMG`, `CLI zip`). Kada su
izdanja pročitana za Linux ili Windows, kolone su `package` i `CLI` (`in package`), a ispod tabele
stoji „<App>: no package for … in <App> v<v>“. Odluka se donosi iz `Release.platform`, ne iz
platforme CLI procesa. Test `the_portable_package_elsewhere` (u `apps/craftcrew/tests/updates.rs`)
pokreće daemon sa `CRAFTCREW_PLATFORM=linux-riscv64`, pa sa `linux-x86_64`. Test sandbox
(`tests/common/mod.rs`) podrazumevano postavlja `CRAFTCREW_PLATFORM=macos-aarch64`, pa postojeći
testovi tabele daju isti izlaz i na Linux CI-ju.

**Ekran Ažuriranja**: pored najnovije verzije stoji „⚠“, a hover tekst kaže koji paket nedostaje.
Pokriveno u `crates/ui-egui/tests/updates_screen.rs`: EffectCraft 0.8.0 je izdanje za linux-riscv64
bez paketa, a test izdanja sada ima DMG. Demo podaci (`demo.rs`) dobili su DMG, da se upozorenje ne
pojavljuje u demu.

**Dokumentacija**: `docs/APPS.md` › Packages and releases ima tabelu paketa po platformi i opis
`CRAFTCREW_PLATFORM`, a › How CraftCrew checks official releases je ažuriran.
`docs/ARCHITECTURE.md` › Key types sadrži `Os`/`Arch`/`Platform`/`Release`, a
`CRAFTCREW_PLATFORM` je opisan uz `CRAFTCREW_HOME`.

## Provere
- `cargo fmt --all`, plus clippy `-D warnings` za proto, craft, core, ui-egui i craftcrew
  (`--all-targets`): čisto.
- Ciljani testovi su prošli: proto (23), `craftcrew-craft` lib `releases` (6) i `--test install`
  (7), `craftcrew --test updates` (5) i `--test install` (4), ui-egui `updates_screen`,
  `apps_screen`, `safety` i `notify`, core `releases`.

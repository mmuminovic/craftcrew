---
schema_version: 1
id: 89dccb67-7e5e-428d-9eb3-c49ecd6cd2c9
slug: raspored-prenosive-instalacije-i-otkrivanje
title: Raspored prenosive instalacije i otkrivanje
order: 2
status: done
current_iteration: 1
unit_base: 2a5eab06b2954ec0cc984f3381e5f19dfde51e2c
git_base: 2a5eab06b2954ec0cc984f3381e5f19dfde51e2c
acceptance:
  - >-
    `find_portable` pronalazi instalaciju preko `current` i manifesta i vraća
    tačnu verziju i izvršni fajl
  - >-
    Bez `current` uzima najnoviju verziju, a pokvaren manifest daje `problem`
    bez panike
  - '`apps.<app>.path` sme da pokazuje na izvršni fajl ili na folder sa `bin/`'
  - >-
    fake-craft pokrenut iz prenosivog rasporeda igra tačnu aplikaciju i verziju,
    a `craftcrew apps start` radi sa njim (test)
  - Testovi otkrivanja prolaze na macOS-u i u `.stepnotch/ci-linux.sh`
  - Raspored je opisan u `docs/APPS.md` i `docs/ARCHITECTURE.md`
priority: normal
tags:
  - linux
  - windows
estimate: null
depends_on: []
checks: []
---

## Context
`crates/craft/src/discover.rs` danas traži samo `<dir>/<App>.app` i čita `Info.plist`, a
`Installed` ima `bundle`, `executable`, `version` i `bundle_id`. Na Linuxu i Windowsu nema
`.app` paketa. CraftCrew raspakuje paket u svoj folder, pa otkrivanje mora da zna za taj
raspored. Ova jedinica uvodi raspored i čitanje; instalacija dolazi u sledećoj jedinici.

## What to do
1. Raspored (`~/.craftcrew` je `CRAFTCREW_HOME`):
   ```
   ~/.craftcrew/apps/<app>/<v>/              raspakovani paket (Linux: bin/, share/)
   ~/.craftcrew/apps/<app>/<v>/craftcrew-install.json
   ~/.craftcrew/apps/<app>/current           tekst fajl sa verzijom (ne symlink, zbog Windowsa)
   ```
   `craftcrew-install.json` sadrži `{ "app", "version", "source": "release"|"git",
   "asset", "sha256", "installed_at", "commit"? }`.
2. Dodaj `Dir::Apps` u `crates/core/src/paths.rs`.
3. U `discover.rs` dodaj `find_portable(app, apps_dir) -> Found`. Ono čita `current`, pa
   manifest, pa izvršni fajl: Linux `<v>/bin/<app>`, Windows `<v>/<app>.exe`. Proveri tačan
   raspored u Windows zipu iz `packaging/windows/package.ps1` u repou aplikacije, samo čitanjem.
   Verzija dolazi iz manifesta. Ako `current` nema, uzmi najnoviju verziju po `version_key`.
4. Proširi `Installed`. `bundle` postaje opšti „koren instalacije“ (preimenuj ga u `root` uz
   komentar, ili dodaj `kind: InstallKind { AppBundle, Portable }`), a `bundle_id` ostaje
   `None` za prenosivu instalaciju. `AppStatus.path` pokazuje koren.
5. `find(app, dirs, path)` je ulazna tačka za sve platforme. Na macOS-u radi kao danas, a na
   ostalim platformama prvo proverava `apps.<app>.path` (sme da pokazuje na izvršni fajl ili na
   folder sa `bin/`), pa `find_portable`. `app_dirs` i `install_dir` iz konfiguracije važe samo
   na macOS-u. Na drugim platformama `DEFAULT_TOML` ne sme da predlaže `/Applications`.
6. `installed_cli` na Linuxu i Windowsu uzima `<app>-cli` iz iste prenosive instalacije, jer
   je CLI u istom paketu, osim kad je postavljen `apps.<app>.cli_path`.
7. `process.rs`: proveri da `ps -axww -o pid=,command=` radi na Linuxu (procps-ng) i da
   `executable_forms` pokriva putanju iz `~/.craftcrew/apps/...`. Na Linuxu nema `/private`.
   Ako `-axww` ne radi na procps-ng, koristi `-eww -o pid=,args=` pod `cfg(target_os = "linux")`.

## Details
- `std::os::unix::fs::PermissionsExt` iz `discover.rs` stavi pod `cfg(unix)`. Na Windowsu je
  „izvršni“ svaki `.exe` fajl.
- Testkit: dodaj `make_fake_portable_install(home, app, version)`, koji pravi gornji raspored
  sa `bin/<app>` kao symlinkom na `fake-craft`. Pošto fake-craft verziju čita iz
  `Info.plist` (`crates/testkit/src/fake_craft/mod.rs` oko 201. reda), nauči ga da verziju
  čita i iz `../craftcrew-install.json` pored `bin/`.
- Testovi: `CRAFTCREW_HOME` u privremenom folderu, otkrivanje sa i bez `current`, pokvaren
  manifest (problem za ljude, bez panike), `apps.<app>.path` na izvršnom fajlu. Logika
  otkrivanja mora da se testira na macOS-u, pa je napiši tako da platforma bude parametar,
  a ne `cfg`.
- Ažuriraj `docs/APPS.md` (nova sekcija „Portable installs (Linux, Windows)“) i
  `docs/ARCHITECTURE.md` (raspored `~/.craftcrew/apps`).

## Out of scope
Preuzimanje i raspakivanje (sledeća jedinica). Gašenje na Linuxu i Windowsu. Režim iz izvornog
koda (piše isti raspored sa `source: "git"`, ali u svojoj jedinici).

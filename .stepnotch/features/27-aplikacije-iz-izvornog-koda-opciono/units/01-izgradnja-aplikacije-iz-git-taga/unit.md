---
schema_version: 1
id: 90434d33-04b4-45c3-8ab8-73bcc88fc3dd
slug: izgradnja-aplikacije-iz-git-taga
title: Izgradnja aplikacije iz git taga
order: 1
status: done
current_iteration: 1
unit_base: 998aa3e4725537ce8bfe6ea5247c1424814ae073
git_base: 998aa3e4725537ce8bfe6ea5247c1424814ae073
acceptance:
  - >-
    `apps.<app>.source`, `repo` i `git_ref` su u konfiguraciji sa komentarima, a
    nepoznat `source` je greška
  - >-
    `craftcrew build <app> --yes` sa lažnim git-om i cargo-om pravi
    `~/.craftcrew/apps/<app>/<v>-src/` sa manifestom (`source: git`, `commit`) i
    postavlja `current` (test)
  - >-
    Pokvaren build ne menja `current`, a poruka pokazuje kraj loga i putanju do
    njega (test)
  - Bez `cargo`-a poruka upućuje na rustup
  - Nijedan test ne pokreće pravi `cargo build` aplikacije i ne ide na mrežu
  - '`docs/APPS.md` i `docs/ARCHITECTURE.md` su ažurirani'
priority: low
tags:
  - source
estimate: null
depends_on: []
checks: []
---

## Context
Prenosive instalacije žive u `~/.craftcrew/apps/<app>/<v>/` sa `craftcrew-install.json`
(`app`, `version`, `source`, `asset`, `sha256`, `installed_at`, `commit`) i tekst fajlom
`current` sa verzijom. Otkrivanje (`discover::find_portable`) traži izvršni fajl u
`<v>/bin/<app>` (Linux/macOS) ili `<v>/<app>.exe` (Windows). Ovaj režim izgradnju iz koda
stavlja u isti raspored. Pravila: repoi u `~/Desktop/experiments/*craft` se nikad ne menjaju
i u njima se nikad ne pokreće `cargo`. Klon je zaseban, u `~/.craftcrew/src/<app>`. Gradi se
tačno tag izdanja, ne HEAD, jer je kontrolni protokol dokumentovan po verziji
(`docs/APPS.md`).

## What to do
1. Konfiguracija (`AppConfig` u `crates/core/src/config.rs` i `DEFAULT_TOML` sa
   komentarima):
   ```toml
   [apps.vectorcraft]
   source = "release"   # "release" (official package) | "git" (build from source)
   repo = "https://github.com/storytold/vectorcraft"   # default per app
   git_ref = ""         # empty = the tag of the latest release, v<version>
   ```
2. Novi modul `crates/craft/src/source.rs`:
   - `prepare_build(app, release)`: proverava da postoje `git` i `cargo` (`cargo --version`)
     i vraća plan sa koracima, kao `install::prepare`;
   - `execute_build`:
     - `git clone --filter=blob:none <repo> ~/.craftcrew/src/<app>` ako klon ne postoji;
       inače `git fetch --tags`;
     - `git checkout --detach <tag>`;
     - `cargo build --release --locked -p <app> -p <app>-cli` u klonu, sa
       `CARGO_TARGET_DIR=~/.craftcrew/src/<app>/target`. Imena paketa proveri u `Cargo.toml`
       repoa, samo čitanjem;
     - kopiraj binarne fajlove u `~/.craftcrew/apps/<app>/<v>-src/bin/`;
     - napiši manifest (`source: "git"`, `commit` iz `git rev-parse HEAD`) i postavi `current`.
   - Izlaz git-a i cargo-a ide u `~/.craftcrew/logs/build/<app>-<v>.log`, a napredak kroz
     `Reporter` (koraci: clone, checkout, build, copy).
3. CLI: `craftcrew build <app> [--ref <tag>] --yes`. `craftcrew install <app>` sa
   `source = "git"` radi isto.
4. Greške za ljude:
   - nema `cargo` → „install Rust from https://rustup.rs“;
   - build pukne → poslednjih 20 linija loga i putanja do celog loga; na Linuxu dodaj napomenu
     o sistemskim bibliotekama (`pkg-config`, `libxkbcommon-dev`, `libwayland-dev`,
     `libasound2-dev`, …) bez nagađanja tačnog spiska;
   - checkout taga koji ne postoji → spisak najbližih tagova.
5. Ako se build prekine, `current` se ne menja i prethodna verzija ostaje.

## Details
- Na macOS-u je rezultat goli izvršni fajl, ne `.app`. `discover::find` na macOS-u gleda
  `source = "git"` i tada koristi prenosivi raspored.
- Testovi ne smeju da pokreću pravi `cargo build` aplikacija ni da idu na mrežu. Koristi lažni
  `git` repo (`git init` u temp folderu sa tagom `v1.0.0`) i lažni `cargo` skript, koji u
  `CARGO_TARGET_DIR/release/` stavlja `fake-craft` pod imenom aplikacije. `Tools` mora da
  prima putanje do `git` i `cargo`.
- Ne dodaji crate-ove za git; pozivaj `git` kao proces.
- Ažuriraj `docs/APPS.md` (nova sekcija „Building from source“) i `docs/ARCHITECTURE.md`
  (modul `source`, folderi `src/` i `logs/build/`).

## Out of scope
Ažuriranje i vraćanje verzije u režimu iz izvornog koda, ekran Ažuriranja (sledeća jedinica).
Prenosiva instalacija iz izdanja.

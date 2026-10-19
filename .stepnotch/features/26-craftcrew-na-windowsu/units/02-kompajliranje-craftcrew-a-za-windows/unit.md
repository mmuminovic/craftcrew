---
schema_version: 1
id: f31389b9-3eac-4f84-aa6c-fd45a5c2f031
slug: kompajliranje-craftcrew-a-za-windows
title: Kompajliranje CraftCrew-a za Windows
order: 2
status: done
current_iteration: 1
unit_base: 8576a3094646aad08e3080493e79123c93a9fba4
git_base: 8576a3094646aad08e3080493e79123c93a9fba4
acceptance:
  - >-
    `cargo xtask check-windows` prolazi (workspace bez `craftcrew-app` ili sa
    njim)
  - >-
    `cargo xtask ci` na macOS-u i `.stepnotch/ci-linux.sh` i dalje prolaze bez
    promena u ponašanju
  - >-
    Funkcije samo za macOS na Windowsu vraćaju jasnu grešku „not supported on
    Windows“, bez panike
  - >-
    Traženje `claude`/`codex` na Windowsu poštuje `PATHEXT` (unit test za čistu
    funkciju)
  - >-
    `docs/ARCHITECTURE.md` ima sekciju o platformama, a `AGENTS.md` pominje
    `check-windows`
priority: normal
tags:
  - windows
estimate: null
depends_on: []
checks: []
---

## Context
Pored IPC-a (jedinica „Lokalni IPC na Windowsu“), Unix-specifičan kod postoji u
`crates/craft/src/{process,discover,manage,install}.rs`,
`crates/core/src/{config,paths,legacy}.rs`,
`crates/agents/src/{run,claude,spawn,auth}.rs`, `crates/daemon/src/{lib,narration}.rs` i
`crates/tts/src/{key,audio,elevenlabs}.rs`: `std::os::unix`, `rustix`, prava 0600,
`process_group(0)`, macOS alati (`afconvert`, `osascript`, `launchctl`, `hdiutil`). Cilj je
da se ceo workspace, osim po potrebi `craftcrew-app`, kompajlira za Windows i da delovi koji
nemaju smisla na Windowsu vraćaju jasnu grešku umesto da nedostaju.

## What to do
1. Prođi kroz svaki od navedenih fajlova (`grep -rn "std::os::unix\|rustix::"` u `crates/`) i
   odvoji Unix delove sa `#[cfg(unix)]` / `#[cfg(windows)]`:
   - prava 0600 za tokene/ključeve: na Windowsu se fajl piše u `%USERPROFILE%\.craftcrew`,
     koji je već privatan po korisniku; ostavi komentar i ne pokušavaj ACL;
   - `process_group(0)` → `creation_flags(CREATE_NEW_PROCESS_GROUP)` iz
     `std::os::windows::process::CommandExt`;
   - `rustix::process::test_kill_process`/`kill_process` → Windows grana u jedinici
     „Procesi i čisto gašenje na Windowsu“; ovde samo stub koji vraća grešku „not yet on
     Windows“;
   - pokretanje agenata: `claude`/`codex` na Windowsu mogu biti `.cmd`/`.exe` u `PATH`, pa
     traženje izvršnog fajla mora da proba `PATHEXT`.
2. `Paths` (`crates/core/src/paths.rs`): `~` je `%USERPROFILE%` (preko `std::env::home_dir`,
   koji je ispravan od Rust 1.86), a `CRAFTCREW_HOME` i `CRAFTCREW_WORKSPACE` rade isto.
3. macOS-only funkcije (DMG install, `always_on`, `afconvert`, self-update `.app`) na Windowsu
   vraćaju grešku „not supported on Windows“ preko postojećih tipova grešaka.
4. Dodaj `cargo xtask check-windows`, koji pokreće
   `cargo check --workspace --exclude craftcrew-app --target x86_64-pc-windows-msvc` (ili
   `-gnu`), i pomeni ga u `AGENTS.md` › Commands. Ne dodaji ga u `cargo xtask ci` dok ne
   postoji Windows CI mašina.
5. Ako se `craftcrew-app` (eframe + notify-rust) kompajlira bez većih izmena, uključi ga; ako
   ne, zapiši u `docs/ARCHITECTURE.md` šta nedostaje.

## Details
- Ne panikuj. Zabrane iz lint-ova važe i za Windows grane.
- Ponašanje na macOS-u i Linuxu se ne sme promeniti: `cargo xtask ci` na Macu i
  `.stepnotch/ci-linux.sh` moraju da prođu.
- Koristi `cfg!` u testovima samo tamo gde je zaista potrebno. Logika koja ne zavisi od
  platforme ostaje zajednička.
- Ažuriraj `docs/ARCHITECTURE.md` (sekcija „Platforms“: šta radi gde).

## Out of scope
IPC transport. Lista procesa i gašenje na Windowsu. Windows installer CraftCrew-a. Stvarno
pokretanje na Windows mašini.

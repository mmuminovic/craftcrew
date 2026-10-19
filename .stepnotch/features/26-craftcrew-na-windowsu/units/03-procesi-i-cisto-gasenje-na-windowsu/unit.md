---
schema_version: 1
id: 9ae7cc49-d3e6-4241-9d2b-420470cbc979
slug: procesi-i-cisto-gasenje-na-windowsu
title: Procesi i čisto gašenje na Windowsu
order: 3
status: done
current_iteration: 1
unit_base: 5ee12273bb42639570ff1db61936b2c00be6dccb
git_base: 5ee12273bb42639570ff1db61936b2c00be6dccb
acceptance:
  - >-
    Lista procesa, `is_alive` i čisto gašenje imaju Windows implementaciju;
    `cargo xtask check-windows` prolazi
  - >-
    Parsiranje izlaza i građenje komandi imaju unit testove koji prolaze na
    macOS-u
  - Čisto gašenje koristi `taskkill` bez `/F`; `/F` samo uz `--force`
  - >-
    `docs/SMOKE.md` ima korake za ručnu proveru na Windowsu, a `docs/APPS.md`
    opisuje Windows gašenje
priority: normal
tags:
  - windows
  - lifecycle
estimate: null
depends_on: []
checks: []
---

## Context
`crates/craft/src/process.rs` čita procese preko `ps` i proverava da li proces živi preko
`rustix`. `manage.rs` gasi preko kanala ili macOS-a, a sa `--force` šalje SIGTERM. Na
Windowsu nema `ps` ni signala. Aplikacije su GUI programi (`<app>.exe` bez konzole), pa je
čisto gašenje poruka WM_CLOSE na njihov prozor, kao klik na X, i aplikacija pita za izmene.
Prethodna jedinica je ovde ostavila stubove „not yet on Windows“.

## What to do
1. Lista procesa na Windowsu: `powershell -NoProfile -Command "Get-CimInstance
   Win32_Process | ForEach-Object { \"$($_.ProcessId)`t$($_.CommandLine)\" }"`, uz
   parsiranje u `Vec<Process>`. Prazan `CommandLine` (sistemski procesi) se preskače. Ako je
   ovo presporo (preko oko 1 s), keširaj rezultat kratko u `scan`.
2. `find_running`/`executable_forms` na Windowsu porede putanju bez obzira na velika i mala
   slova i uklanjaju navodnike oko putanje izvršnog fajla na komandnoj liniji.
3. `is_alive(pid)`: `tasklist /FI "PID eq <pid>" /NH /FO CSV` i provera da red postoji.
4. Čisto gašenje (`Quit::Os` i aplikacije bez kanala): `taskkill /PID <pid>` **bez** `/F`.
   To šalje WM_CLOSE prozorima tog procesa. `--force`: `taskkill /F /PID <pid>`.
5. `start` na Windowsu: `creation_flags(CREATE_NEW_PROCESS_GROUP)`, stdout i stderr u log kao
   na Unixu. Izvršni fajl je onaj iz prenosive instalacije (`discover::find_portable`).

## Details
- Parsiranje PowerShell izlaza i `tasklist` CSV-a su čiste funkcije sa unit testovima, koji
  se pokreću i na macOS-u.
- Komande se grade kao `Vec<String>` (kao `quit_script`), da bi se testirale bez pokretanja.
- `ManageConfig` dobija putanje do `powershell`, `tasklist` i `taskkill` (podrazumevano iz
  `PATH`).
- Nikad `/F` bez `--force`.
- `cargo xtask check-windows` mora da prođe. Stvarno ponašanje se proverava na Windows
  mašini; zapiši u `docs/SMOKE.md` korake za ručnu proveru (pokreni, `craftcrew apps stop`,
  proveri da aplikacija pita za nesačuvan dokument).
- Ažuriraj `docs/APPS.md` › Clean quit napomenom „Windows“.

## Out of scope
IPC i opšte kompajliranje (prethodne jedinice). Linux gašenje. Windows installer CraftCrew-a.

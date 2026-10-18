---
schema_version: 1
id: 86ea0ebd-aff6-44a4-b244-29859fcb547f
slug: linux-i-windows
title: Linux i Windows
order: 11
status: active
created_at: '2026-10-18T22:28:22.148Z'
goal: >-
  Preporuka iz razgovora: na Linuxu i Windowsu podrazumevano koristimo zvanične
  prenosive pakete (Linux `<app>-<v>-linux-<arch>.tar.gz`, Windows
  `<app>-<v>-windows-<arch>-portable.zip`), koji se samo raspakuju u
  `~/.craftcrew/apps/<app>/<v>/`, bez instalera i bez admin prava. „Iz izvornog
  koda“ (git + cargo) je opcija za developera. CraftCrew pamti koje je
  aplikacije sam pokrenuo i samo njih čisto gasi. Šta sam pretpostavio ili
  promenio: (1) Za Windows je potrebna zasebna celina „CraftCrew na Windowsu“.
  Danas ceo stack zavisi od Unixa: IPC preko Unix soketa, `rustix`,
  `PermissionsExt`, `process_group`, `ps`. Na Linuxu sve osim craftcrew-app već
  prolazi (`.stepnotch/ci-linux.sh`). Windows deo ne može da se testira na ovom
  Macu, nego samo `cargo check --target`, a stvarna provera traži Windows
  mašinu. Taj deo je najveći i najnesigurniji, pa ga možeš isključiti i za sada
  ostati samo na Linuxu. (2) Job objects sam izbacio. Ne želimo da aplikacije
  umru zajedno sa daemonom: gasimo ih čisto, preko evidencije o tome ko ih je
  pokrenuo. Na Windowsu je dovoljan `CREATE_NEW_PROCESS_GROUP` kroz bezbedan
  `CommandExt::creation_flags`. (3) „Kraj sesije“ ne postoji kao događaj, jer su
  sesije trajne. Zato gasimo pri zaustavljanju daemona (podrazumevano
  uključeno), dugmetom/komandom i posle N minuta neaktivnosti (podrazumevano
  isključeno). (4) SHA-256 na Linuxu i Windowsu računamo kratom `sha2`, koji je
  već u workspace-u, umesto `shasum`. (5) Na Waylandu nema univerzalnog čistog
  gašenja tuđeg prozora. Tamo za PhotoCraft, FigCraft i SoundCraft prijavljujemo
  da korisnik zatvori prozor ili koristi `--force`. (6) AppImage sam izostavio,
  jer tar.gz pokriva isto, a ima `bin/` sa aplikacijom i CLI-jem zajedno. (7)
  Repo URL za režim iz izvornog koda pretpostavljam kao
  `https://github.com/storytold/<app>` (iz zsync linka u
  `vectorcraft/docs/releasing.md`). To treba proveriti.
---

Preporuka iz razgovora: na Linuxu i Windowsu podrazumevano koristimo zvanične prenosive pakete (Linux `<app>-<v>-linux-<arch>.tar.gz`, Windows `<app>-<v>-windows-<arch>-portable.zip`), koji se samo raspakuju u `~/.craftcrew/apps/<app>/<v>/`, bez instalera i bez admin prava. „Iz izvornog koda“ (git + cargo) je opcija za developera. CraftCrew pamti koje je aplikacije sam pokrenuo i samo njih čisto gasi. Šta sam pretpostavio ili promenio: (1) Za Windows je potrebna zasebna celina „CraftCrew na Windowsu“. Danas ceo stack zavisi od Unixa: IPC preko Unix soketa, `rustix`, `PermissionsExt`, `process_group`, `ps`. Na Linuxu sve osim craftcrew-app već prolazi (`.stepnotch/ci-linux.sh`). Windows deo ne može da se testira na ovom Macu, nego samo `cargo check --target`, a stvarna provera traži Windows mašinu. Taj deo je najveći i najnesigurniji, pa ga možeš isključiti i za sada ostati samo na Linuxu. (2) Job objects sam izbacio. Ne želimo da aplikacije umru zajedno sa daemonom: gasimo ih čisto, preko evidencije o tome ko ih je pokrenuo. Na Windowsu je dovoljan `CREATE_NEW_PROCESS_GROUP` kroz bezbedan `CommandExt::creation_flags`. (3) „Kraj sesije“ ne postoji kao događaj, jer su sesije trajne. Zato gasimo pri zaustavljanju daemona (podrazumevano uključeno), dugmetom/komandom i posle N minuta neaktivnosti (podrazumevano isključeno). (4) SHA-256 na Linuxu i Windowsu računamo kratom `sha2`, koji je već u workspace-u, umesto `shasum`. (5) Na Waylandu nema univerzalnog čistog gašenja tuđeg prozora. Tamo za PhotoCraft, FigCraft i SoundCraft prijavljujemo da korisnik zatvori prozor ili koristi `--force`. (6) AppImage sam izostavio, jer tar.gz pokriva isto, a ima `bin/` sa aplikacijom i CLI-jem zajedno. (7) Repo URL za režim iz izvornog koda pretpostavljam kao `https://github.com/storytold/<app>` (iz zsync linka u `vectorcraft/docs/releasing.md`). To treba proveriti.

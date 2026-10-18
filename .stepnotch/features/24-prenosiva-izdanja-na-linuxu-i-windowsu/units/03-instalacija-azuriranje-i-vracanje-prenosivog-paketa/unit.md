---
schema_version: 1
id: fa3d082f-be8f-4d60-a4be-5bffdd676236
slug: instalacija-azuriranje-i-vracanje-prenosivog-paketa
title: 'Instalacija, ažuriranje i vraćanje prenosivog paketa'
order: 3
status: done
current_iteration: 1
unit_base: d7aa1083bd56d833e913ac67151772b741748d35
git_base: d7aa1083bd56d833e913ac67151772b741748d35
acceptance:
  - >-
    `craftcrew install <app> --yes` na prenosivoj platformi raspakuje lažno
    izdanje u `~/.craftcrew/apps/<app>/<v>/`, piše manifest i `current` (test)
  - >-
    `update` posle novog lažnog izdanja menja `current`, gasi i ponovo pokreće
    aplikaciju koja radi, a `rollback` vraća prethodnu verziju (test)
  - >-
    Pogrešan hash, fajl koji nedostaje u `SHA256SUMS.txt` i tar sa `..` putanjom
    ne menjaju ništa (testovi)
  - '`keep_old_versions` ostavlja tačan broj foldera i nikad ne briše `current`'
  - 'SHA-256 se na Linuxu i Windowsu računa u Rustu (`sha2`), bez `shasum`'
  - '`docs/APPS.md` opisuje prenosivu instalaciju'
priority: normal
tags:
  - linux
  - windows
estimate: null
depends_on: []
checks: []
---

## Context
`crates/craft/src/install.rs` (`prepare`/`execute`) danas preuzima DMG i CLI zip, proverava
ih sa `shasum` prema `SHA256SUMS.txt`, montira DMG sa `hdiutil`, kopira ga sa `ditto` i
čuva stare verzije u `~/.craftcrew/old-versions` (`docs/APPS.md` › How CraftCrew installs,
updates and rolls back). Na Linuxu i Windowsu treba isti tok: preuzimanje, provera, plan sa
koracima, potvrda i čisto gašenje pokrenute aplikacije. Instalacija je samo raspakivanje u
`~/.craftcrew/apps/<app>/<v>/`. Raspored i manifest su opisani u jedinici „Raspored prenosive
instalacije i otkrivanje“: `current` je tekst fajl sa verzijom, a `craftcrew-install.json`
ima `app`, `version`, `source`, `asset`, `sha256` i `installed_at`.

## What to do
1. `prepare` za `Install`/`Update` na Linuxu i Windowsu uzima `release.portable`
   (vidi `Platform` i `parse_for` u `releases.rs`), preuzima ga u
   `~/.craftcrew/cache/downloads/<app>-<v>/` (`curl -fL`, kao sada) i proverava SHA-256.
   Na Linuxu i Windowsu hash računa `sha2` iz workspace-a (`Cargo.toml:55`), a ne `shasum`.
   Na macOS-u može da ostane `shasum`, ali je bolje i tamo preći na `sha2`.
2. Koraci plana su ljudski jezik, kao sada, npr. „I will unpack vectorcraft-0.9.0-linux-
   x86_64.tar.gz into ~/.craftcrew/apps/vectorcraft/0.9.0“.
3. `execute`:
   - pokrenuta aplikacija se čisto gasi preko `manage::stop(.., false)`; ako se ne ugasi,
     ništa se ne menja;
   - raspakuje se u skriveni folder `~/.craftcrew/apps/<app>/.staging-<v>`, sa `tar -xzf` na
     Linuxu i `tar.exe -xf` na Windowsu (bsdtar je na Windows 10+ i čita zip). Ako tar.gz ima
     vodeći folder, skini ga (`--strip-components 1`, posle provere sadržaja sa `tar -tzf`);
   - proverava se da postoji izvršni fajl i piše se manifest;
   - `rename` u `<v>/`, pa `current` dobija novu verziju (upis u privremeni fajl, pa `rename`);
   - aplikacija se ponovo pokreće ako je radila.
4. Vraćanje verzije menja samo `current` na prethodnu sačuvanu verziju. `keep_old_versions`
   briše najstarije foldere `<v>/` osim trenutne.
5. `install-cli` na Linuxu i Windowsu nije potreban, jer je CLI u paketu. Komanda kaže
   „the CLI comes with the app on this platform“ i ništa ne radi.
6. Daemon (`crates/daemon/src/install.rs`) i ekran Ažuriranja koriste isti `Reporter` za
   napredak, bez promena u UI-u osim teksta koraka.

## Details
- Pre bilo kakve izmene se proverava ime fajla: ako ga nema u `SHA256SUMS.txt` ili se hash ne
  slaže, fajl se briše i ništa se ne menja, isto kao danas.
- Tar putanje sa `..` ili apsolutnim putanjama se odbijaju (provera spiska iz `tar -t` pre
  raspakivanja).
- Sve greške su `InstallError` sa porukom za ljude, bez panike.
- `Tools` dobija `tar: PathBuf` (`/usr/bin/tar` na Linuxu; `tar.exe` iz `%SystemRoot%\System32`
  na Windowsu).
- Testkit: `make_fake_release` dobija prenosivu varijantu, tj. tar.gz sa `bin/<app>` kao
  fake-craft i `SHA256SUMS.txt`, servirano preko `file://`. Testovi ne diraju prave
  aplikacije i koriste privremeni `CRAFTCREW_HOME`.
- Logiku plana i raspakivanja napiši tako da se tar.gz grana testira i na macOS-u, gde je
  `/usr/bin/tar` bsdtar i čita tar.gz.
- Ažuriraj `docs/APPS.md` › How CraftCrew installs… novom podsekcijom za Linux i Windows.

## Out of scope
Windows build samog CraftCrew-a (celina „CraftCrew na Windowsu“). deb/rpm/msi/AppImage.
Režim iz izvornog koda.

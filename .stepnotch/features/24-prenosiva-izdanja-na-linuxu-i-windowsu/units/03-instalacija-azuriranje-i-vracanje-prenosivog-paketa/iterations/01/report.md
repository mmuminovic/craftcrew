---
schema_version: 1
iteration: 1
intent: initial
summary: Instalacija, ažuriranje i vraćanje prenosivog paketa (tar u ~/.craftcrew/apps/<app>/<v>/, manifest, current), SHA-256 u Rustu, testovi kao na Linuxu
created_at: 2026-10-19T12:00:00Z
criteria_met: [1, 2, 3, 4, 5, 6]
follow_ups:
  - 'Popravljen test iz jedinice 2 (`apps/craftcrew/tests/updates.rs::the_portable_package_elsewhere`): daemon sa `CRAFTCREW_PLATFORM=linux-*` više ne vidi macOS bundle-ove, pa su aplikacije „available, not installed“. Test je očekivao staro ponašanje i padao je posle jedinice 2; sada je usklađen.'
  - 'Windows grana (`tar.exe` iz `%SystemRoot%\System32`, zip, `<app>.exe`) je napisana, ali nije pokrenuta. CraftCrew se još ne kompajlira za Windows (celina „CraftCrew na Windowsu“).'
  - 'Testovi su pokrenuti na macOS-u (bsdtar), sa `CRAFTCREW_PLATFORM=linux-x86_64` / `platform: LINUX_PLATFORM`. Na pravom Linuxu (GNU tar) nisu pokrenuti. Korišćene su opcije `-tf`, `-xf`, `-C`, `--strip-components` i, u testu, `-czPf`, koje GNU tar takođe ima.'
  - 'Test zlonamernog paketa pravi tar sa `-P` da bi sačuvao `../outside.txt`. Ako GNU tar na Linux CI-ju ipak skine `../` pri pravljenju, test `a_bad_package_changes_nothing` bi pao na poređenju poruke, a ne na samoj proveri.'
---

## Šta je urađeno

**`crates/craft/src/install.rs`**
- `sha256(path)` računa SHA-256 u Rustu (`sha2` iz workspace-a), na svim platformama, pa i na
  macOS-u. `Tools.shasum` je uklonjen i umesto njega je dodat `Tools.tar`: `/usr/bin/tar`, a na
  Windowsu `%SystemRoot%\System32\tar.exe`. Self-update u daemonu koristi isti `sha256`.
- Zajednička provera `check_versions` (install, update, install-cli): već instalirano, ažurno,
  novija instalirana verzija.
- `prepare` na Linuxu i Windowsu (`prepare_portable`):
  - preuzima `SHA256SUMS.txt` i `Release.portable` preko istog `download` i `fetch_verified`
    (pogrešan hash briše fajl, a fajl kog nema u `SHA256SUMS.txt` zaustavlja sve);
  - kad paketa za platformu nema: „release X v has no package for linux-x86_64“;
  - koraci su ljudskim jezikom: unpack, „becomes the current version … stays … for a rollback“,
    brisanje starih verzija i gašenje/ponovno pokretanje kad aplikacija radi;
  - vraćanje verzije bira najnoviji drugi folder; `install-cli` vraća `CliInPackage`.
- `execute` na Linuxu i Windowsu (`change_portable`):
  - aplikacija se gasi čisto, kao i ranije, u `execute`;
  - `unpack_portable`: `tar -tf`, pa `check_entries` odbija apsolutne putanje, slovo diska i `..`
    (`UnsafeArchive`) i utvrđuje da li postoji vodeći folder; zatim
    `tar -xf … -C .staging-<v> [--strip-components 1]` i provera da je aplikacija tu;
  - pišu se manifest (`app`, `version`, `source`, `asset`, `sha256`, `installed_at`) i
    `rename` u `<v>/`, pa `set_current` (privremeni fajl i `rename`);
  - `keep_old_versions` briše najstarije foldere osim trenutnog (`portable_beyond_keep`);
  - vraćanje verzije proverava manifest ciljne verzije i menja samo `current`;
  - `InstallDone` dobija `app_path`, `old_path` i CLI iz paketa (`cli_reports`).
- `portable_versions` i `kept_versions`: daemon (`updates.rs`) iz njih računa „previous“ za
  dugme „Roll back“ i na Linuxu i Windowsu.

**Daemon**: `install-cli` na prenosivoj platformi ne traži izdanje sa GitHub-a. Poruku
`CliInPackage` daje `prepare`. `Reporter` i ekran Ažuriranja nisu menjani; dobijaju nove tekstove
koraka („Unpacking …“, „Making … the current version“).

**Testkit**:
- `make_fake_portable_release(dir, app, version)` pravi pravi tar.gz sa vodećim folderom,
  `bin/<app>` (link na fake-craft), `bin/<app>-cli` (skript za `--version`) i `share/doc/…`, kao i
  `SHA256SUMS.txt`;
- `write_sums` računa SHA-256 sa `sha2`;
- dodat je `LINUX_PLATFORM`.

**Testovi** (svi prošli na macOS-u):
- `crates/craft/tests/install_portable.rs`:
  - `install_update_and_roll_back_a_portable_package` proverava instalaciju, manifest, `current`,
    CLI iz paketa i poruku za `install-cli`, pa ažuriranje dok aplikacija radi (gasi se, pokreće
    ponovo, `ui.inspect` vraća novu verziju) i vraćanje verzije dok radi;
  - `keep_old_versions_never_touches_current` proverava keep = 1 i keep = 0 posle vraćanja verzije;
  - `a_bad_package_changes_nothing` proverava pogrešan hash, fajl kog nema u `SHA256SUMS.txt`,
    tar sa `../outside.txt` i paket bez aplikacije;
  - `a_release_without_this_platforms_package` proverava izdanje bez paketa za platformu.
- `apps/craftcrew/tests/install.rs::a_portable_package_as_on_linux`: `craftcrew install`, pa
  `update`, pa `rollback --yes` sa daemonom na `CRAFTCREW_PLATFORM=linux-x86_64`, plus
  `install-cli`, uz zapise u `updates`.
- Postojeći testovi (macOS DMG, self-update, ažuriranja) su ponovo pokrenuti.

**Dokumentacija**: `docs/APPS.md` › How CraftCrew installs… ima novu podsekciju „Linux and
Windows: portable packages“, a korak 1 kaže da se SHA-256 računa u CraftCrew-u, ne preko `shasum`.

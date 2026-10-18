---
schema_version: 1
iteration: 1
intent: initial
summary: Raspored ~/.craftcrew/apps/<app>/<v>/ sa craftcrew-install.json i current; locate/find_portable/read_portable, CLI iz paketa, fake-craft i testovi
created_at: 2026-10-19T11:00:00Z
criteria_met: [1, 2, 3, 4, 6]
follow_ups:
  - 'Kriterijum 5: testovi su pokrenuti samo na macOS-u. `.stepnotch/ci-linux.sh` nisam mogao da pokrenem (nemam Linux mašinu). Testovi otkrivanja su napisani sa platformom kao parametrom (`Places.platform`, `Os::Linux`), a Linux putanje u testovima koji grade `.app` bundle-ove su pokrivene sa `platform: Some(MAC_PLATFORM)` ili sa `CRAFTCREW_PLATFORM=macos-aarch64` u CLI sandbox-u.'
  - '`find(app, dirs, path)` je zadržan kao pretraga macOS bundle-ova. Nova ulazna tačka za sve platforme je `discover::locate(app, Places, path)`, a pozivaoci koriste `ScanConfig::find(app)`. Ovo je malo odstupanje od teksta jedinice, koji je tražio da `find` bude ulazna tačka.'
  - 'Postojeća poruka `ps -axww -o pid=,command=` nije menjana: Linux CI je već prolazio sa njom (scan testovi nisu na skip listi), pa procps-ng to prihvata. To nisam ponovo proverio na Linuxu.'
  - 'Test daemona `apps.list` na Linuxu sada pravi prenosivu instalaciju umesto bundle-a (`cfg!(target_os = "macos")`). Ta grana nije izvršena ovde.'
---

## Šta je urađeno

**Raspored** (`docs/APPS.md` › Portable installs (Linux, Windows), nova sekcija):
`~/.craftcrew/apps/<app>/<version>/` (Linux/macOS: `bin/<app>` i `bin/<app>-cli`; Windows:
`<app>.exe` i `<app>-cli.exe`), `craftcrew-install.json` i `~/.craftcrew/apps/<app>/current`
(tekst fajl). Raspored Windows zipa je pročitan iz `vectorcraft/packaging/windows/package.ps1:145-162`,
a Linux tar.gz-a iz `packaging/linux/package.sh:84-90`. Oba imaju jedan vodeći folder, koji
sledeća jedinica treba da skine.

**`crates/core/src/paths.rs`**: `Dir::Apps` (`apps`) u `Dir::HOME`.

**`crates/craft/src/discover.rs`**
- `InstallKind { AppBundle, Portable }` i `Installed.kind`. `bundle` je ostao kao ime polja, ali sa
  dokumentacijom „the `.app` bundle, or the root of a portable install“. `bundle_id` je `None` za
  prenosivu instalaciju.
- `find_portable(app, apps_dir, os)`: verzija iz `current` ako njen folder postoji, inače najnovija
  po `version_key`; folderi koji ne izgledaju kao verzija (`.staging-…`) se preskaču.
- `read_portable(app, root, os)` čita manifest. Problemi bez panike: nema manifesta, pokvaren JSON,
  nije objekat, pogrešan `app`, nema `version`, nema izvršnog fajla. Verzija dolazi iz manifesta.
- `locate(app, Places { platform, app_dirs, apps_dir }, path)`:
  - macOS: kao do sada (bundle); bez bundle-a i bez podešene putanje gleda prenosivu instalaciju
    (za režim iz izvornog koda);
  - Linux i Windows: `apps.<app>.path` može biti izvršni fajl ili folder sa `bin/`, a manifest tu
    nije obavezan; inače `find_portable`.
- `portable_executable`, `portable_cli`. `PermissionsExt` je pod `cfg(unix)`, a na Windowsu je
  izvršni svaki `.exe`.

**`crates/craft/src/scan.rs`**: `ScanConfig` je dobio `apps_dir` i `platform`
(`None` = `releases::host_platform()`, što poštuje `CRAFTCREW_PLATFORM`), kao i `ScanConfig::find(app)`
i `ScanConfig::cli(app, installed)`. CLI je redom `cli_path`, pa `<app>-cli` iz prenosive
instalacije (na verziji aplikacije), pa `~/.craftcrew/bin`. `manage::start`, `scan`, daemon
`updates`, `commands` i `official` koriste nove funkcije, a daemon u `scan_config` puni `apps_dir`.

**Konfiguracija**: `Config::default()` i prvi `config.toml` (`config::default_toml()`) na
Linuxu i Windowsu imaju `app_dirs = []` i `install_dir = ""`, uz komentar da je to samo za macOS.
`DEFAULT_TOML` ostaje macOS fajl. Test proverava oba oblika.

**Testkit**: `make_fake_portable_install(home, app, version)` i `MAC_PLATFORM`. fake-craft
prepoznaje aplikaciju i po imenu malim slovima (`bin/lightcraft`, `.exe`), a verziju čita iz
`<root>/craftcrew-install.json`.

**Testovi** (svi prošli na macOS-u):
- unit testovi u `discover.rs`: `portable_installs_by_current_and_by_newest`,
  `broken_portable_installs_are_reported`, `a_configured_portable_path`;
- `apps/craftcrew/tests/apps.rs::a_portable_install_is_found_started_and_quit`: daemon sa
  `CRAFTCREW_PLATFORM=linux-x86_64` nalazi LightCraft 0.6.0 u `~/.craftcrew/apps`, sa CLI-jem iz
  paketa; `craftcrew apps start` ga pokreće sa kanalom, `ui.inspect` vraća verziju 0.6.0 iz
  manifesta, a `apps stop` ga gasi;
- postojeći: `craftcrew-craft` (lib, `scan`, `manage`, `install`), daemon `daemon`, `craftcrew`
  `apps`/`official_mcp`/`commands`/`config`, core `config` i `paths`, testkit.

`docs/ARCHITECTURE.md` opisuje `apps/` u `~/.craftcrew/`.

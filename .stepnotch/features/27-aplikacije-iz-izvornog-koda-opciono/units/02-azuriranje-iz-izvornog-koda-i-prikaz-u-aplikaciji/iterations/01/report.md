---
schema_version: 1
iteration: 1
intent: initial
summary: 'source=git u toku ažuriranja: update gradi novi tag (gasi/pokreće aplikaciju), rollback između foldera bez obzira na izvor, source/commit/build_log u AppStatus i updates.list, ekran Ažuriranja (from source, Build v…, koraci, Open build log), Podešavanja › Source, audit build'
created_at: 2026-10-19T20:00:00Z
criteria_met: [1, 2, 3, 4, 5]
follow_ups:
  - 'Screenshot pravog prozora (`--control 7990`, `ui.screenshot`) nisam napravio. `craftcrew-app` bez `--demo` gasi daemon koji već radi, a sa `quit_on_daemon_stop` i aplikacije koje je CraftCrew pokrenuo, a na ovom Macu je tvoj daemon radio sa pravim aplikacijama. Demo stanje nema aplikaciju iz izvornog koda. Ekrani su pokriveni `egui_kittest` testovima.'
  - 'Vraćanje verzije u prenosivom rasporedu sada radi sa imenima foldera (`from`/`to` su `1.1.0-src` / `1.0.0-src`), pa CLI piše „rollback 1.1.0-src → 1.0.0-src“. Za zvanične pakete na Linuxu i Windowsu folder je i dalje verzija, pa se tu ništa ne menja.'
  - '`build_log` je putanja koju bi izgradnja koristila. Fajl ne mora da postoji pre prve izgradnje te verzije; link se tada otvara bez efekta.'
---

## Šta je urađeno

**Ažuriranje** (`craftcrew update`, `--all`, ekran Ažuriranja): sa `source = "git"` daemon i
dalje čita najnovije izdanje (`releases::check`). Pošto je `prepare` (prethodna jedinica) za
`Update` sa izvorom git preusmeren na `prepare_build`, plan gradi tag `v<nova>`. `execute` pre
izgradnje čisto gasi aplikaciju koja radi, a posle je ponovo pokreće. Tekst koraka je ispravljen
u „quit … before the build“.

**Vraćanje verzije** ide između foldera:
- `prepare_portable` Rollback uzima trenutni folder iz putanje instalacije (`1.1.0-src`) i bira
  prethodni folder bilo kog izvora;
- `change_portable` proverava manifest prema verziji foldera bez `-src`;
- `install::kept_versions` za aplikaciju iz izvornog koda i na macOS-u gleda foldere u
  `~/.craftcrew/apps`, a `updates.list` → `previous` poredi sa trenutnim folderom.

**Proto**:
- `Installed` / `AppStatus` imaju `source` (`AppSource`) i `commit` (kratak, 7 znakova, iz
  manifesta);
- `AppUpdate` ima `source`, `commit` i `build_log` (log izgradnje koju bi ažuriranje napravilo);
- `SourceBuild.log`.
- `craftcrew_craft::short_commit`.

**Audit i updates**: kad plan ima `build`, zapis je `build` (i za `update` sa `source = "git"`),
sa `build: {repo, git_ref, log}` u detaljima; `started` → `ok`/`failed` kao i ranije.

**UI** (samo proto/ipc):
- Ažuriranja: uz instaliranu verziju stoji „from source“ (hover pokazuje commit), dugme „Build
  v<nova>“ umesto „Update to …“, koraci izgradnje se vide kroz postojeći prikaz napretka, a link
  „Open build log“ (`Action::OpenFolder`) otvara log.
- Podešavanja › Per app › „Source“: „Official package“ / „Build from source“ upisuje
  `apps.<app>.source`.

**Testovi**:
- `apps/craftcrew/tests/build.rs::update_and_roll_back_from_source` (lokalni git sa `v1.0.0` i
  `v1.1.0`, lažni cargo, izdanje kao `file://` JSON):
  - `build --ref v1.0.0`, start, i `apps --json` pokazuje `source: git` i commit od 7 znakova;
  - `updates --json` daje `update_available`, `source: git` i `build_log`;
  - `update --yes` gasi aplikaciju, gradi `v1.1.0`, ponovo je pokreće (`current = 1.1.0-src`,
    verzija 1.1.0 radi);
  - `previous = 1.0.0-src`, a `rollback --yes` vraća `current = 1.0.0-src`;
  - audit ima dva `build` zapisa, `updates` tri puta `ok`, a detalji sadrže `action: build` i
    `build.git_ref`.
- `crates/ui-egui/tests/updates_screen.rs::an_app_built_from_source`: „from source“, „Build
  v0.7.0“ (bez „Update to“), korak izgradnje dok traje, i „Open build log“ koji pokreće `open` sa
  putanjom loga.
- `crates/ui-egui/tests/settings_screen.rs`: „Build from source“ za VectorCraft čuva
  `apps.vectorcraft.source = git`.

**Dokumentacija**: `docs/APPS.md` › Building from source (ažuriranje, vraćanje verzije, gde se
vidi) i `docs/GUIDE.md` (red za ekran Ažuriranja).

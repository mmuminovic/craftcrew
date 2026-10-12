---
schema_version: 1
iteration: 1
intent: initial
summary: ork install|update (--all)|install-cli|rollback — preuzimanje u cache/downloads i SHA256 provera pre bilo kakve izmene, lista koraka i potvrda (--yes), regularno zatvaranje i ponovno pokretanje aplikacije, DMG preko hdiutil/ditto sa zamenom i čuvanjem u stare-verzije, CLI u bin/<app>/<v> sa `current`, zapis u updates/audit/apps; ručno instalirani pravi vectorcraft-cli 0.9.0 i LightCraft 0.6.0 (u privremeni folder)
created_at: 2026-10-12T13:44:21Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Ažuriranje i vraćanje prave aplikacije u `/Applications` nisu ručno isprobani: VectorCraft i PhotoCraft su na najnovijim verzijama, a korisnikove aplikacije se ne diraju. Putanju pokrivaju testovi sa pravim DMG-ovima (hdiutil/ditto) i lažnim paketima, a pravi DMG je proveren instalacijom LightCraft-a u privremeni folder."
  - "Preuzimanje preko `curl`-a ne dodaje `com.apple.quarantine`, pa macOS pri prvom otvaranju ne pita kao za fajl iz browser-a. Orkestar sam pokreće `spctl` i upozorava kad Gatekeeper odbije aplikaciju, ali je ne odbija. Ako treba strože, instalaciju odbijenih aplikacija treba blokirati ili tražiti dodatnu potvrdu."
  - "Napredak preuzimanja se ne prikazuje (daemon preuzima ceo fajl, CLI čeka do 60 min). Push događaji sa napretkom bi pomogli u UI-ju (Faza 3)."
  - "`install` i `update` svaki put pitaju GitHub za najnovije izdanje (1 upit po aplikaciji), da bi se instaliralo baš najnovije."
  - "Starije verzije CLI-ja u `~/.orkestar/bin/<app>/` se ne brišu (`keep_old_versions` važi samo za `.app`)."
  - "Jednom (u dodatnom punom pokretanju testova, posle prolaska `cargo xtask ci`) postojeći test `apps/ork/tests/daemon.rs::many_first_calls_at_once_share_one_daemon` iz ranijeg unita je visio duže od 11 minuta: ostao je samo `ork daemon --foreground`, bez klijenata. Prekinut je; posle toga je prošao 5 od 5 puta. Uzrok nije nađen; verovatno je trka pri istovremenom prvom pokretanju daemon-a. Testu treba rok i ispis stanja."
  - "Zatvaranje aplikacije čeka najviše 30 s (`STOP_TIMEOUT`); ako korisnik ne odgovori na pitanje o čuvanju, sve se prekida bez izmena."
---

## Šta je urađeno

### `orkestar-craft::install`
- **`prepare(setup, app, action, release)`** ne menja ništa osim keša preuzimanja:
  - proverava da radnja ima smisla:
    - `install` samo za neinstaliranu aplikaciju;
    - `update` samo kad je izdanje novije (semver), uz posebnu poruku kad je instalirana novija;
    - `install-cli` samo za izdanje iste verzije kao instalirana aplikacija;
    - `rollback` samo kad postoji sačuvana verzija;
  - preuzima `SHA256SUMS.txt`, DMG i CLI zip u `~/.orkestar/cache/downloads/<app>-<v>/` (`curl -fL`, preko `.part` fajla) i proverava ih sa `shasum -a 256`;
  - fajl koji se ne slaže briše se i daje grešku „…fajl je obrisan i ništa nije promenjeno“; fajl kog nema u SHA256SUMS ili izdanje bez SHA256SUMS se ne instaliraju;
  - vraća numerisane korake na srpskom: zatvaranje aplikacije koja radi, premeštanje stare `.app` u `stare-verzije`, kopiranje nove, CLI, brisanje viška starih verzija i ponovno pokretanje.
- **`execute(setup, plan)`**:
  - **Zatvaranje:** aplikacija koja radi zatvara se regularno (`manage::stop`, nikad `force`). Ako ostane otvorena, `StillRunning` („…Prekinuto je i ništa nije promenjeno“).
  - **DMG:**
    - `hdiutil attach -nobrowse -readonly -noautoopen -mountpoint`; `detach` u `Drop` čuvaru, i pri greškama (uz `-force` ako treba);
    - `ditto` u skriveni folder pored odredišta i provera `Info.plist`-a (prava aplikacija, prava verzija).
  - **`spctl -a -vv`:** samo upozorenje.
  - **Zamena:**
    - stara `.app` → `~/.orkestar/stare-verzije/<App>-<v>.app`, nova na njeno mesto (rename; preko `ditto` između volumena);
    - ako nova ne može da se postavi, stara se vraća;
    - višak preko `keep_old_versions` se briše.
  - **CLI:** `ditto -x -k`, a sadržaj `<app>-cli-<v>-macos-universal/` postaje `~/.orkestar/bin/<app>/<v>/`; `current` je relativan link koji se menja atomski. Rezultat beleži šta kaže `--version`.
  - **Rollback:** sačuvana verzija se vraća na mesto, trenutna ide u `stare-verzije`, a CLI `current` na tu verziju ako je sačuvan.
  - **Pokretanje:** aplikacija koja je radila pokreće se ponovo sa kanalom.
  - **Prava:** `EACCES`/`EPERM` (i „Permission denied“ iz `ditto`) daju poruku sa predlogom `install_dir` ili ručne instalacije, bez `sudo`-a.
- **`discover::installed_cli`** prvo gleda `current`, a skrivene i neverzijske foldere preskače.

### Daemon, config i proto
- **Daemon:**
  - **`updates.prepare {app, action}`**:
    - za `install` i `update` pita GitHub za najnovije izdanje odmah, a za `install-cli` izdanje sa tagom instalirane verzije (`updates.release_tag_url`);
    - opis izdanja čuva uz preuzimanja.
  - **`updates.apply {app, action, from_version, to_version}`** radi pod `apps_lock`:
    - ponovo pravi plan iz istih fajlova (ponovo ih proverava) i odbija ako su se verzije promenile;
    - zatim izvršava i beleži: `updates` (`started` → `ok`/`failed`), `audit` (`install`, `update`, `install_cli`, `rollback`), `apps`;
    - čita komande nove verzije ako je aplikacija ponovo pokrenuta i briše preuzimanja drugih verzija te aplikacije.
- **Config:** novi ključ `updates.release_tag_url`, podrazumevano `https://api.github.com/repos/storytold/{app}/releases/tags/v{version}`.
- **Proto:** `InstallAction`, `VerifiedFile`, `InstallPlan` i `InstallDone`.

### CLI
- **Komande:** `ork install <app>`, `ork update <app> | --all`, `ork install-cli <app>`, `ork rollback <app>`, sve sa `--yes`.
- **Pre pitanja „Nastaviti? [d/N]“** prikazuju se proverene datoteke (veličina i SHA256), koraci i upozorenja.
- **Bez terminala i bez `--yes`** komanda odbija, a ništa nije promenjeno (fajlovi su samo preuzeti i provereni).
- **`--all`** ažurira sve instalirane aplikacije za koje ima novo izdanje i pita jednom.

### Testkit
- **`make_fake_release`** pravi lažno izdanje sa:
  - pravim DMG-om (`hdiutil create`) sa lažnim paketom aplikacije;
  - CLI zip-om istog oblika kao zvanični (`ditto --keepParent`, skripta koja odgovara na `--version`);
  - `SHA256SUMS.txt`;
  - JSON odgovorom sa `file://` adresama.
- **DMG-ovi se keširaju** u temp folderu po (aplikacija, verzija), jer `hdiutil create` traje oko 5 s.

## Kriterijumi
1. **Ispunjen.** `ork install`, `ork update <app>|--all` i `ork install-cli` preuzimaju i proveravaju SHA256, prikazuju korake i instaliraju tek uz potvrdu ili `--yes`. Pogrešan SHA256 prekida sve bez izmena: aplikacija ostaje ista, ništa ne ide u `stare-verzije`, loš fajl je obrisan, a u `updates` nema reda. Testovi:
   - `apps/ork/tests/install.rs`: `install_update_and_roll_back` (i odbijanje bez `--yes`), `install_cli_takes_the_installed_versions_release`, `a_wrong_checksum_changes_nothing`, `update_all`;
   - `crates/craft/tests/install.rs`: `a_wrong_checksum_changes_nothing`.
2. **Ispunjen.** Aplikacija koja radi zatvara se regularno, a posle ažuriranja se pokreće sa kanalom.
   - Test `a_running_app_is_asked_to_quit_and_never_killed`: aplikacija sa nesačuvanim izmenama ostaje otvorena, ažuriranje se prekida bez izmena, a proces je živ. SIGTERM se nikad ne šalje.
   - CLI test: ažuriranje VectorCraft-a koji radi.
3. **Ispunjen.**
   - Stara `.app` ide u `~/.orkestar/stare-verzije/<App>-<v>.app` i čuva se `keep_old_versions` (test sa `= 1` i tri verzije).
   - `ork rollback` vraća prethodnu i prebacuje CLI `current`.
   - CLI se raspakuje u `~/.orkestar/bin/<app>/<v>/`.
4. **Ispunjen.**
   - Svi testovi instaliraju u privremeni `install_dir`.
   - Ručno (`docs/SMOKE.md`): `ork install-cli vectorcraft` je preuzeo i proverio pravi `vectorcraft-cli` 0.9.0 (SHA256 iz zvaničnog `SHA256SUMS.txt`), a `vectorcraft-cli --version` daje „vectorcraft-cli 0.9.0“.
   - Dodatno je pravi LightCraft 0.6.0 instaliran iz pravog DMG-a u privremeni folder, a `spctl` je prijavio „accepted, Notarized Developer ID“.

## Provera
- `cargo xtask ci` prolazi. U dodatnom punom pokretanju jedan stariji test daemon-a je visio (follow_ups); posle prekida je prošao 5 od 5 puta.
- Posle testova nije ostala nijedna montirana disk-slika ni proces.
- ArtCraft repoi su čisti, a reference u `docs/APLIKACIJE.md` su ispravne (1135).
- Dokumentacija: `docs/APLIKACIJE.md` § Kako Orkestar instalira, ažurira i vraća verziju i zapis u `docs/SMOKE.md`.

---
schema_version: 1
iteration: 1
intent: initial
summary: orkestar-craft (catalog, discover preko Info.plist, ps, proba kanala, scan), daemon `apps.list` sa upisom u tabelu apps i `ork apps [--json]`; na ovoj mašini VectorCraft 0.9.0 i PhotoCraft 0.7.0 instalirani, ostale 4 ne
created_at: 2026-10-12T11:57:40Z
criteria_met: [1, 2, 3]
follow_ups:
  - "Podrazumevani port DesignCraft-a je 7981, jer je dokumentovani 7979 i VectorCraft-ov. Taj izbor je zapisan u katalogu; dodelu slobodnog porta kad je zauzet radi sledeći task (pokretanje)."
  - "Verzija `<app>-cli` se čita iz foldera `~/.orkestar/bin/<app>/<verzija>/` ili iz imena foldera u kom je `cli_path`. CLI se ne pokreće sa `--version` (otkrivanje ništa ne pokreće), pa za `cli_path` van takvog foldera piše „nepoznata“."
  - "Kanal se proverava i kad aplikacija ne radi. Ako tada port odgovara, u `problem` piše da port koristi nešto drugo; identitet aplikacije na portu se ne proverava, jer `ui.inspect` pravih aplikacija ne vraća ime aplikacije."
---

## Šta je urađeno

### `orkestar-craft` (L1, od workspace crate-ova zavisi samo od proto-a)

**`catalog`**: svih 6 aplikacija iz `docs/APLIKACIJE.md`:
- `.app`, bundle id, `CFBundleExecutable` i `<app>-cli`;
- env za port, token fajl, automation roots i izolovan profil;
- podrazumevani i dokumentovani port, da li traži token, da li kanal podržava automation roots, MCP režim (`--connect`/`--bridge`).

Testovi proveravaju šablone imena, jedinstvene portove i da token traži samo PhotoCraft.

**`discover`**:
- `find` traži `<dir>/<App>.app` u `app_dirs`, redom, ili koristi ručno zadatu putanju (`apps.<ime>.path`).
- `read_bundle` čita `Contents/Info.plist` preko `plist` (`CFBundleShortVersionString`, `CFBundleExecutable`, `CFBundleIdentifier`) i proverava izvršni fajl. Problemi se vraćaju na srpskom: nečitljiv plist, pogrešan bundle id, nema izvršnog fajla.
- `installed_cli` bira najnoviju verziju u `bin/<app>/<ver>/<app>-cli`.

**`process`**: `ps -axww -o pid=,command=` i poklapanje komandne linije sa putanjom izvršnog fajla, uz i bez razrešenih symlinkova (`/var` ↔ `/private/var`). Slične putanje kao `…/VectorCraftHelper` se ne broje.

**`probe`**:
- jedna kratka TCP veza: `auth` ako aplikacija traži token, pa bezopasni `ui.inspect`;
- rezultat je `responds`, `no_answer`, `token_missing` ili `token_rejected`;
- token se uzima iz `apps.<app>.token_file` ili iz `~/.orkestar/tokens/<app>`.

**`scan`**: sve to za 6 aplikacija kao `AppStatus`; ništa ne pokreće i ne gasi.

### `orkestar-proto`
`AppStatus` sada ima putanju, pid, port, `ChannelState`, verziju CLI-ja i `problem`.

### `orkestar-core`
- Novo podešavanje `apps.<ime>.path` (za aplikaciju van `app_dirs`), uz primer u komentarisanom config-u.
- `paths::expand_tilde` i `paths::user_home` (`~` u `app_dirs` i putanjama).

### Daemon i CLI
- Daemon pri startu otvara `orkestar.db`.
- Metoda `apps.list`: čita config, skenira, a u jednoj transakciji upisuje instalirane aplikacije u tabelu `apps` (putanja, verzija, verzija CLI-ja, port, `last_seen`) i briše one kojih više nema. Vraća svih 6 `AppStatus`.
- `ork apps` po aplikaciji ispisuje:
  - verziju i putanju, ili „nije instalirano“;
  - `radi: da (pid N)` ili `ne`;
  - `kanal <port>: odgovara | ne odgovara | traži token… | odbija token`;
  - `<app>-cli: <verzija> | nije instaliran`;
  - `⚠ <problem>`, ako ga ima.

  `ork apps --json` daje isto kao JSON.

### Testkit
- `make_fake_app_bundle` sada pravi `Contents/MacOS/<App>` kao **symlink** na `fake-craft`, a ne shell skriptu sa `exec`. Zato `ps` prikazuje izvršni fajl paketa kao kod prave aplikacije.
- Kad se pokrene pod imenom paketa, `fake-craft` sam zaključuje aplikaciju (iz `argv[0]`) i verziju (iz `Info.plist` u paketu). Postojeći testovi testkit-a prolaze nepromenjeni.

## Kriterijumi
1. `ork apps` prikazuje svih 6 aplikacija sa verzijom i putanjom (ili „nije instalirano“), da li radi (pid), port i stanje kanala, i verziju `<app>-cli`. CLI test proverava ceo izlaz: VectorCraft radi i kanal mu odgovara; PhotoCraft je instaliran i ugašen, sa `photocraft-cli` 0.7.0; ostale četiri nisu instalirane.
2. Ručno pokretanje na ovoj mašini, sa pravim `HOME`, ali sa `ORKESTAR_HOME` i `ORKESTAR_WORKSPACE` u privremenom folderu da se ne pravi pravi `~/.orkestar`:
   ```
   VectorCraft  0.9.0  /Applications/VectorCraft.app
                radi: ne · kanal 7979: ne odgovara · vectorcraft-cli: nije instaliran
   PhotoCraft   0.7.0  /Applications/PhotoCraft.app
                radi: ne · kanal 7878: ne odgovara · photocraft-cli: nije instaliran
   LightCraft   nije instalirano
   DesignCraft  nije instalirano
   EffectCraft  nije instalirano
   FilmCraft    nije instalirano
   ```
   Aplikacije nisu radile i ništa nije pokrenuto ni ugašeno; daemon je posle zaustavljen.
3. Svi testovi koriste lažne `.app` pakete iz testkit-a:
   - `app_dirs` je uvek privremeni folder, a svaka aplikacija ima slobodan port, tako da test nikad ne gleda `/Applications` niti proba port na kom može da radi prava aplikacija;
   - procese pokreće sam test, a ne otkrivanje;
   - test `discovery_starts_and_stops_nothing` posle tri skeniranja proverava da iz paketa radi samo proces koji je pokrenuo test.

## Testovi
- craft: 14 unit testova i 3 integraciona (`tests/scan.rs`):
  - instaliran, radi i odgovara;
  - PhotoCraft token: nema ga, odbijen, pa ispravan;
  - redosled `app_dirs`, ručna putanja, CLI verzija, nepostojeća putanja.
- daemon: `apps_list_scans_and_records_the_installed_apps` (tabela `apps` se puni i prazni) i spisak metoda.
- ork: `tests/apps.rs` (ceo tekstualni izlaz, `--json`, aplikacija dodata ručno preko `apps.<ime>.path`).
- core: `apps.*.path` i `expand_tilde`.
- Ispravljen nestabilan test daemon-a: lock posle zaustavljanja ponekad je trenutak duže zauzet dok druga test nit pokreće proces. Test sada sačeka da se lock oslobodi, kao što to radi i `ork daemon --stop`. Posle ispravke 30 od 30 pokretanja je prošlo.
- `cargo xtask ci` prolazi. Posle testova ne ostaje nijedan lažni ni daemon proces.

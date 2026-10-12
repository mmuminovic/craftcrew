---
schema_version: 1
iteration: 1
intent: initial
summary: orkestar-craft::manage (jedinstveni portovi, PhotoCraft token, automation roots, pokretanje sa kanalom, regularno zatvaranje po aplikaciji, restart uz potvrdu, always-on preko launchctl), daemon apps.status|start|stop|restart|always_on i `ork apps …`; provereno sa pravim VectorCraft-om (docs/SMOKE.md)
created_at: 2026-10-12T12:14:54Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "PhotoCraft nije ručno proveren (nije pokretan). Da njegovo zatvaranje preko macOS-a (`osascript … quit`) pita za čuvanje, izvedeno je iz koda (`guard_window_close`); proveriti pri prvoj prilici (docs/APLIKACIJE.md › Regularno zatvaranje)."
  - "DesignCraft ne pita za čuvanje ni na jedan način. Orkestar koristi `app.quit` samo kad nijedan dokument nije izmenjen, inače zatvaranje preko macOS-a (isto kao Cmd+Q); nesačuvano čuva DesignCraft-ov Recovery (najviše 30 s unazad)."
  - "Automation roots: aplikacije primaju po jedan koren za čitanje i jedan za pisanje (VectorCraft odbija ponovljen flag), pa se od više korena iz config-a koristi samo prvi."
  - "Zatvaranje čeka najviše 30 s, a pokretanje 20 s; vremena nisu u config-u."
  - "`ORKESTAR_OSASCRIPT` i `ORKESTAR_LAUNCHCTL` menjaju alate macOS-a u daemon-u; služe testovima (lažni alati iz testkit-a), pa nisu dokumentovani za korisnike."
---

## Šta je urađeno

### `launchctl setenv` (tačka 4 unit-a), proveravano prvo jer od njega zavisi `always-on`

- VectorCraft nije radio, pa je pokrenut uz izolovan profil.
- `launchctl setenv VECTORCRAFT_CONTROL_PORT 7979` + `open -a` (LaunchServices, kao Dock i Finder; proces bez argumenata) daje kanal na 7979 posle oko 2 s.
- Promenljive su odmah uklonjene, a aplikacija je zatvorena preko kanala.
- **Radi**, pa je dodato `ork apps always-on <app> [--off]`.
- Rezultat je zapisan u `docs/APLIKACIJE.md` § Kako Orkestar pokreće i zatvara aplikacije, a postupak u `docs/SMOKE.md`.

### `orkestar-craft`

**`manage`**:
- `assign_port`:
  - config ili katalog;
  - port druge aplikacije ili zauzet port → sledeći slobodan;
  - daemon upisuje promenjen port u config;
  - DesignCraft u katalogu ima 7981, pa VectorCraft i DesignCraft nikad ne dobiju isti port.
- `ensure_token`: `~/.orkestar/tokens/photocraft.token`, 0600 u folderu 0700, 64 heks znaka iz `/dev/urandom`; postojeći token se zadržava.
- `start`:
  - stanje prema `status_of`; aplikacija koja radi sa kanalom se samo prikači, a ona bez kanala se prijavi greškom koja upućuje na `ork apps restart`;
  - inače pokreće `<App>.app/Contents/MacOS/<exe> --control <port>`, uz `--control-token-file` za PhotoCraft i `--automation-read-root`/`--automation-write-root` za VectorCraft i PhotoCraft (podrazumevano `~` i `~/Orkestar`, koje pravi);
  - novi proces ide u svoju grupu, a stdout i stderr u `~/.orkestar/logs/apps/<app>.log`;
  - iz okruženja uklanja promenljive koje bi protivrečile flagovima;
  - čeka do 20 s da `ui.inspect` odgovori i javlja grešku ako se aplikacija odmah ugasi;
  - proces se posle pokretanja uredno završava, pa daemon-u ne ostaju zombiji.
- `stop`: regularno zatvaranje po aplikaciji (`catalog::Quit`, tabela u `docs/APLIKACIJE.md`):
  - VectorCraft, LightCraft i EffectCraft dobijaju metodu `app.quit`, koja pita;
  - FilmCraft dobija `engine.execute app.quit`, jer metoda ne pita, a komanda pita;
  - PhotoCraft se zatvara preko macOS-a, jer njegov `app.quit` gubi izmene;
  - DesignCraft dobija `app.quit` samo kad su svi dokumenti sačuvani, inače macOS;
  - bez kanala uvek se koristi `osascript` sa putanjom paketa, `ignoring application responses` i `is running`;
  - čeka do 30 s; ako aplikacija i dalje radi, javlja da verovatno čeka korisnika;
  - SIGTERM (`rustix`) šalje samo uz `force`.
- `restart`: aplikacija koja radi traži `confirmed`; prvo se zatvori, pa pokrene sa kanalom.
- `always_on`: `launchctl setenv`/`unsetenv` za `<APP>_CONTROL_PORT`, PhotoCraft-ov token fajl i automation roots env.

**Ostale izmene**:
- `scan`: `AppState` (`not_installed`, `not_running`, `running_without_channel`, `running_with_channel`); port pokrenute aplikacije čita se iz `--control <port>` na komandnoj liniji; podrazumevani token je `<app>.token`.
- `probe::call`: jednokratan zahtev uz `auth`.
- `process::is_alive` i `control_port_from_command`.

### Proto, core, daemon, CLI
- **proto**: `AppState`, `AppStarted`, `AppStopped`, `QuitHow` i `AlwaysOn`.
- **core**: podešavanje `apps.<ime>.always_on`.
- **daemon**:
  - metode `apps.status|start|stop|restart|always_on`; start, stop i restart idu jedan po jedan (`apps_lock`);
  - promenjen port se upisuje u config;
  - pri startu daemon ponovo primenjuje `always_on`.
- **CLI**:
  - `ork apps status <app> [--json]`, `start`, `stop [--force]`, `restart [--yes] [--force]` i `always-on [--off]`;
  - `restart` pita u terminalu („[d/N]“); bez terminala i bez `--yes` odbija, a aplikacija ostaje netaknuta.

### Testkit
- `fake-craft` oponaša način zatvaranja:
  - metoda `app.quit` kod VectorCraft-a, LightCraft-a i EffectCraft-a pita, pa pri izmenjenom dokumentu ne izlazi;
  - `engine.execute app.quit` pita svuda;
  - ostali izlaze odmah.
- `fake_osascript` beleži argumente i gasi samo procese tačno tog lažnog paketa (po putanji).
- `fake_launchctl` samo beleži.
- `unused_port()` daje portove van opsega koji OS dodeljuje za port 0. Time je uklonjena trka u kojoj bi drugi test uzeo tek oslobođen port.

## Kriterijumi
1. `ork apps start <app>` pokreće instaliranu aplikaciju sa `--control <port>` i čeka da kanal odgovori. Portovi su jedinstveni: katalog, unit test `ports_are_unique_between_apps`, integracioni `ports_stay_unique_and_a_taken_port_moves` i CLI `photocraft_token_and_unique_ports`. Ručno: VectorCraft 0.9.0 je pokrenut na 7979.
2. PhotoCraft dobija `--control-token-file ~/.orkestar/tokens/photocraft.token` (fajl 0600, pravi se ako ne postoji). VectorCraft i PhotoCraft dobijaju automation roots iz config-a (podrazumevano `~` i `~/Orkestar`), što je provereno i u logu pravog VectorCraft-a.
3. Aplikacija sa kanalom se samo prikači. Ona bez kanala se prijavljuje; `restart` bez potvrde ništa ne radi, a sa `--yes` je zatvara regularno i pokreće sa kanalom. Pokriveno testovima i ručno: VectorCraft otvoren preko `open -a`, `restart --yes` preko pravog `osascript`.
4. `ork apps stop` zatvara regularno: kanalom ili preko macOS-a, po aplikaciji. Kad aplikacija pita, `ork` javi da čeka, a SIGTERM šalje samo uz `--force`. Svi testovi rade sa lažnim paketima i lažnim `osascript`/`launchctl`. Ručna provera sa pravim VectorCraft-om je u `docs/SMOKE.md`.

## Ručna provera (detalji u `docs/SMOKE.md`)
- Okruženje:
  - pravi `HOME` (da se nađe `/Applications`);
  - `ORKESTAR_HOME`/`ORKESTAR_WORKSPACE` u privremenom folderu;
  - `VECTORCRAFT_CONFIG_DIR` u privremenom folderu, pa korisnikov profil i Data Recovery nisu dirani.
- Pre provere VectorCraft nije radio.
- Provereno: `start`, prikačinjanje, `stop` kanalom, otvaranje preko `open -a` bez kanala, odbijen `start` i `restart`, `restart --yes` preko pravog `osascript` i `always-on` sa pravim `launchctl`.
- Na kraju: VectorCraft ne radi, `launchctl` promenljive su uklonjene, daemon je zaustavljen, privremeni folderi su obrisani.

## Testovi
- craft: 20 unit testova i 8 integracionih (`tests/manage.rs`):
  - pokretanje i prikačinjanje, PhotoCraft token;
  - jedinstveni i zauzeti portovi;
  - aplikacija bez kanala i potvrda;
  - zatvaranje po aplikaciji, čekanje korisnika i `--force`;
  - neinstalirane aplikacije;
  - `always-on`.
- ork CLI: start/status/stop, token i jedinstveni portovi, potvrda za restart, `always-on` i ponovna primena pri startu daemon-a.
- Svi testovi radi pet puta zaredom bez greške; posle njih ne ostaje nijedan proces.
- `cargo xtask ci` prolazi. Reference u `docs/APLIKACIJE.md` su ponovo proverene (1129, sve postoje), a ArtCraft repoi su čisti.

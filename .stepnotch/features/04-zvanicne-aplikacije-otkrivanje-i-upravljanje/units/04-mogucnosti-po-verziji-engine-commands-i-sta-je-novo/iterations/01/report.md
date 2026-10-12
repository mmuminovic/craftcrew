---
schema_version: 1
iteration: 1
intent: initial
summary: engine.commands se čita pri pokretanju i pri svakoj novoj vezi i čuva po (aplikacija, verzija); svaka komanda je razvrstana na čitanje / izmenu / rizično (liste iz docs/APLIKACIJE.md, pa pravila po imenu); `ork app <app> commands` i `ork app <app> diff`; provereno sa pravim VectorCraft-om 0.9.0 (1007 komandi)
created_at: 2026-10-12T13:06:48Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "`tools_json` (spisak alata zvaničnog `<app>-cli mcp`) se još ne popunjava. Tabela i kod ga čuvaju pri ponovnom čitanju komandi; puni ga task o prosleđivanju zvaničnog MCP-a (Faza 2)."
  - "Razvrstavanje je statično i ne gleda parametre. Komanda rizična samo uz neke parametre (`force: true`, `path` van `~/Orkestar`, `mode: \"move\"`) vodi se kao rizična, a uslov je u napomeni. Zbog toga su i svi save/export, kao i PhotoCraft-ov i LightCraft-ov `ui.screenshot` (uz `path`), rizični. Proveru parametara treba da uradi politika dozvola."
  - "Verzija se čita iz `Info.plist` instaliranog paketa. Ako se aplikacija ažurira dok radi, stari proces bi pri sledećoj novoj vezi dobio spisak pod novom verzijom. Ispravlja se sa `ork app <app> commands --refresh` posle ponovnog pokretanja."
  - "Pravila po imenu su podešena prema celom spisku VectorCraft-a 0.9.0. Spiskovi ostalih aplikacija (PhotoCraft 0.7.0 je instaliran, ostale nisu) nisu ručno pregledani, pa njihove komande van dokumenta mogu biti pogrešno razvrstane."
  - "`diff` poredi samo sačuvane verzije, pa stara verzija mora biti pročitana dok je bila instalirana. Za verzije koje Orkestar nije video, spisak bi mogao doći iz izdanja (task o ažuriranjima)."
  - "`ork apps start` sada čeka i čitanje spiska (kod VectorCraft-a ispod sekunde, 1007 komandi). Greška pri čitanju se samo beleži u log i ne ruši pokretanje."
---

## Šta je urađeno

### `orkestar-proto`
- `CommandKind`: `read`, `modify`, `risky`, sa srpskim oznakama „čitanje“, „izmena“ i „rizično“.
- `Risk` prati kolone `docs/APLIKACIJE.md` § Rizične radnje: `quit`, `discard`, `overwrite`, `files`, `code`, `profile` i `outside`, sa srpskim opisom.
- IPC tipovi:
  - `CommandInfo`: id, naziv, meni, prečica, parametri, `enabled`, `ui`, vrsta, rizik, napomena i osnova razvrstavanja;
  - `AppCommands`;
  - `CommandsDiff` sa `added`, `removed` i `changed`.
- Tipovi su u proto-u da bi ih kasnije koristili politika dozvola (core) i UI.

### `orkestar-craft::capabilities`
- **`fetch`**: `engine.commands` je čitanje, pa dobija jedan ponovni pokušaj.
- **`parse`**: normalizuje odgovor (niz objekata kao kod svih šest aplikacija, gola imena ili `{commands: […]}`), sortira po id-ju i uklanja duplikate.
- **`classify(app, id)`**, prvo pravilo koje se poklopi važi:
  1. **Liste iz dokumenta** za svaku aplikaciju, prepisane iz odeljaka „Rizične radnje“ u `docs/APLIKACIJE.md`, sa uslovom kao napomenom. Liste podržavaju prefiks (`file.export*`, `help.*` kod DesignCraft-a). Tu su i komande koje dokument opisuje kao bezopasne iako im ime zvuči opasno (LightCraft `photo.deletePermanently`, `keyword.purgeUnused`; EffectCraft `file.incrementAndSave`).
  2. **Pravila po imenu** (spisak u `docs/APLIKACIJE.md` § Kako Orkestar zna šta koja verzija ume):
     - čitanje: `inspect`, `list`, `get`, `info`… i `*List`;
     - rizično: gašenje, zatvaranje i odbacivanje na nivou dokumenta, revert, save/export van `ui`/`clipboard`/`select`/`view`/`object`, brisanje sačuvanih stvari (preseti, modeli, biblioteke, keš…), uninstall, plug-in-ovi i skripte, install/download, prefs, prečice i uvoz preseta, štampa i izlazak van aplikacije;
     - otvaranje dijaloga nije rizično, rizična je potvrda;
     - brisanje sloja, oblika ili swatch-a ostaje izmena.
  3. **Sve ostalo je izmena.**
- **`filter`**: tekst u id-ju ili nazivu, bez obzira na velika i mala slova.
- **`diff`**: nove, uklonjene i promenjene komande (parametri, naziv, razvrstavanje); `enabled` se ne poredi.
- **`ControlClient::connections()`**: broj uspostavljenih veza. Po promeni daemon vidi da je aplikaciju dosegao iznova (ponovo pokrenuta ili ažurirana).

### Daemon (`crates/daemon/src/commands.rs`)
- **Pri povezivanju:**
  - posle `apps.start` i `apps.restart` čita `engine.commands` ako za instaliranu verziju spisak nije sačuvan;
  - isto radi posle svakog poziva aplikaciji koji je otvorio novu vezu (`app_calls::run`). Tako se primeti i ažuriranje kad je aplikacija ponovo otvorena mimo Orkestra.
  - Spisak se čuva u `capabilities` (aplikacija, verzija), a sačuvan `tools_json` ostaje.
  - Greške se samo beleže u log.
- **`app.commands {app, version?, filter?, refresh?}`**:
  - podrazumevano daje instaliranu verziju, iz baze, pa radi i kad aplikacija ne radi;
  - ako spisak nije sačuvan, a aplikacija radi sa kanalom, čita ga;
  - inače poruka navodi sačuvane verzije i `ork apps start <app>`.
- **`app.diff {app, old, new}`**: poredi dve sačuvane verzije.
- **`orkestar-core::time`**: UTC datumi bez dodatnog crate-a (prebačeno iz `app_calls`), za naziv snimka i „pročitano …“ u CLI-ju.

### CLI
- **`ork app <app> commands [--filter TEKST] [--version V] [--refresh] [--json]`**:
  - zaglavlje sa brojem komandi po vrsti i vremenom čitanja;
  - zatim po red za svaku komandu: vrsta, id, naziv, a za rizične razlog i napomena.
- **`ork app <app> diff <STARA> <NOVA> [--json]`**: redovi `+` / `-` / `~`. Srpski oblici brojeva su ispravni („1 nova, 2 nove, 9 uklonjenih“, „4 komande“, „11 komandi“).

### Testkit
- Lažni paket može da dobije svoj `engine.commands` (`set_fake_bundle_commands`, fajl `Contents/Resources/fake-commands.json`).
- `make_fake_app_bundle` se može ponoviti preko postojećeg paketa sa drugom verzijom, što oponaša ažuriranje.

## Kriterijumi
1. **Ispunjen.** Daemon čita `engine.commands` pri pokretanju i pri novoj vezi sa novom verzijom i čuva ga po (aplikacija, verzija).
   - Test `commands_are_read_on_connecting_and_kept_per_version`: start čuva 0.9.0, a posle „ažuriranja“ start čuva i 0.10.0.
   - Test `an_update_is_noticed_on_the_next_connection`: aplikacija je ažurirana i otvorena mimo Orkestra, a sledeći `ork app … inspect` pročita novi spisak.
   - Test `photocraft_commands_over_its_token`: čitanje uz token.
2. **Ispunjen.** `ork app <app> commands [--filter] [--json]` i `ork app <app> diff <stara> <nova>` (uz `--json`) pokriveni su CLI testovima: tačan ispis, filter, verzija koja nije sačuvana, poređenje iste verzije, `--refresh` bez aplikacije.
3. **Ispunjen.** Svaka komanda je razvrstana, a testovi u `capabilities.rs` pokrivaju:
   - prednost liste iz dokumenta nad pravilima;
   - 45 slučajeva pravila po imenu, uključujući one koji ne smeju biti rizični;
   - da svaka stavka liste daje svoj rizik (nijedan prefiks je ne zaklanja);
   - da je svaka stavka navedena u odeljku svoje aplikacije u `docs/APLIKACIJE.md`;
   - parsiranje, filter i `diff`.
4. **Ispunjen.** Prikazane su komande pravog VectorCraft-a 0.9.0: 1007 komandi, od toga čitanje 54, izmena 877, rizično 76.
   - Svih 25 komandi iz dokumenta postoji u 0.9.0.
   - Ceo spisak je pregledan, a pravila po imenu su ispravljena (`docs/SMOKE.md`).

## Testovi i provera
- `cargo xtask ci` prolazi.
- Ceo `cargo test --workspace` je prošao još 3 puta zaredom.
- Posle testova i ručne provere ne radi nijedna aplikacija, `fake-craft` ni daemon. Port 7979 je slobodan, a privremeni folder je obrisan.
- ArtCraft repoi su čisti; u njima su samo čitani fajlovi, za oblik `engine.commands`.
- Reference u `docs/APLIKACIJE.md` su ponovo proverene (1135, sve postoje).
- Postojeći test `the_window_is_raised_only_when_asked` sada preskače `engine.commands`, jer start čita spisak.

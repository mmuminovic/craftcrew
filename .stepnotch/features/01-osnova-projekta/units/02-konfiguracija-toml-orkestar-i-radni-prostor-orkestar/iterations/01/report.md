---
schema_version: 1
iteration: 1
intent: initial
summary: Tipovi u orkestar-proto, paths (~/.orkestar 0700, ~/Orkestar), Config sa komentarisanim config.toml, get/set/save preko toml_edit uz validaciju na srpskom i `ork config get|set|path`; cargo xtask ci prolazi
created_at: 2026-10-12T10:56:13Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "`~` u putanjama iz konfiguracije (`app_dirs = [\"~/Applications\"]`) se ovde ne razvija; to radi task koji ih prvi koristi (otkrivanje aplikacija)."
  - "Nepoznati ključevi u ručno menjanom config.toml se tiho ignorišu (radi kompatibilnosti sa novijim verzijama); `ork config set` ih odbija. Upozorenje za verovatne greške u kucanju nije urađeno."
  - "Kasniji task pominje `ork config set apps.<ime>.path …`; polje `path` nije bilo u ovom tasku pa ga `[apps.<ime>]` još nema (dodaje se u KEYS i AppConfig kad zatreba)."
  - "`ork config` za sada radi direktno sa fajlom; prelazak na daemon (`config.get/set`) je deo taska za daemon."
---

## Šta je urađeno

### `orkestar-proto`
`AgentKind` (`claude`, `codex`), `PermissionMode` (`read`, `standard`, `auto`, `dangerous`;
podrazumevano `standard`), `CraftApp` (`vectorcraft` … `filmcraft`), `RunMode` (`per_app`,
`single`; podrazumevano `per_app`). Pravi ih jedan makro `named_enum!`, pa isto ime važi za
serde, `Display`, `FromStr` i `NAMES`/`ALL`. Serde je ručno napisan preko `FromStr`, pa i
greška iz fajla glasi na srpskom: `nepoznata vrednost „x“ za režim dozvola; dozvoljene
vrednosti: read, standard, auto, dangerous` (`ParseError`, thiserror). Napomena: za
`CraftApp` serde `snake_case` bi dao `vector_craft`, pa su imena zadata eksplicitno
(`vectorcraft`, kao u tasku).

### `orkestar-core::paths`
- `orkestar_home()` (`$ORKESTAR_HOME` ili `~/.orkestar`) i `workspace_dir()`
  (`$ORKESTAR_WORKSPACE` ili `~/Orkestar`). Prazna promenljiva = nije postavljena, relativna
  putanja postaje apsolutna, bez `HOME` greška na srpskom.
- `Paths`: `config_file()`, `db_file()`, `socket()`, `dir(Dir)` za `bin/`, `tokens/`,
  `stare-verzije/`, `cache/`, `logs/`, `prompts/`, `zadaci/`, `razmena/`, `snimci/`.
  Folderi se prave po potrebi (`ensure(Dir)`, `ensure_home()`, `ensure_workspace()`);
  `~/.orkestar` i `tokens/` dobijaju 0700 (i kad već postoje). Bez `unsafe` (std
  `DirBuilderExt`/`PermissionsExt`).

### `orkestar-core::config`
- `Config` (serde, `#[serde(default)]` na svakoj strukturi) sa svim poljima i podrazumevanim
  vrednostima iz taska: `app_dirs`, `install_dir`, `[concurrency]`, `default_agent`,
  `default_mode`, `default_permission`, `confirm_dangerous`, `max_turns`,
  `approval_timeout_s`, `[apps.<ime>]` (`control_port`, `token_file`,
  `automation_read_roots`, `automation_write_roots`, `default_permission`, `cli_path`),
  `[updates]`, `[ui]`.
- `DEFAULT_TOML`: fajl koji se pravi pri prvom pozivu, sa komentarima na srpskom i
  primerom `[apps.photocraft]`; test proverava da je jednak `Config::default()`.
- `init(paths)` pravi `~/.orkestar` (0700) + `config.toml` (ako ne postoji, `create_new`) i
  `~/Orkestar` sa `zadaci/`, `razmena/`, `snimci/`. `load_config(paths)` = `init` + čitanje.
- `get(paths, key)`: efektivna vrednost po tačkastoj putanji (iz fajla ili podrazumevana);
  tekst bez navodnika, ostalo kao TOML, tabele (`concurrency`, `apps`) kao TOML odeljak.
  Poznato a nepostavljeno podešavanje → `None`.
- `set(paths, key, value)`: tabela `KEYS` zna vrstu svakog podešavanja (tekst, lista, bool,
  ceo broj sa opsegom, izbor), pa se unos sa komandne linije pretvara u TOML vrednost (liste
  kao `a,b` ili `["a","b"]`, tekst i sa navodnicima). Upis preko `toml_edit` čuva komentare i
  dekor vrednosti (i komentar na kraju reda). Ceo novi fajl se ponovo parsira i proverava pre
  upisa; ako ne bi mogao da se učita, stari fajl ostaje netaknut. Upis je atomičan (tmp +
  rename, prati symlink, čuva prava).
- `save(paths, &Config)`: spaja `Config` u postojeći dokument — menja samo vrednosti koje su
  se promenile (i čuva njihov zapis i komentare), dodaje nove (tabele na kraj fajla), uklanja
  poznata podešavanja kojih više nema; nepoznati ključevi ostaju.
- Greške (`ConfigError`, thiserror) na srpskom, sa poljem i dozvoljenim vrednostima:
  `neispravna vrednost „ponekad“ za „default_permission“; dozvoljene vrednosti: read,
  standard, auto, dangerous`, `nepoznato podešavanje „x“; postoje: …`, `nepoznata aplikacija
  „gimp“ u „apps.gimp.control_port“; dozvoljene vrednosti: vectorcraft, …`. Iste poruke (uz
  putanju fajla) važe i za ručno izmenjen `config.toml` pri učitavanju.
- `toml` sa `preserve_order`, da `get` tabele ispisuje redosledom iz fajla.

### CLI
`ork config path` (pravi fajl ako ne postoji i ispisuje putanju), `ork config get <KLJUČ>`
(nepostavljeno → `greška: „…“ nije postavljeno`, izlaz 1), `ork config set <KLJUČ>
<VREDNOST>` (ispisuje `ključ = vrednost`). Pomoć za sve komande je na srpskom (Komande,
Argumenti, Opcije, primeri za `set`); usage glavne komande ažuriran na `ork [OPCIJE]
[KOMANDA]` (follow-up iz prošlog taska).

## Testovi (AC 4)
- `orkestar-proto`: 3 testa (imena tamo-nazad, srpska greška, podrazumevane vrednosti).
- `orkestar-core`: 22 testa u `tempfile` folderima preko `Paths::new(...)` (env se u testovima
  ne menja jer je `set_var` `unsafe`): pravljenje fajla i radnog prostora, 0700, čuvanje
  komentara, sve vrste neispravnih vrednosti, nepoznati ključevi/aplikacije, ponovna provera
  celog fajla pre upisa, ručne greške u fajlu, `save` spajanje, `KEYS` tačno odgovara `Config`.
- `apps/ork/tests/config.rs`: 5 integracionih testova pokreću `ork` sa privremenim `HOME`,
  `ORKESTAR_HOME` i `ORKESTAR_WORKSPACE` (i jedan bez `ORKESTAR_*`, sa privremenim `HOME`,
  za `~/.orkestar` / `~/Orkestar`). Pokrivaju AC 1–3 doslovno.
- Provereno da pravi `~/.orkestar` i `~/Orkestar` nisu napravljeni.

`cargo xtask ci` prolazi (fmt, clippy -D warnings, svi testovi, layers).

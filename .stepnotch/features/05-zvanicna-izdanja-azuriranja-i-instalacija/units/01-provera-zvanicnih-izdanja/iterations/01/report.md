---
schema_version: 1
iteration: 1
intent: initial
summary: orkestar-craft::releases (sistemski curl, parsiranje GitHub izdanja, prepoznavanje DMG/CLI zip/SHA256SUMS, semver), keš u tabeli `releases` (migracija 2), daemon `updates.list` i `ork updates [--refresh] [--json]`; provereno sa pravim GitHub-om (VectorCraft 0.9.0 i PhotoCraft 0.7.0 najnovije, ostale dostupne)
created_at: 2026-10-12T13:16:13Z
criteria_met: [1, 2, 3]
follow_ups:
  - "Orkestar proverava samo kad se pozove `ork updates`, pa korisniku još ništa ne javlja samo od sebe. Za obaveštenje (npr. u desktop aplikaciji) potrebni su provera u pozadini daemon-a na `check_every_hours` i Push događaj."
  - "Ne koriste se uslovni upiti (`ETag`/`If-None-Match`, odgovor 304 se ne računa u limit od 60 na sat). Keš ih zasad čini nepotrebnim."
  - "Čita se samo `/releases/latest` (bez draft i pre-release izdanja); istorija izdanja se ne čita."
  - "Instalirana verzija `<app>-cli` se ne poredi sa izdanjem. To pripada sledećem tasku (instalacija aplikacije i CLI-ja iz istog izdanja)."
  - "Pauza posle neuspele provere (15 min) nije u config-u."
---

## Šta je urađeno

### `orkestar-craft::releases`
- **`fetch`**:
  - pokreće `curl -fsSL --max-time 20 -H "User-Agent: orkestar" <url>` (sistemski `/usr/bin/curl`; `ORKESTAR_CURL` samo za testove) i vraća JSON;
  - neuspeh prevodi na srpski: nema mreže, nema veze, istek od 20 s, TLS, 403/429 („bez prijave dozvoljava 60 upita na sat“), 404, fajl koji se ne može pročitati.
- **`parse`**:
  - čita `tag_name` (verzija je tag bez `v`), `name`, `published_at`, `html_url` i `assets[].name`/`browser_download_url`/`size`;
  - DMG, CLI zip i `SHA256SUMS.txt` prepoznaje po tačnom imenu za tu aplikaciju i verziju, pa se CLI zip druge verzije ne računa.
- **`Version`**: semver sa pre-release redosledom po semver.org § 11; `v` i `+build` se ne gledaju.
- **`update_state`** daje stanje: najnovija, dostupno ažuriranje, dostupna (nije instalirana), instalirana je novija ili nepoznato.

### Proto i core
- **Proto**: `Release`, `ReleaseAsset`, `UpdateState` (sa srpskim oznakama) i `AppUpdate`.
- **Core, migracija 2**: tabela `releases` (app, source, release_json, checked_at, attempted_at, error). Repo ima `get_release_check`, `put_release` i `put_release_error`; neuspela provera zadržava poslednje poznato izdanje.

### Daemon i CLI
- **Daemon** `updates.list {refresh?}`:
  - aplikacije kojima je keš zastareo, nikad nisu proverene ili im je promenjen `release_url` proverava istovremeno;
  - posle neuspele provere čeka 15 min, osim uz `refresh`;
  - instaliranu verziju čita iz `Info.plist`.
- **CLI** `ork updates [--refresh] [--json]`:
  - tabela: aplikacija, instalirano, najnovija, izdata, DMG, CLI zip, SHA256SUMS, stanje;
  - ispod tabele idu greške uz napomenu da je prikazano poslednje poznato izdanje i podatak da li je odgovor iz keša (sa vremenom provere).

### Testkit
- `fixtures/releases/<app>.json`: pravi odgovori `api.github.com` od 2026-10-11, skraćeni na polja koja Orkestar čita, uz po jedan Linux i Windows paket da se vidi da se ne računaju.
- `write_releases` pravi `file://` šablon za `release_url`; `release_at` daje izdanje pomereno na drugu verziju.
- `fake_curl` beleži pozive i prosleđuje ih pravom curl-u, pa testovi broje upite. `Sandbox` ga uvek koristi.

## Kriterijumi
1. **Ispunjen.** `ork updates [--refresh]` prikazuje za svih 6: instaliranu verziju, najnovije zvanično izdanje, datum izdanja i da li postoje DMG, CLI zip i SHA256SUMS. Testovi: `all_six_installed_and_latest` (tačan ispis i JSON), `a_new_release_and_a_failed_check`, `nothing_known_yet_and_no_network`.
2. **Ispunjen.** Pravi GitHub 12. 10. 2026: VectorCraft 0.9.0 i PhotoCraft 0.7.0 su „najnovija“, a LightCraft 0.6.0, DesignCraft 0.6.0, EffectCraft 0.8.0 i FilmCraft 0.6.0 „dostupna, nije instalirana“, svi izdati 2026-10-11 i sa sva tri fajla (`docs/SMOKE.md`). Isti ispis daje test sa fixture-ima.
3. **Ispunjen.**
   - Keš poštuje `check_every_hours`: drugi poziv ne pravi upite, `--refresh` ih pravi, a posle zastarevanja keša (test pomera vreme provere 2 h unazad, uz `check_every_hours = 1`) upiti se ponavljaju.
   - Neuspela provera prikazuje poslednje poznato stanje i ne ponavlja se odmah.
   - Svi testovi koriste lokalne `file://` fixture-e preko `release_url`, bez mreže. Lažni curl beleži tačne argumente.

## Provera
- `cargo xtask ci` prolazi, a ceo `cargo test --workspace` je prošao još 3 puta zaredom.
- Prema GitHub-u je poslato 12 upita: 6 za pregled pravih odgovora pre izrade i 6 u ručnoj proveri. Drugi poziv je bio iz keša.
- Ne radi nijedna aplikacija ni daemon, ArtCraft repoi su čisti, a reference u `docs/APLIKACIJE.md` su ispravne (1135).
- Dokumentacija: `docs/APLIKACIJE.md` § Kako Orkestar proverava zvanična izdanja (sa pravim tagovima i datumima) i zapis u `docs/SMOKE.md`.

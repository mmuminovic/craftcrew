---
schema_version: 1
iteration: 1
intent: initial
summary: "Ekran Ažuriranja: tabela (aplikacija, instalirano, najnovije zvanično, <app>-cli, akcija Najnovije / Instaliraj / Ažuriraj / Vrati prethodnu), sve preko updates.prepare pa dijalog potvrde sa proverenim fajlovima (SHA256), koracima i upozorenjem za otvorenu aplikaciju, pa updates.apply; napredak uživo preko novog Push::Progress iz craft::install; broj dostupnih ažuriranja u levom meniju"
created_at: 2026-10-12T18:45:11Z
criteria_met: [1, 2, 3]
follow_ups:
  - "Novo u protokolu: Push::Progress(InstallProgress {app, action, step, done, total}) i AppUpdate.previous (verzija za vraćanje iz stare-verzije). craft::install::Setup ima Reporter: koraci prepare/execute i bajtovi preuzimanja (iz veličine .part fajla, na 250 ms)."
  - "Broj u meniju broji „dostupno ažuriranje“ i „dostupno, nije instalirano“, kao u skici (4). Ako treba samo ažuriranja instaliranih, to je izmena jedne linije (updates_screen::available)."
  - "Tokom žive provere (privremeni ORKESTAR_HOME, lažne aplikacije i izdanja na file://) dva puta je primenjena radnja (vraćanje, pa ažuriranje) koju moj skript nije potvrdio. Ponovljeno sa debug ispisom: dijalog se nikad ne potvrđuje sam (clicked=false, nema klika). Najverovatnije su to bili pravi klikovi u prozoru otvorenom na ekranu. Sve je bilo u privremenom folderu sa lažnim aplikacijama. Test sa lažnim daemon-om potvrđuje da bez klika na „Potvrdi …“ nema updates.apply."
  - "Usput ispravljeno: odgovor doctor-a (stiže kasno) više ne pregazi novije stanje aplikacija i ažuriranja iz apps.list i push-eva. Zbog toga je prozor posle povezivanja do 10 s pokazivao prazan spisak aplikacija."
  - "Automatska ažuriranja bez pitanja su van opsega."
---

## Šta je urađeno

### Napredak instalacije (craft → daemon → prozor)
- **`orkestar-craft::install`:** `Reporter` u `Setup` (podrazumevano niko ne sluša). Javljaju se:
  - „Preuzimam <fajl>“ sa bajtovima (curl radi u pozadini, a veličina `.part` fajla se šalje na svakih 250 ms);
  - „Proveravam SHA256 …“, „Zatvaram …“, „Kopiram … iz DMG-a“, „Proveravam potpis (Gatekeeper)“;
  - „Menjam … stara verzija ide u …“, „Postavljam <app>-cli …“, „Vraćam …“, „Ponovo pokrećem …“.
- **Daemon:** svaki korak `updates.prepare` i `updates.apply` se šalje svim klijentima kao `Push::Progress`. `updates.list` daje i `previous` (najnovija sačuvana verzija osim instalirane).

### Ekran Ažuriranja (`updates_screen.rs`)
- **Zaglavlje:** „Zvanična izdanja, provereno pre N min“ i „Proveri sada“ (`updates.list {refresh: true}`). Pri otvaranju ekrana stiže `updates.list` bez osvežavanja.
- **Tabela:**
  - kolone: Aplikacija (⚠ sa tooltip-om kad provera nije uspela), Instalirano, Najnovije zvanično;
  - MCP CLI: `<app>-cli <v>`, ili „nije instaliran“ sa „Instaliraj“ (`install_cli`);
  - akcija: „Najnovije“, „Instaliraj <v>“, „Ažuriraj na <v>“, „Novija od zvanične“, plus „Vrati prethodnu (<v>)“ kad postoji sačuvana verzija.
- **Svaka akcija** prvo radi `updates.prepare` (preuzimanje i provera SHA256), pa dijalog:
  - naslov po radnji („Ažurirati VectorCraft sa 0.9.0 na 0.10.0?“);
  - provereni fajlovi „ime · veličina · SHA256 4082ea61…“;
  - numerisani koraci iz plana: zatvaranje, gde ide stara verzija, kopiranje, CLI, ponovno pokretanje;
  - upozorenje kad je aplikacija otvorena;
  - upozorenja iz plana, pa „Potvrdi ažuriranje / instalaciju / vraćanje“ ili „Otkaži“.
  Tek tada ide `updates.apply`.
- **Uživo, u redu tabele i na kartici ekrana Aplikacije:** spinner i trenutni korak, traka napretka za preuzimanje, pa rezultat (gde je stara verzija) i upozorenja posebno, žuto.
- **Levi meni:** broj na „Ažuriranja“ (ažuriranja plus instalacije koje čekaju).

## Provera
- **Živo, sa pravim daemon-om** (privremeni dom, lažni VectorCraft 0.9.0 i izdanja 0.10.0 i LightCraft 0.6.0 na file://, `app_dirs` i `install_dir` u privremenom folderu):
  - `ui.screenshot` tabele (uporedivo sa skicom);
  - dijalog ažuriranja sa SHA256, koracima (stara verzija u `stare-verzije/VectorCraft-0.9.0.app`) i upozorenjem jer je VectorCraft bio pokrenut;
  - napredak uživo („Kopiram VectorCraft 0.10.0 iz DMG-a“);
  - kraj: 0.10.0, `vectorcraft-cli 0.10.0`, „Vrati prethodnu (0.9.0)“, a broj u meniju pao je sa 2 na 1.
  - Usput ispravljeno: dugačke greške provere, glifovi → i ✓, upozorenja u zelenom tekstu.
- **kittest, `tests/updates_screen.rs`:**
  - lažni daemon: tabela, broj 2, dijalog ažuriranja (fajl sa SHA256, korak, upozorenje), 20 frame-ova bez `updates.apply`, pa potvrda;
  - tokom apply-a `Push::Progress` daje korak i traku na 50 %, a posle rezultat i upozorenje;
  - vraćanje sa sopstvenim pitanjem pa Otkaži (bez apply-a), `install_cli` i „Proveri sada“.
- **craft test** `each_step_is_told` i **ork test** (`install.rs`): push-evi napretka stižu pretplaćenom klijentu, a `previous` je 0.9.0 posle ažuriranja.
- `cargo xtask ci`: sve provere su prošle.

---
schema_version: 1
iteration: 1
intent: initial
summary: ControlClient (auth, 55 s, ponovno povezivanje, izmene se nikad ne ponavljaju, PhotoCraft poslovi), daemon app.call|inspect|screenshot sa zapisom u zadatke i `ork app <app> call|inspect|screenshot`; snimak prozora pravog VectorCraft-a nije uspeo jer je prozor bio pokriven
created_at: 2026-10-12T12:48:51Z
criteria_met: [1, 2, 3]
follow_ups:
  - "Kriterijum 4 nije ispunjen: `ork app vectorcraft screenshot` sa pravim VectorCraft-om vraća `no frame was presented`, jer je prozor bio pokriven igrom preko celog ekrana (prednji proces `LeagueofLegends`). Pokušaji sa `--focus` i AppleScript `activate` nisu uspeli, pa su prekinuti da se korisnik ne ometa. Sa pravim VectorCraft-om provereni su `inspect`, `call` (čitanje i `file.new`) i `ui.render` (PNG 320×200). Ponoviti kad je prozor vidljiv: `ork apps start vectorcraft && ork app vectorcraft screenshot && ork apps stop vectorcraft` (docs/SMOKE.md)."
  - "`--focus` šalje `focus: true` (VectorCraft, PhotoCraft, DesignCraft), a ostalima prethodi `ui.focus`. Pokriveno je testom sa fake-craft-om, ali nije potvrđeno da pravi prozor dolazi ispred kad je ispred obična aplikacija. Kooperativna aktivacija u novijem macOS-u to možda sprečava."
  - "Poslovi se prate samo kod PhotoCraft-a (`wait: false` + metoda `jobs.list`). EffectCraft i FilmCraft imaju poslove kao komande (`renderQueue.render {wait}`, `file.exportMedia` je podrazumevano `wait=false`, `engine.execute jobs.list`). Klijent ih vraća kakve jesu (`{job, …}`) i ne prati ih."
  - "Skeniranje proglašava kanal živim čim nešto na portu odgovori na `ui.inspect`; ne proverava da li je to baš ta aplikacija. Na to se naišlo kroz grešku u testovima, kad je lažni DesignCraft dobio port drugog testa. Testovi su ispravljeni (`unused_ports`), ali bi provera identiteta pomogla i u stvarnosti."
  - "Jednom u oko 14 punih pokretanja testova pao je `crates/craft/tests/manage.rs::stop_uses_each_apps_regular_quit`: kanal lažnog PhotoCraft-a nije se javio za 10 s. Uzrok nije nađen, a izolovano se ne ponavlja (0/15). `Lab` sada pri neuspehu ispisuje logove aplikacija."
  - "Rezervni base64 snimak (kad aplikacija odbije putanju) preskače se ako tekst greške sadrži `frame`, jer tada ni snimak bez putanje ne uspeva. To je heuristika po tekstu greške aplikacije."
  - "`ork app … call` metodu podrazumevano tretira kao izmenu (bez ponovnog pokušaja); ponovni pokušaj za čitanje uključuje `--read`. `inspect` i `screenshot` su uvek čitanje."
---

## Šta je urađeno

### `orkestar-craft::control` (`crates/craft/src/control.rs`)

**`ControlClient::new(app, port, token)`**:
- jedna veza za sve zahteve;
- pre svakog slanja proverava bez čekanja (`peek`) da li je aplikacija zatvorila vezu;
- za aplikacije koje zatvaraju neaktivnu vezu (PhotoCraft, `catalog.closes_idle`) vezu koja miruje 25 s zamenjuje novom pre slanja;
- na svakoj novoj vezi kod PhotoCraft-a prvi zahtev je `auth`.

**Rokovi**:
- `REPLY_TIMEOUT` je 55 s;
- `JOB_TIMEOUT` je 10 min;
- oba se menjaju preko `with_reply_timeout` / `with_job_timeout`.

**`ControlError`** (poruke na srpskom):

| greška | poruka | kad |
|---|---|---|
| `NotSent` | „<App>: zahtev nije poslat (…)“ | nema veze; odbijena veza (linija `{"ok":false,…}` bez `id`, npr. `too many control connections`); token nedostaje ili je odbijen; ništa nije upisano u vezu; reset pre ikakvog odgovora |
| `MaybeApplied` | „…; operacija je možda izvršena — proveri dokument“ | veza je pukla posle slanja; nema odgovora za 55 s (veza ostaje, a kasni odgovor se preskače po `id`) |
| `AppError` | — | aplikacija je odgovorila greškom |
| `JobTimeout` | — | posao nije završen u roku |

**`call` i `call_read`**:
- `call` nikad ne ponavlja zahtev;
- `call_read` posle greške u prenosu pokuša još jednom, na novoj vezi.

**Reset tumačim kao „nije poslat“**:
- Aplikacija koja je pročitala celu liniju zatvara vezu sa FIN.
- Reset znači da je zahtev ostao nepročitan.
- VectorCraft na limitu veza upiše grešku i zatvori vezu ne čitajući zahtev (`control_server.rs:43-47`). Ako je zahtev već poslat, macOS odgovara resetom i obriše tu liniju.
- Nijedna ArtCraft aplikacija ne koristi `SO_LINGER`, pa reset ne nastaje drugačije.
- Opisano u `docs/APLIKACIJE.md` § Kako Orkestar šalje zahteve.

**Dugi poslovi (PhotoCraft)**:
- `engine.execute`, `ui.menu.invoke`, `ui.dialog.confirm` i `app.save` bez zadatog `wait` dobijaju `"wait": false`;
- klijent posao prati kroz `jobs.list`: `done` daje rezultat, a `failed` i `cancelled` daju `AppError`;
- izvor: `docs/APLIKACIJE.md` red za `jobs.list`.

**Pomoćne funkcije**: `png_size` i `base64_decode`.

**Katalog**: `jobs`, `screenshot_focus` (VectorCraft, PhotoCraft, DesignCraft) i `closes_idle`.

### Daemon (`crates/daemon/src/app_calls.rs`, `methods.rs`)

- **Klijenti**:
  - `Daemon.clients`: jedan `ControlClient` po aplikaciji, iza `Mutex`-a, pa zahtevi jednoj aplikaciji idu redom;
  - klijent nastaje iz `status_of`: port sa komandne linije ili iz config-a, token iz `~/.orkestar/tokens`;
  - stanje se čita bez držanja mape, pa pozivi drugim aplikacijama ne čekaju;
  - aplikacija bez kanala dobija grešku sa uputstvom („VectorCraft ne radi; pokreni ga sa `ork apps start vectorcraft`“, „… radi bez kontrolnog kanala; `ork apps restart …`“, „nije instaliran“, token).
- **`NotSent`**: daemon pravi novog klijenta iz trenutnog stanja (aplikacija je možda ponovo pokrenuta na drugom portu) i pokuša još jednom. To je bezbedno i za izmene, jer ništa nije stiglo do aplikacije.
- **Metode**:

  | metoda | parametri | šta radi |
  |---|---|---|
  | `app.call` | `{app, method, params?, read?, task_id?}` | bilo koja metoda kanala |
  | `app.inspect` | `{app, task_id?}` | `ui.inspect`, kao čitanje |
  | `app.screenshot` | `{app, out?, focus?, task_id?}` | snimak prozora |

- **`app.screenshot`**:
  - rezerviše ime `~/Orkestar/snimci/<app>-<GGGGMMDD-ččmmss>.png` (UTC, `-2`, `-3`… ako je zauzeto), pa dva snimka u istoj sekundi ne dele fajl;
  - aplikacija upisuje PNG pod svoj write koren;
  - VectorCraft, PhotoCraft i DesignCraft dobijaju `focus: false`;
  - ako aplikacija odbije putanju, snimak se traži kao base64 (`data: true` za VectorCraft);
  - proverava PNG zaglavlje, uz `out` premešta fajl i vraća `{path, width, height, bytes}`;
  - posle greške briše rezervisano prazno ime.
- **Zapis**:
  - bez `task_id` svaki poziv postaje zadatak `app_command` (`running` → `done`/`failed`);
  - poziv beleži događaje `tool_call` (`<app>:<metoda>`, parametri) i `tool_result` (`ok`, sažetak ili greška), a snimak i `screenshot`;
  - događaji se šalju pretplatnicima (`Push::Event`);
  - aplikacija bez kanala odbija se pre zapisa.

### CLI (`apps/ork/src/main.rs`)

- **Komande**:
  - `ork app <APLIKACIJA> call <METODA> [JSON] [--read]`;
  - `ork app <APLIKACIJA> inspect`;
  - `ork app <APLIKACIJA> screenshot [--out FAJL] [--focus]`.
- **Pomoć i poruke** su na srpskom. JSON parametri moraju biti objekat; neispravan JSON se odbija pre slanja.
- **`--out`**: relativna putanja se računa od trenutnog foldera.
- **Rok za odgovor daemon-a** je 11 min, zbog dugih poslova.
- **Kad snimak ne uspe** zbog prozora (greška aplikacije), dodaje se savet za `--focus`.
- **Ispravka nađena u ručnoj proveri**: `println!` je padao (panic) kad se izlaz prosledi u `head` („failed printing to stdout: Broken pipe“). Sav ispis ide kroz `outln!`/`out!`, koji zatvoren stdout tiho preskaču.

### Testovi i testkit

- **fake-craft**: PhotoCraft profil ima poslove (`wait: false` → `{job, pending}`, metoda `jobs.list`). Lažni `osascript` u log upisuje koje procese gasi.
- **`unused_ports(n)`**: portovi za testove dolaze u blokovima uzastopnih portova, sa rezervom.
  - Pre toga su testovi koji rade istovremeno dobijali isprepletane portove.
  - Aplikacija pomerena sa zauzetog porta (`assign_port`, „sledeći slobodan“) mogla je da dobije port drugog testa. Lažni DesignCraft je tako odgovarao na VectorCraft-ovom portu testa `restart_needs_a_confirmation`, koji je zato povremeno padao.
  - `sandbox_with_apps` je premešten u `apps/ork/tests/common` i koristi blokove, kao i `craft/tests/manage.rs` i `scan.rs`.
- **`crates/craft/tests/control.rs`** (10 testova):
  - protokol sa lažnom aplikacijom;
  - `auth` na svakoj PhotoCraft vezi, token koji nedostaje i odbijen token;
  - ponovno povezivanje posle zatvaranja neaktivne veze;
  - „nema veze“ je `NotSent`;
  - izmena se nikad ne šalje dvaput;
  - čitanje dobija tačno jedan dodatni pokušaj;
  - tuđi `id` i linija koja nije JSON se preskaču;
  - posle isteka roka kasni odgovor se preskače;
  - odbijanje bez `id` je `NotSent`, i kad reset obriše liniju (20 ponavljanja);
  - PhotoCraft poslovi.
- **`apps/ork/tests/app.rs`** (6 testova):
  - `call`/`inspect`/`screenshot` preko daemon-a, sa `--out` i proverom zadataka i događaja u bazi;
  - greške: ne radi, nije instaliran, loš JSON, greška aplikacije zapisana kao `failed`, bez ostavljenog fajla;
  - PhotoCraft token i poslovi;
  - aplikacija ponovo pokrenuta na drugom portu;
  - zatvoren stdout (test pada sa starim `println!`);
  - `--focus`.
- **Daemon**: unit testovi za datum i rezervaciju imena; spisak metoda u `crates/daemon/tests/daemon.rs` je dopunjen.

## Kriterijumi

1. **Ispunjen.** `ControlClient` govori protokol, šalje `auth` za PhotoCraft na svakoj vezi, ima rok od 55 s i ponovo se povezuje kad aplikacija zatvori vezu. Pokriveno je testovima iz `tests/control.rs`.
2. **Ispunjen.**
   - Izmena se ne ponavlja i daje poruku „operacija je možda izvršena — proveri dokument“.
   - Čitanje dobija jedan automatski pokušaj.
   - Nepovezana ili odbijena veza je „zahtev nije poslat“.
   - Pokriveno testovima `an_edit_is_never_sent_twice`, `a_read_is_tried_once_more`, `nothing_listening_means_not_sent` i `a_refusal_without_id_means_not_sent`.
3. **Ispunjen.** `ork app <app> call|inspect|screenshot [--out]` radi preko daemon-a, uz testove protiv `fake-craft`-a (`apps/ork/tests/app.rs`).
4. **Nije ispunjen.**
   - Sa pravim VectorCraft-om 0.9.0 provereni su `start`, `inspect`, `call` (čitanje i `file.new`), `ui.render` (PNG 320×200), zapis zadataka i `stop`.
   - Snimak prozora je vratio `no frame was presented`, jer je ispred bila igra preko celog ekrana. Ni `--focus` ni `activate` nisu pomogli.
   - Detalji su u `docs/SMOKE.md`, a uputstvo za ponavljanje u follow_ups.

## Dokumentacija

- `docs/APLIKACIJE.md`: novi odeljak § Kako Orkestar šalje zahteve (veza, rokovi, greške u prenosu i reset, poslovi, snimak, zapis).
- `docs/ARHITEKTURA.md`: pravilo o greškama u prenosu.
- `docs/SMOKE.md`: zapis ručne provere.
- Reference u `docs/APLIKACIJE.md` su ponovo proverene (1135, sve postoje i linije su u opsegu).

## Provera

- `cargo xtask ci` prolazi.
- Posle poslednje izmene koda `cargo xtask ci` i 3 puna `cargo test --workspace` prolaze. Pre te izmene prošlo je još 6 uzastopnih pokretanja.
- Ranije je jednom pao `stop_uses_each_apps_regular_quit` (follow_ups).
- Posle testova i ručne provere ne radi nijedna aplikacija, `fake-craft` ni daemon. Port 7979 je slobodan, nema `launchctl` promenljivih, a privremeni folderi su obrisani.
- Svih šest ArtCraft repoa ima prazan `git status --porcelain`; u njima su samo čitani fajlovi.

---
schema_version: 1
iteration: 1
intent: initial
summary: "DangerBadge („SKIP PERMISSIONS“) na karticama, spisku i zaglavlju zadataka, potvrdi Zaustavi sve i Auditu, plus brojač u gornjoj traci; Zaustavi sve sa potvrdom (spisak zadataka) preko tasks.cancel_all; opciona macOS obaveštenja (ui.notifications, notify-rust) za završen, pao, limit, čeka odobrenje i novo izdanje, samo sa imenima aplikacije i zadatka; ekran Audit sa filterima"
created_at: 2026-10-12T19:12:07Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Novo u config.toml: ui.notifications (podrazumevano false), u Podešavanjima kao „macOS obaveštenja“. Dok su uključena, prozor na 30 min traži updates.list (GitHub samo kad check_every_hours kaže) za obaveštenje o novom izdanju. Svako izdanje se javlja jednom po pokretanju prozora."
  - "notify-rust (default-features = false) je samo u apps/orkestar; orkestar-ui-egui odlučuje šta se javlja (notify::notices), pa je testirano bez pravih obaveštenja. Jedna prava provera: probni binarni fajl je prikazao obaveštenje (Ok) i odmah se vratio. Kako izgleda iz potpisanog bundle-a (ikonica, dozvole za obaveštenja) proverava se uz bundle."
  - "Telo obaveštenja sadrži početak prompta (naslov zadatka), aplikacije i agenta. Za odobrenje ide samo ime radnje (file.close), nikad parametri ni razlog, jer oni mogu da sadrže imena dokumenata. Test proverava da se ništa iz parametara ne pojavljuje."
  - "Vreme u Auditu je u UTC: UI nema bazu vremenskih zona (zavisi samo od proto i ipc). Lokalno vreme bi zahtevalo da ga daemon formatira."
  - "Pregled sa telefona je van opsega (backlog)."
---

## Šta je urađeno

### `DangerBadge` (`danger_badge.rs`)
Crveni bedž „SKIP PERMISSIONS“ (tooltip: flagovi CLI-jeva, „u aplikacijama se ništa ne pita“). Pojavljuje se:
- u gornjoj traci, kao brojač aktivnih dangerous zadataka („SKIP PERMISSIONS · n“);
- na kartici aplikacije kad u njoj radi dangerous zadatak (umesto teksta režima);
- u spisku zadataka (iscrtan u redu) i u zaglavlju zadatka (uz bedž režima);
- u potvrdi „Zaustavi sve“ i u Auditu.

### Zaustavi sve
- Klik u gornjoj traci otvara `egui::Modal`: „Zaustaviti sve zadatke (n)?“, šta to znači (Ctrl+C pa SIGTERM; zadaci koji čekaju se otkazuju; urađene izmene ostaju) i spisak aktivnih zadataka sa bedževima.
- Tek „Zaustavi sve (n)“ šalje `tasks.cancel_all`, a statusna linija kaže „Zaustavljeno zadataka: n.“.

### Obaveštenja (`notify.rs`, `apps/orkestar`)
- **Kada:**
  - prelazi zadatka: Done „Zadatak je završen“, Failed „Zadatak nije uspeo“, Limited „Limit pretplate“;
  - `Push::Approval` „Čeka odobrenje“;
  - novo zvanično izdanje instalirane aplikacije „Novo zvanično izdanje“ (jednom po izdanju).
- **Uslov:** samo kad je `ui.notifications` uključen (Podešavanja, čita se i pri povezivanju).
- **Prikaz:** desktop aplikacija prikazuje obaveštenja preko `notify-rust` na posebnoj niti.

### Ekran Audit (`audit_screen.rs`)
- `audit.list` (500 najnovijih) se učitava pri otvaranju ekrana i na „Osveži“.
- **Filteri:** Sve / Dangerous pokretanja / Odobrenja / Instalacije i ažuriranja.
- **Kolone:**
  - Vreme (UTC);
  - Šta: crveni bedž za dangerous, „Odobrenje: dozvoljeno / odbijeno / uvek za zadatak / isteklo vreme“ u boji, Instalacija / Ažuriranje / CLI / Vraćanje, Nov token;
  - Zadatak: link koji otvara zadatak;
  - Detalji: agent, aplikacije i izvor režima; aplikacija i radnja odobrenja; aplikacija „sa X na Y“ i neuspeh.

## Provera
- **`ui.screenshot`** (`--demo`): bedž na kartici PhotoCraft-a i brojač gore, potvrda „Zaustavi sve“ sa spiskom, i Audit sa svim vrstama zapisa (usput su zamenjeni glifovi → koje font nema).
- **kittest, `tests/safety.rs`** (lažni daemon):
  - brojač i bedž kartice;
  - Zaustavi sve: pitanje, bez `cancel_all` pre odgovora, pa „Zaustavljeno zadataka: 2.“;
  - obaveštenja: isključena ne daju ništa; uključena daju izdanje, završen, pao, limit i odobrenje redom, a ništa iz parametara dokumenta;
  - Audit: zapisi, filteri, link na zadatak.
- **Prilagođeni testovi:** `window.rs` (potvrda, Otkaži, pa „Zaustavi sve (1)“), `task_screen.rs` (bedž u zaglavlju), `apps_screen.rs` i `prompt_bar.rs` (pet ključeva podrazumevanih vrednosti).
- **Unit testovi:** šta se i kako javlja, UTC datumi, opisi zapisa i filteri.
- **Pravo macOS obaveštenje:** probni program sa `notify-rust` vratio je Ok.
- `cargo xtask ci`: sve provere su prošle (`no-api` OK sa `notify-rust`).

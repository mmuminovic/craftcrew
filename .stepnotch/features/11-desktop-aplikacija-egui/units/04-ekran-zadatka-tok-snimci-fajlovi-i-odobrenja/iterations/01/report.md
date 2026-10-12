---
schema_version: 1
iteration: 1
intent: initial
summary: "Ekran Zadaci: spisak zadataka i otvoren zadatak sa zaglavljem (agent, crveni bedž dangerous, aplikacije, stanje, trajanje uživo), karticama odobrenja (Dozvoli / Odbij / Uvek za ovaj zadatak), tokom grupisanim po aplikaciji (sklopivo), galerijom snimaka sa uvećanjem, fajlovima foldera (Prikaži / Otvori u Finder-u), završnim tekstom kao markdown (egui_commonmark 0.25) i dugmadima Nastavi / Otkaži; daemon dobija tasks.events"
created_at: 2026-10-12T18:23:59Z
criteria_met: [1, 2, 3]
follow_ups:
  - "Dodata je nova IPC metoda tasks.events {id, after?, limit?} (proto TaskEvent). Bez nje ekran ne bi imao tok od početka zadatka. Testirana je sa pravim daemon-om i fake-agent-om (ork tests/tasks_cmd.rs)."
  - "Push zadatka nosi samo sažetak. Kad otvoren zadatak promeni stanje, prozor ponovo traži approvals.list, a kad se završi i ceo zadatak (tasks.get + tasks.events), zbog završnog teksta, greške i sesije. Tekst koji se kuca za Nastavi ostaje."
  - "egui_commonmark 0.25 je izdanje za egui 0.36. Koristi se bez učitavanja slika i HTTP-a (default-features = false, pulldown_cmark), da tekst agenta nikad ništa ne preuzima. Podebljanje se ne vidi jer egui-jev podrazumevani font nema bold."
  - "Spisak zadataka je jednostavan (poslednjih 200 iz tasks.list, ažurira se push-evima). Filteri i pretraga nisu deo ovog unit-a."
  - "Prenos fajlova (Prebaci u…) je van opsega (Faza 4)."
---

## Šta je urađeno

### Daemon i protokol
- **`tasks.events {id, after?, limit?}`:** sačuvani događaji zadatka (`TaskEvent {id, ts, event}`), najstariji prvi. Prima i skraćeni ID; događaj koji ova verzija ne razume se preskače.
- **Testovi:** `the_events_of_a_task_in_order_and_after_one` (ork) i spisak metoda u testu daemon-a.

### Ekran Zadaci (`tasks_screen.rs`, `task_detail.rs`)
- **Spisak levo:** naslov, aplikacije · agent · stanje, tačka u boji stanja i „SKIP“ za dangerous. Klik otvara zadatak.
- **Zaglavlje:**
  - ceo prompt (skraćen, sa tooltip-om);
  - bedž agenta u boji Claude/Codex;
  - bedž režima: dangerous je crven i pun, uvek vidljiv, sa tooltip-om o flagovima CLI-jeva;
  - čipovi aplikacija, stanje, trajanje (otkucava dok zadatak radi) i „Otkaži“ dok nije završen;
  - ispod toga ID i folder.
- **Kartice odobrenja:** „VectorCraft želi: file.close“, razlog i parametri kao JSON. Dugmad Dozvoli, Odbij i Uvek za ovaj zadatak šalju `approvals.decide`. Kartica nestaje kad odgovor uspe; nove stižu push-om (`Push::Approval`).
- **Tok rada:** grupe po aplikaciji (`group_events`). Aplikacija se čita iz poziva alata, snimka ili odobrenja; tekst agenta ide uz aplikaciju u kojoj je poslednje radio. Svaka grupa je sklopiv `CollapsingHeader` „VectorCraft · 5 koraka“. Linije su iste kao u `ork run`, bez ponovljenog imena aplikacije.
- **Snimci:** galerija sličica iz `snimci/`. Klik daje uvećanje u `egui::Modal` (do 1800 px; zatvara se klikom ili Esc).
- **Fajlovi:** ime i veličina, „Prikaži“ (`open -R`) i „Otvori u Finder-u“ (`open <folder>`). Folder se ponovo čita na snimak, fajl, kraj zadatka i promenu stanja.
- **Kraj:** završni tekst kao markdown (`CommonMarkViewer`), greška crveno, a „Nastavi“ sa promptom šalje `tasks.continue` i otvara nov zadatak-nastavak.
- **Uživo:** `Push::Task` i `Push::Event` ažuriraju otvoren zadatak, a posle ponovnog povezivanja zadatak se učitava iznova.
- **Demo:** `--demo` ima i detalje zadataka: završen poster sa markdown-om i fajlovima, VectorCraft koji čeka odobrenje, i PhotoCraft u dangerous režimu.

## Provera
- **`ui.screenshot`** (`--demo --control 7990`, klikovi preko `ui.click`), uporedivo sa ekranom zadatka iz skice:
  - zadatak sa karticom odobrenja;
  - završen zadatak sa grupama, snimcima, fajlovima i markdown-om;
  - uvećan snimak.
- **kittest, `tests/task_screen.rs`:**
  - lažni daemon preko pravog `DaemonLink`-a:
    - otvaranje sa spiska, zaglavlje, grupa sa linijama koja se sklapa;
    - odobrenje sa parametrima, pa „Uvek“ šalje `{id: 7, decision: always}`;
    - sličica, uvećanje pa Esc;
    - „Prikaži“ i „Otvori u Finder-u“ kroz probni `open`;
    - Otkaži šalje `tasks.cancel`;
    - push-evi kraja zadatka učitavaju markdown, Otkaži nestaje, a „Nastavi“ šalje `tasks.continue` i otvara nastavak;
  - demo: crveni bedž dangerous, markdown, fajlovi, „Nastavi“ bez daemon-a.
- **Unit testovi:** grupisanje toka, folder, veličine i trajanja.
- `cargo xtask ci`: sve provere su prošle.

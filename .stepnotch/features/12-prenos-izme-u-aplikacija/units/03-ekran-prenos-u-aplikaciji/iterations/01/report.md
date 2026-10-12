---
schema_version: 1
iteration: 1
intent: initial
summary: "Ekran Prenos u orkestar-ui-egui po skici (Iz · razmena · U): izvor sa otvorenim dokumentima iz ui.inspect i formatima iz adaptera (nova IPC metoda transfer.options), odredište sa radnjama Postavi u dokument / Otvori kao novi, Bez AI / Uz agenta sa PermissionSelect (uklj. Dangerously skip permissions i potvrdu), dugme Prebaci i rezultat sa snimkom odredišta iz push događaja; „Prebaci u…“ na fajlu zadatka otvara ekran sa tim fajlom (transfer sada prima i fajl kao izvor). egui_kittest testovi i pregledani snimci."
created_at: 2026-10-12T21:10:00Z
criteria_met: [1, 2, 3]
follow_ups:
  - "Lista otvorenih dokumenata je informativna: prenos uvek izvozi aktivni dokument (adapteri nemaju komandu za izbor dokumenta). Ekran to kaže („Izvozi se aktivni dokument“; drugi dokument se prvo izabere u aplikaciji)."
  - "„Prebaci u…“ je dodato uz svaki fajl u folderu zadatka. Fajlovi koje je prenos napisao u razmena/ (van foldera zadatka) se tu ne vide, pa za njih nema ovog dugmeta."
  - "Proporcionalni font sada ima Hack (monospace) kao rezervu, pa se „→“ u naslovima zadataka sa daemon-a (npr. „Prenos PhotoCraft → VectorCraft“) vidi i na drugim ekranima (istorija). Ranije je to bio kvadratić."
  - "Ekran nije proban uz pravi daemon i prave aplikacije, samo uz lažni daemon (kittest) i --demo. Daemonska strana transfer.options i prenosa iz fajla pokrivena je integracionim testom sa fake-craft."
---

# Ekran Prenos u aplikaciji

## Šta je urađeno

**Ekran** (`crates/ui-egui/src/transfer_screen.rs`), raspored kao u skici: kartica „Iz“, između njih folder za razmenu, kartica „U“, a ispod rezultat.

- **Iz:**
  - monogram i izbor aplikacije (samo instalirane);
  - otvoreni dokumenti, gde je aktivni označen „aktivan“, a ostali imaju veličinu i oznaku „nesačuvan“;
  - napomena kad aplikacija ne radi ili nema dokumenata;
  - format kao čipovi; podrazumevano PNG kad aplikacija ume da ga izveze.
  - Kad se dođe preko „Prebaci u…“, izvor je „Fajl iz zadatka“: format je format fajla i ne menja se, a dugme „Prenesi iz aplikacije“ vraća izbor aplikacije.
- **Između:**
  - strelica, `~/Orkestar/razmena`, izbor „Bez AI“ / „Uz agenta“;
  - uz agenta i izbor Claude / Codex;
  - `PermissionSelect` sa sva četiri režima;
  - jedna rečenica o tome šta izabrani način radi.
- **U:**
  - aplikacija i njen aktivni dokument;
  - radnje „Postavi u dokument“ i „Otvori kao novi dokument“. Radnja koju aplikacija ne ume bez AI ima oznaku „uz agenta“ i razlog na hover, a ispod piše „prenos će uraditi agent“ (npr. postavljanje u PhotoCraft);
  - dugme „Prebaci“: crveno u dangerous režimu, sa istom napomenom kao u prompt baru.
  - Uz `confirm_dangerous` pre slanja pita isto pitanje kao prompt bar. Pitanje je izdvojeno u `prompt_bar::ask_dangerous`, pa ga oba koriste.
- **Rezultat:**
  - zadatak koji radi prenos (naslov, stanje, bez AI ili agent i režim);
  - zašto ga radi agent;
  - završni tekst ili greška;
  - snimak odredišta: samo snimak aplikacije-odredišta, ne izvora. Stiže kao push `Screenshot`;
  - „Otvori zadatak“ i klik na snimak vode na ekran Zadaci.
- „Osveži“ ponovo pita aplikacije šta je otvoreno. To se pita i samo, kad aplikacija promeni stanje i kad se prenos završi.

**IPC i daemon** (UI zavisi samo od proto i ipc, pa formate iz adaptera mora da kaže daemon):
- `transfer.options {app}` → `TransferOptions` vraća:
  - otvorene dokumente iz `ui.inspect`. Čita ih samo dok aplikacija radi sa kanalom; ne pokreće je i ne pravi zadatak;
  - formate koje adapter izvozi;
  - da li aplikacija ume da postavi i otvori fajl.
  - Sve se proverava prema komandama instalirane verzije kad su sačuvane.
- `core::transfer::documents` čita PhotoCraft-ov `session.documents`/`active` i `documents`/`activeDocument` ostalih aplikacija. `core::transfer::options` računa podršku.
- `transfer` sada prima i **fajl kao izvor**: `TransferRequest.from` je opcion, a novo polje `file` je fajl.
  - Fajl se kopira u `razmena/<ime>-<vreme>.<ext>`, nikad preko drugog fajla, pa se postavi ili otvori u odredištu.
  - Fajl zadatka ostaje gde je.
  - Uz agenta dobija svoje uputstvo.
  - CLI i hub alat i dalje rade iz aplikacije.

**Ostalo:**
- „Prebaci u…“ uz svaki fajl na ekranu zadatka;
- Hack kao rezervni font za strelice;
- `PermissionSelect` više ne prelama „Dangerously skip permissions“;
- demo stanje za ekran: PhotoCraft „koncert.jpg“ → VectorCraft „poster.svg“, sa jednim završenim prenosom.

## Kriterijumi

1. **Ispunjeno.**
   - Izvor: aplikacija, otvoreni dokumenti preko `ui.inspect` (kroz `transfer.options`) i formati iz adaptera.
   - Odredište: aplikacija i radnja „Postavi u dokument“ / „Otvori kao novi dokument“.
2. **Ispunjeno.**
   - „Bez AI“ / „Uz agenta“ sa `PermissionSelect`, uključujući Dangerously skip permissions sa potvrdom.
   - Dugme „Prebaci“ šalje `transfer` sa izabranim parametrima.
   - Rezultat prikazuje snimak odredišta, stanje i završni tekst iz push događaja.
3. **Ispunjeno.**
   - `crates/ui-egui/tests/transfer_screen.rs` (dva testa, lažni daemon):
     - dokumenti, formati i radnje;
     - tačni parametri za Bez AI / JPG / postavi;
     - snimak odredišta (a ne izvora), završni tekst i ponovno pitanje za dokumente;
     - uz agenta, Codex, dangerous i otvori, posle pitanja;
     - napomena za PhotoCraft bez AI;
     - „Otvori zadatak“;
     - fajl iz zadatka kao izvor.
   - `task_screen.rs` proverava „Prebaci u…“.
   - Snimci kroz kontrolni kanal (`--demo --control 7990`) pregledani su i uporedivi sa skicom:
     - podrazumevani prikaz;
     - uz agenta sa dangerous režimom;
     - fajl iz zadatka.
     - Usput je ispravljen kvadratić umesto „→“ i prelom u PermissionSelect-u.
   - Integracioni test `apps/ork/tests/transfer.rs::what_the_transfer_screen_is_offered_and_a_file_as_the_source` pokriva daemon.

## Provera

`cargo xtask ci`: fmt, clippy, svi testovi, layers i no-api prolaze.

---
schema_version: 1
iteration: 1
intent: initial
summary: "Prenos između aplikacija: orkestar-core::transfer preko adaptera (ime <dokument>-<vreme>.<format> u razmena/, bez sudara), zadatak kind=transfer sa događajima i snimkom odredišta, IPC transfer i razmena.clean, CLI ork transfer i ork razmena clean, hub alat transfer pod politikom dozvola (snimanje preko postojećeg fajla je rizično); --with-agent ili nepodržan korak daje agent zadatak „jedan agent za sve“. Ručno provereno PhotoCraft → VectorCraft na pravim aplikacijama."
created_at: 2026-10-12T20:05:00Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Ručna provera je našla i ispravila grešku: kad radni prostor nije u domu (ORKESTAR_WORKSPACE drugde), aplikacije nisu smele da pročitaju fajl iz razmena/ jer je koren za čitanje bio dom. Sada je koren za čitanje tada sam radni prostor (podešen automation_read_roots ima prednost). Sa podrazumevanim ~/Orkestar ponašanje je isto kao pre."
  - "Kad se nepodržan korak sazna tek u radu (za verziju aplikacije još nema sačuvanih komandi), transfer zadatak se završava kao neuspeh sa „nastavlja agent u zadatku X“, a agent zadatak ima parent = transfer zadatak; ork transfer ga prati sledećeg. Kad su komande poznate, agent se pokreće odmah, bez transfer zadatka."
  - "Odbijanje politikom u transfer zadatku piše se kao i u hubu, delom na engleskom („Not allowed in mode „Samo čitanje“: …“), jer je ta poruka pisana za model. Za CLI bi mogla da se prevede."
  - "Prenos uz agenta i hub alat transfer nisu pokretani na pravim aplikacijama (troši pretplatu); pokriveni su testovima sa fake-agent i fake-craft."
  - "Ime dokumenta: PhotoCraft document.name, ostali documents[activeDocument].title iz ui.inspect; vreme ranijeg prenosa se skida sa imena (Zalazak-20261012-195724.png → Zalazak-…)."
---

# ork transfer (bez AI i uz agenta)

## Šta je urađeno

**`orkestar-core::transfer`** (novo):
- `run(hub, backend, zahtev)` radi preko `HubBackend` interfejsa. Redom:
  - obe aplikacije spremne (pokreće ih, ili traži odobrenje za restart bez kanala);
  - komande instaliranih verzija, pa `supported()` kroz adaptere: ništa se ne radi ako neki korak ne može;
  - ime dokumenta iz `ui.inspect`;
  - izvoz u `razmena/<dokument>-<UTC vreme>.<format>` (`-2`, `-3`… kad je zauzeto, `unique_export`);
  - čekanje da se fajl pojavi i prestane da raste (`wait_for_file`, do 120 s, za VectorCraft-ov pozadinski izvoz);
  - `place` ili `open` u odredištu;
  - snimak odredišta u `zadaci/<id>/snimci/`.
- Svaki zahtev ide kroz politiku zadatka (`Hub::allowed`, `Hub::settle`) i beleži se kao `app_call` / `app_execute` događaj. Dodaju se i `file_written` i `screenshot`.
- `agent_prompt` daje uputstvo za agenta (srpski): izvezi u razmena/, postavi ili otvori, proveri snimcima obe aplikacije, a na kraju zašto bez AI nije moguće.
- `stale_files` za čišćenje razmene.
- Fajlovi u razmena/ se nikad ne brišu.

**Politika i hub:**
- `Policy::overwrite` važi za zadato ime koje već postoji, i unutar ~/Orkestar:
  - standard traži odobrenje;
  - auto i read odbijaju;
  - dangerous dozvoljava.
- Novi hub alat `transfer(from_app, to_app, format, as, name?)`, ograničen na aplikacije zadatka. Vraća fajl, sažetak i snimak odredišta kao sliku.
- `text::tool_line` prikazuje ga kao `→ transfer photocraft vectorcraft png (place)`.
- Odluka o odobrenju je izdvojena iz `allowed` u `settle`.

**Adapteri:** `Plan::target()` vraća fajl koji plan piše ili čita.

**Proto:**
- `TransferAs` (`place` / `open`);
- `ipc::TransferRequest`, `TransferStarted`, `ExchangeCleaned`.

**Daemon** (`crates/daemon/src/transfer.rs`):
- IPC `transfer`:
  - prvo proverava podršku prema sačuvanim komandama;
  - pravi zadatak `kind = transfer` u stanju `Running`, sa naslovom „Prenos PhotoCraft → VectorCraft: png, postavi u aktivni dokument“. Dangerous se upisuje u audit;
  - scheduler ga pokreće na sopstvenoj niti (`runner::start_transfer`), a pozivalac odmah dobija zadatak;
  - `--with-agent` ili nepodržan korak daje `TaskSpec { mode: Single, apps: [od, do] }` sa `agent_prompt`;
  - otkazan zadatak ostaje otkazan.
- `hub::for_task` daje hub i backend i za transfer zadatke.
- IPC `razmena.clean {older_than_days, dry_run}`: briše samo fajlove (ne foldere) starije od N dana i upisuje `razmena_clean` u audit.

**CLI:**
- `ork transfer <OD> <DO> --format <F> --as place|open [--name] [--with-agent] [--agent] [IZBOR REŽIMA] [--detach]`:
  - prati zadatak kao `ork run`: događaji, odobrenja u terminalu, tabela;
  - ako transfer preda posao agentu, prati i njega.
- `ork razmena clean --older-than <DANI> [--yes] [--json]`: spisak fajlova, pa potvrda (`--yes` u skriptama).
- Zadatak bez agenta se prikazuje kao `[photocraft+vectorcraft·prenos]` umesto `·?`.

**Dokumentacija:**
- `docs/ARHITEKTURA.md`: nov odeljak „Prenos između aplikacija“;
- `docs/APLIKACIJE.md`: koren za čitanje kad je radni prostor van doma;
- `docs/SMOKE.md`: ručna provera.

## Kriterijumi

1. **Ispunjeno.** `ork transfer photocraft vectorcraft --format png --as place` izvozi aktivni PhotoCraft dokument u `razmena/` (`app.save`) i postavlja ga u aktivni VectorCraft dokument (`file.place`). Zadatak `kind = transfer` beleži događaje i snimak odredišta. Test: `apps/ork/tests/transfer.rs::photocraft_into_vectorcraft_without_ai`.
2. **Ispunjeno.**
   - `--as open` otvara fajl kao nov dokument (`document.open`) i piše nov fajl, nikad preko prvog.
   - `--with-agent` daje agent zadatak `mode = single` za obe aplikacije, sa uputstvom za prenos i proverom snimcima.
   - Nepodržana radnja ide agentu na isti način: PhotoCraft kao odredište za `place`, ili format koji izvor ne izvozi. Kad se to sazna tek u radu, agent nastavlja transfer zadatak (`parent`). Kad su komande poznate, agent kreće odmah.
   - Testovi: `an_agent_does_what_cannot_be_done_without_ai`, `the_policy_holds_for_transfers`.
3. **Ispunjeno.** Hub alat `transfer` je dostupan agentima. Politika važi:
   - read odbija izvoz;
   - zadato ime preko postojećeg fajla u standard režimu traži odobrenje: bez odgovora se odbija, a fajl ostaje netaknut;
   - u dangerous režimu snimanje prolazi.
   - Test: `the_hub_tool`; jedinični testovi `Policy::overwrite`.
4. **Ispunjeno.** Ručno, PhotoCraft 0.7.0 → VectorCraft 0.9.0 na pravim aplikacijama, sa izolovanim profilima, u novim dokumentima („Zalazak“ 600×400 → „Plakat“). Rezultat:
   - `place` i `open` rade, kao i obrnut smer kao `open` (png, jpg);
   - snimak VectorCraft-a pokazuje postavljenu sliku („Linked File: Zalazak-20261012-195712.png“).
   - Zapisano u `docs/SMOKE.md`, zajedno sa dve greške koje je provera otkrila i koje su ispravljene: koren za čitanje van doma i nadovezivanje vremena na ime.
   - Korisnikovi profili, `~/.orkestar` i `~/Orkestar` nisu dirani. Na kraju su zatvorene samo izolovane instance koje je provera pokrenula.

`ork razmena clean` ništa ne briše bez potvrde ili `--yes`, a fascikle i novije fajlove ostavlja (`cleaning_the_exchange_folder`).

## Provera

`cargo xtask ci`: fmt, clippy, svi testovi, layers i no-api prolaze.

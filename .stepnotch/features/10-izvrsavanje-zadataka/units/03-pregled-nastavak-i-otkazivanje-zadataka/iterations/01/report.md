---
schema_version: 1
iteration: 1
intent: initial
summary: ork tasks/show/attach/continue/cancel/open preko daemon-a; skraćeni ID svuda; tasks.continue nastavlja istu sesiju u istom folderu kao nov zadatak-nastavak; attach zadatka ili serije uživo; popravljen nestabilni test ID-jeva
created_at: 2026-10-12T17:03:09Z
criteria_met: [1, 2, 3]
follow_ups:
  - "Nastavak je nov zadatak (parent = nastavljeni) sa istom sesijom i istim folderom, a ne ponovno pokretanje istog zadatka. Tako svaki prompt i njegov rezultat ostaju zasebno u istoriji. ork show prikazuje „nastavci“ i „nastavak zadatka“."
  - "Agent dobija prompt za nastavak (umesto „Nastavi gde si stao“) kad zadatak još nema nijedan događaj. Zadatak koji je već radio (limit, prekid) i dalje dobija „Nastavi zadatak tamo gde si stao“."
  - "ork attach prati događaje od trenutka povezivanja; ranije događaje ne ponavlja (ork show ih sažima)."
  - "Popravljen je nestabilni test orkestar-core ids_are_six_lowercase_alphanumerics (zabeležen u 08/02; ponovo je oborio ci u ovom unit-u): umesto strogo 10 000 jedinstvenih dozvoljava malo ponavljanja, koliko rođendanski paradoks u 36^6 predviđa; insert_task ionako ponavlja pokušaj pri sudaru."
---

## Šta je urađeno

### Daemon
- Svi `tasks.get`/`cancel`/`resume`/`continue` primaju i jedinstven početak ID-ja (`runner::resolve` → `resolve_task_id`; dvosmislen ili nepoznat početak daje srpsku grešku).
- `tasks.list` filtrira po `state`, `app`, `batch` (ID serije ili njegov početak) i `parent` (nastavci zadatka), uz `limit`.
- **`tasks.continue {id, prompt}`:** zadatak mora biti završen i imati sesiju agenta; inače stiže greška („još radi; sačekaj ga ili ga otkaži“ / „nema sesiju agenta“). Novi zadatak dobija iste aplikacije, agenta, režim, model i max_turns, folder `workdir` je folder nastavljenog zadatka, a `parent_task_id` pokazuje na njega. Sesija se upisuje u istoj transakciji, pa ga planer nikad ne vidi bez sesije. Pokretanje ide postojećim putem: Claude `--resume <sesija>` (bez ponovnog system prompt-a), Codex `exec resume <sesija>` (bez ponovnog uputstva), cwd je isti folder.
- `TaskInfo` ima i `parent`.

### CLI (`apps/ork/src/tasks_cmd.rs`, `run::follow`)
- `ork tasks [--state …] [--app …] [--limit n] [--json]`: tabela (id, vreme, aplikacije, agent, dozvole, stanje, početak prompta), najnoviji prvi.
- `ork show <id> [--json]`:
  - prompt, aplikacije, agent (i model), režim sa izvorom, serija, čiji je nastavak, vreme i trajanje, sesija i folder;
  - snimci (spisak putanja) i fajlovi u folderu, nastavci sa stanjem;
  - završni tekst ili greška, i predlog `ork continue`.
- `ork attach <id|serija>`: uživo, istim prikazom kao `ork run` (izdvojen `run::follow`). Prvo se pokušava zadatak, pa serija po ID-ju ili početku; za završene zadatke se odmah ispisuje tabela.
- `ork continue <id> "<prompt>" [-f fajl] [--detach]`: prompt i iz fajla ili sa stdin-a; nastavak se prati uživo.
- `ork cancel <id>` / `ork cancel --all`; za već završen zadatak javlja grešku.
- `ork open <id>`: sistemski `open <folder>` (Finder; `ORKESTAR_OPEN` ga menja u testovima); za zadatak koji još nema folder javlja grešku.
- `ork run` sada koristi zajednički `run::follow`.

## Testovi
- `apps/ork/tests/tasks_cmd.rs` (pravi daemon, `fake-agent`, lažne aplikacije):
  - **tasks/show/attach:** serija pokrenuta sa `--detach`, pa `ork attach` početkom ID-ja serije prati oba zadatka uživo do tabele. `ork tasks` sa svim filterima i u `--json`. `ork show` početkom ID-ja prikazuje sva polja, snimak i fajl u folderu, i JSON. `attach` na završen zadatak odmah daje tabelu; nepoznat ID daje grešku;
  - **continue:** Claude i Codex zadatak, pa `ork continue` za oba (Claude početkom ID-ja). Claude dobija `--resume <ista sesija>` bez `--append-system-prompt-file`, novi prompt i isti cwd; Codex dobija `exec resume <ista nit>`, novi prompt i isti cwd. Nastavak ima `parent` i isti `workdir`, a `show` prikazuje vezu u oba smera;
  - zadatak koji još radi se ne može nastaviti;
  - **cancel i open:** `open` početkom ID-ja otvara tačan folder, a zadatak koji čeka nema folder (greška); `cancel` početkom ID-ja otkazuje, sledeći zadatak zatim dobija aplikaciju, `cancel --all` otkazuje i njega, a zatim javlja „Nijedan zadatak ne radi niti čeka.“; završen zadatak daje „već završen“.
- Testovi su stabilni (tri uzastopna pokretanja), a `cargo xtask ci` prolazi.

---
schema_version: 1
iteration: 1
intent: initial
summary: "ork recipe list / show / run [--var] [IZBOR REŽIMA] [--dry-run] [--detach] / runs / resume, sa uživo izlazom grupisanim po koraku; katalog ugrađenih i korisničkih recepata (korisnički sa istim imenom zamenjuje ugrađeni). Pošto je unit 13/02 odobren bez izvršavanja, ovde je dodat i ceo motor u daemon-u (migracija recipe_runs/recipe_steps, topološko raspoređivanje sa per_app, režim koraka kroz resolve_permission, šabloni, on_fail i preskakanje, waiting_approval, resume, recover), da bi run/runs/resume stvarno radili."
created_at: 2026-10-13T08:30:00Z
criteria_met: [1, 2, 3]
follow_ups:
  - "VAŽNO, van obima ovog unita: unit 13/02 (Izvršavanje recepata, DAG) je odobren kao „done“, iako je njegov izveštaj rekao da izvršavanje nije urađeno. Bez njega run/runs/resume ne bi radili, pa je motor dodat ovde, kako je bio planiran u 13/02. Njegovi kriterijumi su pokriveni testovima u apps/ork/tests/recipes.rs: dijamant ispravnim redom, paralelno samo u različitim aplikacijama, prosleđivanje izlaza i fajlova, on_fail i preskakanje, resume samo neuspelih i neizvršenih. Diff ovog unita je zato veći od samog CLI-ja."
  - "Takođe popravljeno: format koda koji je 13/02 ostavio (cargo fmt, crates/proto/src/ipc.rs), zbog kog je njegova provera pala."
  - "Ugrađenih recepata još nema: `orkestar_recipes::catalog::BUILTIN` je prazan, a gotove recepte dodaje feature 14 (include_str!). Mehanizam zamene korisničkim receptom je testiran sa ubačenim spiskom."
  - "Odobrenja tokom `ork recipe run` u terminalu pita isti watcher kao `ork run`, ali za sve zadatke (ne samo za korake recepta), jer ID-jevi zadataka nastaju tek u toku rada."
  - "`ork recipe cancel` nije dodat (nije u kriterijumima). Ctrl+C tokom praćenja otkazuje recept preko IPC recipes.cancel."
  - "Jednom (od pet celih ci prolaza) apps/ork/tests/daemon.rs::many_first_calls_at_once_share_one_daemon je visio duže od 60 s. Pojedinačno i u ponovljenim prolazima prolazi za manje od sekunde, pa liči na stari retki zastoj (3 istovremena prva poziva). Nije istražen do kraja."
---

# ork recipe komande

## Šta je urađeno

**CLI** (`apps/ork/src/recipe_cmd.rs`, komanda `ork recipe`):
- `list [--json]`: ime (fajl), naziv, broj koraka (ili „neispravan (red …)“), izvor (ugrađen ili putanja) i opis.
- `show <ime|fajl>`: izvor, režim recepta, promenljive (podrazumevana vrednost ili „obavezna“), koraci redom (vrsta, aplikacije, `foreach`, `needs`, režim, prompt, komanda, prenos, `on_fail`) i upozorenja. Neispravan recept prijavljuje greške sa redom i kolonom.
- `run <ime|fajl> [--var k=v]… [--permissions …|--read-only|--dangerously-skip-permissions] [--dry-run] [--detach]`:
  - šalje recept daemon-u (`recipes.run`);
  - prati ga uživo, grupisano po koraku: `[korak] počinje (aplikacije)`, događaji njegovih zadataka sa prefiksom `[korak]`, `[korak] gotovo` / `neuspeh: …` / `preskočen: …` / `čeka odobrenje`;
  - na kraju tabela koraka (stanje, aplikacije, zadaci, trajanje, napomena);
  - izlaz sa greškom kad recept ne uspe, uz savet `ork recipe resume <id>`;
  - Ctrl+C otkazuje recept.
- `--dry-run` ne pokreće ništa. Za svaki korak redom ispisuje:
  - aplikacije (`foreach` po instaliranim, svaka instanca posebno);
  - prompt sa popunjenim šablonima; izlazi ranijih koraka su `‹izlaz koraka x›` / `‹fajlovi koraka x›`;
  - agenta i način rada;
  - komandu sa parametrima, ili prenos;
  - režim sa izvorom (npr. „Standardno (korak recepta)“, Dangerously crveno);
  - šta se preskače zbog neinstalirane aplikacije.
- `PermissionArgs` zamenjuju režim svih koraka. To radi i u `--dry-run` („Samo čitanje (izabrano za zadatak)“ za svaki korak) i u pravom pokretanju (svaki zadatak dobija taj režim, izvor `explicit`).
- `runs [--limit] [--json]` i `resume <id> [--detach]` (prati nastavak).

**Katalog** (`orkestar_recipes::catalog`):
- ugrađeni recepti su `BUILTIN` (`include_str!`, za feature 14);
- korisnički su `~/.orkestar/recipes/*.toml` (nov `Dir::Recipes`);
- korisnički sa istim imenom fajla ili istim `name` zamenjuje ugrađeni;
- recept se traži po imenu fajla, po nazivu ili po putanji do fajla.

**Motor (izvan obima ovog unita, u ostatku 13/02; vidi follow_ups):**
- migracija `004_recipes.sql` (`recipe_runs`, `recipe_steps`) i repo `core::repo::recipes`;
- `TaskSpec.step_permission` ide u `resolve_permission` na nivou „korak recepta“; isto i za transfer (`transfer::start_in` sa `Origin`);
- `orkestar_recipes::plan` (redosled, spremni i preskočeni koraci, ishod) i `orkestar_recipes::resolve` (promenljive, `foreach` instance, šabloni);
- daemon `recipes.rs`:
  - IPC `recipes.run|get|runs|resume|cancel`; posao kroz red scheduler-a (`Runner.jobs`, i transfer ide tako);
  - petlja sa koracima na nitima i `per_app` ograničenjem po aplikaciji;
  - agent korak kroz red zadataka, app korak kroz `app_execute` huba u `app_command` zadatku, transfer kroz prenos;
  - izlaz i fajlovi se čuvaju po koraku;
  - `waiting_approval` za ceo recept;
  - `recover` posle pada daemon-a; `resume` vraća u rad samo nezavršene korake.

## Kriterijumi

1. **Ispunjeno.** Rade `ork recipe list`, `show`, `run <ime|fajl> [--var k=v]... [PermissionArgs] [--dry-run]`, `runs` i `resume`. Pokriveno e2e testovima sa fake-agent i fake-craft (`apps/ork/tests/recipes.rs`, 4 testa), i to:
   - dijamant;
   - prosleđivanje i resume;
   - odobrenje i neinstalirana aplikacija;
   - list / show / dry-run.
2. **Ispunjeno.** `--dry-run` ispisuje razrešene korake, aplikacije, promptove i režime, a ništa ne pokreće (nijedno pokretanje i nijedan poziv agenta u testu).
3. **Ispunjeno.** `PermissionArgs` zamenjuju režim svih koraka:
   - `--read-only` u dry-run-u daje sva četiri koraka u Samo čitanje, uključujući korak koji ima `permission = "dangerous"`;
   - `--dangerously-skip-permissions` u pravom pokretanju daje zadatak u režimu dangerous, izvor `explicit`, i prolazi bez odobrenja.

## Provera

`cargo xtask ci` prolazi. Testovi recepata ponovljeni su tri puta, bez ijednog pada.

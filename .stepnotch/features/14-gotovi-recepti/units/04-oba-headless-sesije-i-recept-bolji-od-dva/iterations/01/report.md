---
schema_version: 1
iteration: 1
intent: initial
summary: "„Oba“ kroz headless sesije: zadatak može da radi u headless sesiji zvaničnog <app>-cli mcp (po zadatku i aplikaciji, koreni na folder zadatka gde ih CLI ima), a hub mu tamo šalje app_execute/app_inspect/app_screenshot i zvanične alate. `ork run --agent both [--input fajl]` i „Oba“ u prompt baru daju Claude i Codex zadatak koji rade istovremeno u istoj aplikaciji, svaki nad svojom kopijom ulaza. Recept recipes/bolji-od-dva.toml (a, b, sudija u režimu čitanja koji vraća {winner, reasons}) i `ork recipe pick <id> a|b`, koji izabrani rezultat otvara u aplikaciji sa prozorom. E2e sa lažnim CLI-jem (fake-craft headless) i lažnim agentima prolazi."
created_at: 2026-10-13T14:30:00Z
criteria_met: [1, 2, 3]
follow_ups:
  - "Provereno samo sa lažnim <app>-cli (fake-craft dobio headless režim). Na ovom Mac-u nijedan pravi <app>-cli nije instaliran, pa prave headless sesije nisu pokretane. Agent preko pravog <app>-cli troši pretplatu."
  - "Biranje alata u sesiji: po imenima iz docs/APLIKACIJE.md (command_run/run_command…, doc_inspect/session_list/project_inspect…, screenshot/render_preview/doc_render_preview/render_frame); ime argumenta (id/command) se čita iz šeme alata. To treba potvrditi na pravim CLI-jevima, posebno za PhotoCraft, LightCraft, DesignCraft i FilmCraft."
  - "Izolacija: VectorCraft, PhotoCraft i EffectCraft dobijaju --automation-read-root/--automation-write-root na folder zadatka, pa vide samo kopije. LightCraft, DesignCraft i FilmCraft u headless režimu nemaju takve korene (prema dokumentaciji), pa se tu oslanja na uputstvo agentu."
  - "Prompt bar nema polje za ulazni fajl; `--input` postoji samo u `ork run`. „Oba“ je u prompt baru omogućeno kad sve izabrane aplikacije imaju svoj CLI; inače je onemogućeno, sa razlogom i komandom za instalaciju."
  - "Lažni sudija ne vraća JSON. Čitanje {winner, reasons} i poruka „Sudija predlaže … `ork recipe pick <id> <korak>`“ na kraju `ork recipe run` pokriveni su jediničnim testom (`verdict`)."
  - "Ulaz se kopira u folder zadatka odmah posle upisivanja zadataka u red, a pre nego što ih scheduler (posle buđenja) pokrene. Prozor u kom bi zadatak krenuo pre kopije je vrlo kratak, ali postoji."
  - "Usput: lažni CLI piše svoj log jednim upisom po liniji, jer su se linije dve istovremene sesije mešale. `ork transfer --agent both` se odbija sa porukom."
---

# „Oba“: headless sesije i recept „bolji od dva“

## Šta je urađeno

**Headless backend huba (kriterijum 1)**
- Zadatak ima `headless` (migracija 5, `tasks.headless`).
- Za takav zadatak daemon pokreće sesiju zvaničnog CLI-ja po (zadatku, aplikaciji), `official::headless_*`:
  - VectorCraft: `vectorcraft-cli mcp --headless --automation-read-root <folder zadatka> --automation-write-root <isti>`;
  - PhotoCraft i EffectCraft: `mcp` sa istim korenima;
  - LightCraft, DesignCraft i FilmCraft: `mcp` (podrazumevano headless).
- Sesije se gase kad se zadatak završi.
- `DaemonHub` za headless zadatak:
  - `app_execute` ide u alat za pokretanje komande, `app_inspect` u alat za pregled dokumenta, `app_commands` u spisak komandi;
  - `app_screenshot` ide u alat za sliku (putanja u `snimci/` ili slika iz odgovora);
  - zvanični alati sesije su ponuđeni kao `<app>__<alat>`;
  - `ui.*` i prenos između prozora nisu dostupni, uz objašnjenje;
  - nijedna aplikacija se ne pokreće sa prozorom.
- Red zadataka: headless zadatak ne zauzima aplikaciju u `concurrency.per_app` (core `pick`), pa dva agenta rade paralelno u istoj aplikaciji.
- Bez `<app>-cli` iz izdanja aplikacije, „Oba“ / headless se odbija: „„Oba“ i headless sesije traže vectorcraft-cli: `ork install-cli vectorcraft`“.
- Uputstvo agentu dobija odeljak „Headless sesija“: nema prozora, radi nad kopijama u folderu zadatka (navedeni su ulazni fajlovi), rezultat izvozi kao `rezultat.<format>`.

**„Oba“ (kriterijum 2)**
- `ork run "<prompt>" --agent both [--input <fajl>]`: `TaskSpec.both` daje Claude i Codex zadatak u istoj seriji, oba headless.
- Daemon kopira `--input` u folder svakog zadatka.
- U prompt baru je „Oba“ omogućeno kad izabrane aplikacije imaju svoj CLI (inače onemogućeno sa razlogom); zahtev nosi `both: true`.

**Recept i izbor (kriterijum 3)**
- `recipes/bolji-od-dva.toml`:
  - promenljive `zadatak`, `ulaz`, `app` (vectorcraft), `format` (svg);
  - koraci `a` (claude) i `b` (codex) su headless, sa `input = "{{vars.ulaz}}"`, i rade istovremeno;
  - `sudija` (claude, `permission = "read"`, posle a i b) dobija fajlove i izlaze oba rešenja i vraća samo JSON `{"winner": "a"|"b", "reasons": […]}`.
- Format recepta: agent korak dobija `headless` i `input`. Headless korak ne zauzima aplikaciju u petlji recepta.
- `ork recipe pick <id> <korak>` (IPC `recipes.pick`): uzima `rezultat.*` iz foldera zadatka izabranog koraka (ili najnoviji fajl) i otvara ga prenosom kao nov dokument u aplikaciji sa prozorom (kopija ide u `razmena/`).
- Na kraju `ork recipe run` ispisuje predlog sudije i komandu za izbor.

**Testovi:**
- `apps/ork/tests/both.rs` (lažni `vectorcraft-cli` = fake-craft u headless režimu; lažni agenti preko huba otvaraju `$TASK_DIR/logo.svg`, izvoze `rezultat.svg` i prave snimak):
  - `both_agents_each_in_a_headless_session`: dva zadatka, oba headless, preklapaju se u vremenu; svaki ima svoju kopiju, rezultat i snimak; original je netaknut; prozor aplikacije nije pitan ni za šta.
  - `both_needs_the_apps_cli`: bez CLI-ja jasna greška.
  - `better_of_two_and_the_pick`: dry-run, a i b paralelno, sudija posle njih (headless, Samo čitanje) i dobio je oba rezultata; `pick b` otvara b-ov rezultat (kopija u razmeni) u prozoru VectorCraft-a; nepostojeći korak daje grešku.
- Core: `headless_tasks_share_an_app`, `both_agents_headless`, `headless_instructions_name_the_copies`.
- Daemon: argumenti headless sesije po aplikaciji.
- UI: `both_agents_when_the_apps_cli_is_there`.
- CLI: `verdict`.

## Kriterijumi

1. **Ispunjeno (sa lažnim CLI-jem).** Hub za zadatak pokreće headless sesiju `<app>-cli mcp` umesto prozora, i dva agenta rade paralelno u istoj aplikaciji.
2. **Ispunjeno.** `ork run --agent both` i „Oba“ u prompt baru: Claude i Codex, svaki u svojoj headless sesiji, sa kopijom ulaznog fajla (`--input`), izvoze rezultat. Polje za ulazni fajl u prompt baru ne postoji (follow_ups).
3. **Ispunjeno.** `recipes/bolji-od-dva.toml`: sudija u režimu čitanja vraća `{winner, reasons}`, korisnik bira sa `ork recipe pick`, a izabrani rezultat se otvara u aplikaciji sa prozorom.

## Provera

`cargo xtask ci` prolazi.

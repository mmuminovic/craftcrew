---
schema_version: 1
iteration: 1
intent: initial
summary: Red zadataka — core::runner (TaskSpec, enqueue per_app/single, planer sa global/per_app/po agentu, šablon uputstva) i daemon runner (planer nit, nit po zadatku, pretplata, aplikacije sa kanalom, folder/uputstvo/MCP, događaji, Limited i nastavak posle resetovanja, otkazivanje, oporavak pri startu); IPC tasks.*
created_at: 2026-10-12T16:46:04Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Uputstvo i MCP konfiguracija su u ~/.orkestar/prompts/<id>.system.md i <id>.mcp.json (interno, kao u Claude adapteru), a folder zadatka ~/Orkestar/zadaci/<id>/ dobija snimci/. Ako folder zadatka treba da sadrži i te fajlove, to je jedna izmena u runner::execute."
  - "Rok za MCP alate kod agenata još nije podešen (iz unit-a o odobrenjima): poziv koji čeka odobrenje traje do approval_timeout_s, a Codex/Claude imaju svoje rokove za MCP poziv. Za ork run (10/02) ili adaptere."
  - "Događaji agenta i hub-a se i dalje dupliraju u toku zadatka (mcp__orkestar__app_execute iz izlaza agenta i app_execute iz hub-a); runner čuva oba."
  - "Limit bez vremena resetovanja čeka 30 min (UNKNOWN_RESET_WAIT_MS). Posle restarta daemon-a vreme se vraća iz poslednjeg limit_reached događaja Limited zadatka."
  - "IPC tasks.enqueue/get/list/cancel/cancel_all/resume postoje; CLI (ork run, ork tasks …) je u unit-ima 10/02 i 10/03."
  - "Postojeći testovi hub-a, zvaničnog MCP-a i odobrenja su prilagođeni: ručno napravljeni zadaci se stavljaju u Running posle pokretanja daemon-a, inače bi ih planer pokrenuo, a novi daemon označio kao prekinute."
---

## Šta je urađeno

### `orkestar-core::runner`
- `TaskSpec { mode, apps, agent, prompt, permission, max_turns, model, batch_id, parent }`. `enqueue` pravi `Queued` zadatke: `per_app` po jedan za svaku aplikaciju (zajednički `batch_id`), `single` jedan za sve. Režim se razrešava preko `resolve_permission`, a izvor se čuva. Prazan prompt ili prazna lista aplikacija daju grešku.
- `model` i `max_turns` se čuvaju uz zadatak (migracija 003, `set_task_options`), pa zadatak u redu ih zadržava i posle restarta daemon-a. Dodato je i `requeue_task`.
- `pick(waiting, active, Limits, limited)` je čist planer: najstariji prvi, a isti trenutak nastanka zadržava redosled ubacivanja. Važe `concurrency.global`, `concurrency.claude`/`codex` i `concurrency.per_app`; zadatak sa više aplikacija čeka da sve budu slobodne. Agent preko limita pretplate ne pokreće ništa, a drugi agent radi dalje.
- Šablon `prompts/agent.md` (`include_str!`, srpski): upravljanje zvaničnim aplikacijama samo preko alata `orkestar`; prvo `apps_list` i `app_commands`; snimak i provera posle važnih izmena; ne gasiti aplikacije i ne zatvarati dokumente bez čuvanja; fajlovi za prebacivanje u `~/Orkestar/razmena`; na kraju kratak sažetak. Popunjavaju se aplikacije, folder zadatka, razmena i režim.

### Daemon (`crates/daemon/src/runner.rs`)
- **Planer** je zasebna nit: budi se pri `enqueue` ili završetku zadatka, a inače svakih 500 ms (zbog resetovanja limita). Pokreće izabrane zadatke (stanje `Running`, `Push::Task`) i za svaki pravi nit.
- **Nit zadatka:**
  1. `assert_subscription(agent)`;
  2. svaka aplikacija sa kanalom: pokretanje ako ne radi; ako radi bez kanala, zahtev za odobrenje `apps.restart` (zadatak je `WaitingApproval`), pa regularno ponovno pokretanje; neinstalirana aplikacija daje grešku;
  3. `~/Orkestar/zadaci/<id>/snimci`, uputstvo u `~/.orkestar/prompts/<id>.system.md`, MCP konfiguracija sa jedinim serverom `orkestar` → `<ork> mcp --task <id>` (ork je binarni fajl samog daemon-a);
  4. `run_adapter`: Claude dobija `--append-system-prompt-file` i `--mcp-config`, a Codex uputstvo na početku prompta i `-c mcp_servers.orkestar…`. Uz to idu `max_turns` (iz zadatka ili config-a), `model` i `isolate_mcp`;
  5. svaki događaj ide u `events` uz push; `SessionStarted` čuva sesiju, `Usage` se čuva, `LimitReached` ide u `LimitTracker`;
  6. kraj: `Done` (sa sažetkom), `Failed` (razlog plus `Error` događaj), `Cancelled` ili `Limited`.
- **Limit:** `Limited` zadatak se nastavlja sam kad limit agenta prođe (`--resume <sesija>` / `exec resume`, prompt „Nastavi zadatak tamo gde si stao…“). Ostali zadaci tog agenta čekaju u redu, a drugi agent radi dalje.
- **Otkazivanje:** `tasks.cancel` odmah završava zadatak koji čeka. Zadatku koji radi gasi agenta (cela grupa procesa preko `Canceller`-a, nove metode `AgentRun::canceller()`) i odbija sva njegova odobrenja koja čekaju (u audit-u kao „zadatak je otkazan“). `tasks.cancel_all` radi isto za sve.
- **Start daemon-a:** zadaci zatečeni u `Running`/`WaitingApproval` prelaze u `Failed` sa „prekinuto: Orkestar daemon je stao dok je zadatak radio. Sesija agenta je sačuvana…“. `tasks.resume` ih vraća u red i nastavlja sesiju. Za `Limited` zadatke se vreme resetovanja čita iz poslednjeg `limit_reached` događaja.
- **Gašenje daemon-a:** agenti koji rade se zaustavljaju (SIGINT → SIGTERM → SIGKILL).
- **IPC:** `tasks.enqueue` (podrazumevani agent i način rada iz config-a), `tasks.get` (novi `TaskInfo`), `tasks.list`, `tasks.cancel`, `tasks.cancel_all`, `tasks.resume`. `Push::Task` se šalje pri svakoj promeni stanja koju pravi runner.
- `approvals::ask` vraća stanje zadatka posle odluke samo ako je i dalje `WaitingApproval`, pa otkazan zadatak ostaje otkazan.
- `fake-agent`: svaka `FAKE_*` promenljiva može da važi za jednog agenta (`FAKE_FIXTURE_CLAUDE`, …).

## Testovi
- `apps/ork/tests/runner.rs` (pravi daemon, `fake-agent`, lažne aplikacije):
  - **limiti** (`concurrency.claude = 1`): od dva Claude zadatka drugi čeka; Codex u zauzetom VectorCraft-u čeka (`per_app = 1`); Codex u LightCraft-u radi paralelno; vremena početka i kraja to potvrđuju;
  - **pre starta:** aplikacije su pokrenute sa kanalom; postoji folder zadatka sa `snimci`; Claude dobija `--append-system-prompt-file` sa uputstvom, `--mcp-config` sa samo `orkestar` → `ork mcp --task <id>`, `--model`, `--max-turns` i `--strict-mcp-config`, bez API promenljivih; Codex dobija uputstvo na početku prompta i `-c mcp_servers.orkestar.args`; događaji i sesija su sačuvani;
  - **bez pretplate** (Codex prijavljen API ključem): `Failed`, a agent se ne pokreće;
  - **aplikacija bez kanala:** zadatak je `WaitingApproval`, pa posle `ork approve` sledi regularan restart i `Done`;
  - **limit:** Claude dobija limit sa resetovanjem za ~4 s i prelazi u `Limited`; Codex radi dalje i završava; drugi Claude zadatak čeka; posle resetovanja oba se završe sama (nastavak sa `--resume s-limit` i promptom za nastavak);
  - **oporavak:** zadatak zatečen u `Running` postaje `Failed` „prekinuto…“ sa sačuvanom sesijom, ne pokreće se sam, a posle `tasks.resume` se završava sa `--resume sesija-1`;
  - **otkazivanje:** zadatak koji radi se otkazuje za nekoliko sekundi, sledeći zatim dobija aplikaciju, a `tasks.cancel_all` otkazuje i njega.
- Unit testovi u `core::runner`: per_app/single, planer (aplikacija, global, po agentu, limit), uputstvo.
- Runner testovi su stabilni (tri uzastopna pokretanja), a `cargo xtask ci` prolazi.

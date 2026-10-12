---
schema_version: 1
iteration: 1
intent: initial
summary: Hub prosleđuje zvanični <app>-cli mcp (--connect/--bridge, token za PhotoCraft) kao <app>__<alat>, kroz politiku, sa tools_json i proverom verzije; McpProcess sa ponovnim pokretanjem; ručno potvrđeno sa pravim vectorcraft-cli 0.9.0 (32 alata)
created_at: 2026-10-12T16:23:10Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "tools/list hub-a pokreće aplikaciju zadatka kada nema sačuvan spisak zvaničnih alata za njenu verziju (zvanični CLI mora da se poveže na aplikaciju sa kanalom). Posle prvog puta spisak se čita iz tools_json, bez procesa. Aplikacija otvorena bez kanala se ne dira; tada njenih zvaničnih alata nema dok se ne odobri ponovno pokretanje."
  - "Razvrstavanje zvaničnih alata ne veruje samom destructiveHint-u, jer ga CLI-jevi stavljaju na skoro sve (ui_click, command_run). Ako treba strože, izmena je jedna tačka u classify_tool."
  - "Rezultat zvaničnog alata (uključujući slike) prosleđuje se agentu kakav jeste. Snimci iz zvaničnih alata (npr. vectorcraft__ui_screenshot) ne upisuju se kao Screenshot događaj, kao kod Orkestrovog app_screenshot."
  - "Ručna provera je urađena u privremenom ORKESTAR_HOME (tvoj ~/.orkestar nije diran): ork install-cli vectorcraft je preuzeo i proverio pravi vectorcraft-cli 0.9.0 (69,8 MB). Hub je pokrenuo instalirani VectorCraft sa kanalom (pre toga nije radio), a posle provere je zatvoren preko kontrolnog kanala, daemon je zaustavljen i privremeni folder obrisan."
---

## Šta je urađeno

### `orkestar-mcp`
- `McpProcess` (+ `ServerSpec`): MCP server koji ostaje pokrenut između poziva. Pokreće se pri prvoj upotrebi i ponovo ako je proces mrtav pre slanja (tada ništa nije poslato, pa je bezbedno). Poziv tokom kog proces padne vraća grešku i ne šalje se ponovo, jer je izmena možda izvršena. `tools/list` se ponavlja jednom. Pri gašenju zaustavlja proces.

### `orkestar-craft`
- `capabilities::classify_tool(definicija)` razvrstava alate:
  - rizične reči u imenu (quit → gašenje; close/discard/revert → odbacivanje; delete/remove/… → fajlovi; plugin/script/install/download → kod; print/reveal/open_url → van aplikacije; prefs → podešavanja; save/export/package → pisanje preko fajla, uz proveru putanje u politici);
  - `readOnlyHint` ili lista iz dokumenta (`READ_TOOLS`: PhotoCraft-ova read-only lista i VectorCraft-ovi alati za pregled), kao i imena tipa `list_*`/`*_inspect`/`*_info`/`*_preview` daju čitanje;
  - sve ostalo je izmena.
- `fake-craft mcp` sada prima i `--bridge` i prepoznaje aplikaciju po imenu `<app>-cli`, pa glumi zvanični CLI svih 6 aplikacija.

### Hub (`orkestar-core::hub`) i daemon (`official.rs`)
- `HubBackend` ima nove metode `official_tools` i `official_call`. `Official` je `Tools`, `NoCli`, `VersionMismatch` ili `Unavailable`, a `describe()` daje tekst za agenta.
- `tools/list`: Orkestrovih 8 alata, pa zvanični kao `<app>__<alat>` (opis počinje sa „[VectorCraft, official vectorcraft-cli]“, a interno razvrstavanje se ne šalje agentu). `apps_list` za svaku aplikaciju ima `official_mcp`, sa brojem alata ili razlogom zašto ih nema.
- **Poziv `<app>__<alat>`:**
  - proverava da je aplikacija u zadatku i da je spremna (isto kao Orkestrovi alati);
  - proverava da alat postoji;
  - prolazi kroz politiku: `command_run`/`run_command`/`invoke_menu`/… se odlučuju kao `engine.execute` komande koju pokreću (sa sačuvanim razvrstavanjem), `command_batch` korak po korak, `ui_control` kao metoda kanala, a ostali po `classify_tool` i putanjama;
  - zatim ide CLI-ju i beleži se kao događaj (`ToolCall`/`ToolResult`).
- **Pokretanje CLI-ja** po `catalog::McpMode`: `--connect 127.0.0.1:<port>` ili `--bridge 127.0.0.1:<port>`, uz `--control-token-file` za PhotoCraft. Postoji jedan proces po aplikaciji, zajednički za zadatke. Novi proces se pravi kad se promeni port, CLI ili verzija; spec se čuva pored servera, pa provera ne čeka poziv koji je u toku.
- **Verzija:** CLI (`~/.orkestar/bin/<app>/<ver>/` ili `apps.<app>.cli_path`) se koristi samo kad je iste verzije kao aplikacija. Inače se ne pokreće; agent dobija „not used: … (`ork install-cli <app>` installs the matching one)“, a daemon log upozorenje.
- **`capabilities.tools_json`:** spisak alata po verziji, svaki sa `"orkestar": {"kind", "risk"}` (`repo::put_tools`, pored sačuvanih komandi; ako komande nisu sačuvane, prvo se pročitaju).
- `docs/APLIKACIJE.md` ima novi odeljak „Kako Orkestar prosleđuje zvanični MCP“.

## Testovi
- `apps/ork/tests/official_mcp.rs` (`fake-craft` kao `<app>-cli`, MCP klijent preko `ork mcp --task`):
  - **VectorCraft (`--connect`):** alati u `tools/list`, razvrstavanje u `tools_json` (command_list i ui_inspect su čitanje, command_run izmena) i `official_mcp` u apps_list;
  - pozivi: ui_inspect radi; `command_run file.new` stiže do aplikacije; `command_run file.close` traži odobrenje i ne izvršava se (odobrenje sa `{command: "file.close"}`); nepoznat alat daje grešku;
  - `kill -9` CLI procesa, pa sledeći poziv radi na novom procesu;
  - drugi zadatak iste aplikacije koristi isti proces;
  - događaji su upisani;
  - **PhotoCraft (`--bridge` + token):** alati u `tools/list`, poziv radi, a komandna linija CLI-ja sadrži `mcp --bridge 127.0.0.1:…` i `--control-token-file`;
  - **različita verzija (CLI 0.8.0, aplikacija 0.9.0):** nema `vectorcraft__` alata, apps_list i poziv predlažu `ork install-cli vectorcraft`, CLI se nikad ne pokreće, a daemon log ima upozorenje.
- Unit testovi: argumenti za svih 6 aplikacija, `classify_tool`, `put_tools`, čuvanje razvrstavanja u `tools_json`. Postojeći hub testovi i dalje prolaze.
- **Ručno, sa pravim `vectorcraft-cli` 0.9.0:**
  - `tools/list` hub-a daje 40 alata, od toga 32 zvanična `vectorcraft__*`, isto kao tabela alata u `docs/APLIKACIJE.md`;
  - apps_list: „32 tools as vectorcraft__<tool>“;
  - `vectorcraft__doc_inspect` stiže do aplikacije („no document open“);
  - `vectorcraft__draw_shape` u read režimu je odbijen.
- `cargo xtask ci` prolazi.

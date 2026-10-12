---
schema_version: 1
iteration: 1
intent: initial
summary: orkestar-mcp (JSON-RPC 2.0 stdio server + klijent, proptest), orkestar-core::hub (8 alata, politika za svaki poziv, pokretanje aplikacije, zahtevi za odobrenje, događaji), daemon hub.list/hub.call i most ork mcp --task; e2e preko stdio protiv fake-craft
created_at: 2026-10-12T16:13:23Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Događaji se dupliraju kad agent radi kroz hub: hub beleži ToolCall/ToolResult/Screenshot pod imenom alata (app_execute), a parser agenta isti poziv vidi kao mcp__orkestar__app_execute. Runner (ork run) treba da odluči da li čuva oba toka ili samo hub-ov."
  - "apps_list i workspace_info ne diraju aplikaciju, pa nemaju poziv za politiku (samo čitaju stanje); svi ostali alati idu kroz policy::decide."
  - "Odobrenje (NeedsApproval, ponovno pokretanje aplikacije bez kanala) samo pravi red u approvals (ponovni zahtev za isto koristi postojeći), šalje Push::Approval i događaj approval_needed, a agentu kaže da poziv nije izvršen. Sam tok odobravanja i nastavak posle odobrenja su sledeći task."
  - "Hub pokreće aplikaciju koja ne radi sinhrono u okviru tools/call (manage::start čeka kanal), pa prvi poziv može da traje nekoliko sekundi. ork mcp čeka odgovor daemon-a do 11 min, kao ork app."
  - "Agent adapteri još ne dobijaju hub automatski: ork run treba da popuni McpHub/mcp_config_path putanjom do ork-a (current_exe) i id-jem zadatka."
---

## Šta je urađeno

### `crates/mcp` (`orkestar-mcp`, L1)
- `Server<T: Tools>`: JSON-RPC 2.0 sa jednom porukom po liniji. Odgovara na `initialize` sa istim verzijama kao vectorcraft-mcp (2026-07-28, 2025-06-18, 2025-03-26, 2024-11-05; za nepoznatu verziju vraća 2025-06-18), `ping`, `tools/list` i `tools/call`. Obrađuje notifikacije i batch za starije klijente.
- Greške imaju standardne kodove: parse -32700, invalid request -32600, method not found -32601, invalid params -32602, internal -32603. Bajtovi koji nisu UTF-8 daju parse grešku; nigde nema panic-a.
- `ToolResult { content, is_error }`.
- `StdioClient` pokreće MCP server kao proces i radi `initialize`, `notifications/initialized`, `tools/list` i `tools/call` sa rokom. Koriste ga testovi, a biće potreban i za zvanični `<app>-cli mcp`.
- **proptest**: nasumičan tekst i nasumične JSON poruke (sa MCP ključevima i metodama) uvek daju ispravan JSON ili ništa, bez panic-a.

### `orkestar-core::hub`
- Alati (opisi na engleskom; `app_commands` kaže da ga treba pozvati pre rada; `app` je `enum` samo sa aplikacijama zadatka):
  `apps_list`, `app_commands`, `app_execute` → `engine.execute`, `app_call` → bilo koja metoda kanala, `app_inspect` → `ui.inspect`, `app_screenshot`, `app_ui` (click → `ui.click`, key → `ui.key`, menu → `ui.menu.invoke`), `workspace_info`.
- **Svaki poziv** postaje događaj zadatka: `ToolCall`, pa `ToolResult` (ok i sažetak ≤ 300 znakova), a za snimak i `Screenshot`. To važi i za odbijene pozive.
- **Aplikacija van zadatka** daje grešku „X is not one of this task's apps (…)“.
- **Politika:** `policy::decide` za svaki poziv aplikaciji. Klasifikacija komande dolazi iz sačuvanog spiska komandi (`capabilities`), a režim je režim zadatka (izbor ili korak recepta) ili podrazumevani za aplikaciju. `Deny` vraća razlog; `NeedsApproval` pravi zahtev za odobrenje (`ApprovalNeeded` događaj) i javlja „the call was NOT made“.
- **Spremnost aplikacije:**
  - aplikacija koja ne radi se pokreće sa kanalom;
  - kada radi bez kanala, agent dobija jasnu poruku i pravi se zahtev za odobrenje `apps.restart`, a aplikacija se ne dira;
  - neinstalirana aplikacija i problemi sa tokenom daju grešku.
- **Snimak** ide u `<folder zadatka>/snimci/NN-<app>.png` (01, 02, …) i vraća se i kao MCP `image` sadržaj (base64, `image/png`).
- `HubBackend` trait odvaja pravila (core) od I/O-a (daemon).

### Daemon i `ork`
- `hub.list {task_id}` → `{tools, instructions}`; `hub.call {task_id, name, arguments}` → `{content, isError}`. Implementacija `HubBackend` je u `crates/daemon/src/hub.rs`.
- Izdvojeno za ponovnu upotrebu: `methods::start_app`, `app_calls::{channel_call, shoot, record_event}`. `ork apps start` i `ork app … screenshot` rade kao ranije.
- `ork mcp --task <id>` (`apps/ork/src/mcp_bridge.rs`) je tanak stdio most ka daemon-u. Na stdout ne piše ništa osim protokola, a za nepoznat zadatak daje grešku pre posluživanja.

## Testovi
- `apps/ork/tests/hub.rs` (stdio MCP klijent → `ork mcp --task` → daemon → lažne aplikacije):
  - **svi alati**: VectorCraft se pokreće sam pri prvom pozivu; `app_commands` daje verziju 0.9.0; uspešni su execute, call, inspect, ui (click, key, menu) i dva snimka (`01-`, `02-vectorcraft.png`, PNG na disku i image sadržaj); aplikacija van zadatka daje grešku. Log lažne aplikacije potvrđuje da su svih 7 metoda stigle do nje, a ništa do PhotoCraft-a. U bazi je 13 ToolCall, 13 ToolResult (sa odbijenim) i 2 Screenshot događaja.
  - **politika**: u standard režimu `app.quit` (kroz `app_execute` i `app_call`) traži odobrenje, aplikacija i dalje radi, a postoje dva zahteva i događaj approval_needed. U read režimu izmena je odbijena, a čitanje radi. U dangerous režimu `file.close` prolazi.
  - **bez kanala**: aplikacija otvorena „iz Dock-a“ se ne gasi; agent dobija poruku; nastaje tačno jedan zahtev `apps.restart` (i kod ponovljenog poziva); `osascript` nije pozvan.
  - nepoznat zadatak daje grešku i prazan stdout.
- `orkestar-mcp` ima unit testove i proptest; `orkestar-core::hub` ima unit testove (base64, numeracija snimaka, alati samo za aplikacije zadatka, provera argumenata).
- `cargo xtask ci` prolazi.

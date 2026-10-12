---
schema_version: 1
iteration: 1
intent: initial
summary: ork run — prompt (argument, -f, stdin) u aplikacije (--apps / --all), per_app/single, agent, izbor režima, --max-turns/--model, --detach; uživo prikaz iz push-eva sa [aplikacija·agent], linijama alata i odobrenjima, crveni baner za dangerous, završna tabela, Ctrl+C otkazuje seriju
created_at: 2026-10-12T16:53:59Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Pitanje za odobrenje u terminalu (d/n/u) postavlja posebna nit sa approval_prompt::watch za zadatke serije, i to kad je stdin terminal. E2E test ork run radi bez terminala, pa proverava ispis „VectorCraft želi: file.close. Čeka odobrenje #N (`ork approve N` …)“; sam upit u terminalu je testiran u prethodnom unit-u (ork approvals --watch preko script-a, isti kod)."
  - "Rok za MCP alate kod agenata (iz unit-a o odobrenjima) i dalje nije podešen: agent može da odustane pre nego što korisnik odgovori na odobrenje (do approval_timeout_s)."
  - "Linije alata se prikazuju iz hub-ovih događaja; izveštaj agenta o istom pozivu (mcp__orkestar__…) se ne prikazuje. Oba ostaju u bazi."
  - "„fajlovi“ u tabeli su fajlovi u korenu foldera zadatka (najviše tri imena i „+N“); snimci se broje u snimci/."
---

## Šta je urađeno

### `ork run` (`apps/ork/src/run.rs`)
- `ork run "<prompt>" [--apps a,b | --all] [--mode per_app|single] [--agent claude|codex] [--permissions … | --read-only | --dangerously-skip-permissions/--yolo] [--max-turns n] [--model m] [--detach] [-f prompt.md]`. Prompt dolazi iz argumenta, iz fajla (`-f`) ili sa stdin-a kad stdin nije terminal; prazan ili dvostruko zadat prompt je greška.
- `--all` uzima sve instalirane aplikacije (iz `apps.list`). Neinstalirana aplikacija daje grešku „LightCraft nije instaliran; instaliraj ga sa `ork install lightcraft`“; bez `--apps` i `--all` javlja se uputstvo.
- `--agent both` (ili „oba“) daje poruku: „„Oba“ … dolazi u Fazi 4, sa headless sesijama zvaničnih CLI-jeva. Za sada izaberi --agent claude ili --agent codex.“ Agent i način rada su podrazumevano iz config-a. `--model` ide adapteru (Claude `--model`, Codex `-m`).
- **Pokretanje:** pretplata na push-eve ide **pre** `tasks.enqueue`, pa se ništa ne propušta; cela serija ima isti `batch_id` (`r…`). Za dangerous zadatke se ispisuje crveni baner „⚠ Dangerously skip permissions: agent radi u aplikacijama bez ikakvog pitanja (N zadataka)“ (`core::permissions::danger_line`).
- `--detach` odmah ispisuje „serija <id>: [aplikacija·agent] <zadatak>, …“ i izlazi.
- **Uživo:** svaka linija ima prefiks `[aplikacija·agent]` (za single `[vectorcraft+photocraft·codex]`). Prikazuje se tekst agenta, linije alata iz hub-a (`→ vectorcraft engine.execute shape.rectangle`, `→ vectorcraft ui.screenshot`, `→ vectorcraft ui.menu.invoke file.new`, zvanični `→ vectorcraft command_run file.new`, Claude-ovi alati `→ Read /a.svg`), neuspeli rezultati crveno (`✗ app_execute: …`), snimci, promene stanja, limit pretplate (žuto, sa vremenom nastavka) i greške.
- **Odobrenja:** u terminalu ih pita posebna nit (d/n/u); bez terminala se ispisuje zahtev i komanda za odgovor.
- **Kraj:** kad je svaki zadatak gotov, neuspeo ili otkazan (`Limited` se čeka, jer se nastavlja sam), ispisuje se tabela (aplikacija, agent, režim, stanje, snimci, fajlovi, trajanje), pa sažetak ili greška i folder za svaki zadatak. Izlazni kod je 1 ako neki zadatak nije uspeo. Push koji se propusti nadoknađuje se proverom stanja svake 2 s.
- **Ctrl+C** (`ctrlc`) otkazuje sve zadatke serije (`tasks.cancel`) i čeka da se završe; drugi Ctrl+C izlazi odmah (kod 130).
- **Boje** idu preko `anstream`/`anstyle` i same se isključuju kad izlaz nije terminal.

## Testovi
- `apps/ork/tests/run.rs` (pravi daemon, `fake-agent`, lažni VectorCraft i PhotoCraft):
  - `--mode per_app` za dve aplikacije daje 2 zadatka u istoj seriji, koji rade istovremeno (intervali se preklapaju), sa izlazom za oba; `--mode single` daje 1 zadatak sa obe aplikacije;
  - `--dangerously-skip-permissions`: baner, `--dangerously-skip-permissions` u argv-u lažnog agenta, režim zadatka dangerous; lažni agent kroz pravi hub izvršava `file.close` bez pitanja (nema nijednog zahteva za odobrenje);
  - **uživo i tabela:** lažni agent zove `app_execute shape.rectangle`, `app_screenshot` i `app_execute file.close` (odobrenje sa rokom 1 s). Izlaz sadrži linije alata (svaka jednom), snimak, zahtev za odobrenje, neuspeli rezultat i tekst agenta. Tabela ima tačno zaglavlje i red „VectorCraft claude Standardno gotovo 1 … s“; `--model sonnet` stiže do agenta;
  - **greške:** `--agent both`, neinstalirana aplikacija, bez aplikacija; ništa se ne dodaje u red;
  - `--all --detach` sa promptom sa stdin-a pravi zadatke za sve instalirane aplikacije; `-f` čita prompt iz fajla;
  - **Ctrl+C** (SIGINT procesu `ork run`): „otkazujem seriju“, oba zadatka su `Cancelled`, izlazni kod nije 0.
- Unit testovi: linije alata, `--agent` (i „both“), trajanje.
- Testovi su stabilni (tri uzastopna pokretanja), a `cargo xtask ci` prolazi.

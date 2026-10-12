---
schema_version: 1
iteration: 1
intent: initial
summary: CodexAdapter — exec/exec resume sa -c mcp_servers.orkestar (potvrđeno na codex 0.162.1), uputstvo na početku prompta, CodexParser, max_turns preko brojanja stavki i zaustavljanja grupe; ispravljen auto režim (--approve-for-me ne ide uz --sandbox)
created_at: 2026-10-12T16:03:34Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Ispravka iz unit-a 07/01: codex-cli 0.162.1 odbija --sandbox zajedno sa --approve-for-me („the argument '--sandbox <SANDBOX_MODE>' cannot be used with '--approve-for-me'“). auto za novu Codex sesiju je zato sada samo --approve-for-me, jer on sam uključuje workspace-write sandbox. Ispravljeni su permissions.rs (kod, tabela, test) i docs/ARHITEKTURA.md. Ranija provera je gledala samo da li flagovi postoje; novi test the_installed_codex_accepts_every_combination pušta celu komandu kroz parser pravog codex-a."
  - "Izolacija od korisnikovih MCP servera za Codex nije urađena. -c mcp_servers={…} se spaja sa korisnikovom tabelom, pa ne izoluje. Rade dve stvari: -c mcp_servers.<ime>.enabled=false za svaki korisnikov server (traži čitanje imena iz ~/.codex/config.toml, pa ne može u čistom build_command-u) i --ignore-user-config (izostavlja ceo korisnikov config.toml, uključujući model i ostala podešavanja). Korisnik trenutno nema nijedan MCP server u Codex config-u. Odluka je ostavljena za runner/ork run."
  - "Trait je promenjen: AgentAdapter::new_parser sada prima &AgentRunOptions (Codex parser treba max_turns), a LineParser ima podrazumevani stop_reason(), na koji runner gasi grupu istim redom kao cancel (SIGINT → 5 s → SIGTERM → 10 s → SIGKILL). Ovo je mala izmena runner-a, iako je runner van ovog unit-a; bez nje se max_turns za Codex ne može sprovesti."
  - "AgentRunOptions ima nova polja mcp_hub (McpHub { ork, task_id }) i instructions (tekst uputstva). Popunjava ih ko pravi zadatak (ork run, kasnije)."
---

## Šta je urađeno

### `orkestar-agents::codex`
- **Nova sesija:** `-c forced_login_method="chatgpt" exec --json --skip-git-repo-check -C <folder zadatka> --add-dir ~/Orkestar/razmena [--add-dir …] <flagovi režima> -c mcp_servers.orkestar.command="<ork>" -c mcp_servers.orkestar.args=["mcp","--task","<id>"] [-m <model>] [--output-schema <fajl>] -`. Prompt ide na stdin, a uputstvo Orkestra je na početku (`<uputstvo>\n\n---\n\n<prompt>`).
- **Nastavak:** `exec resume <thread_id> --json --skip-git-repo-check` + `-c sandbox_mode=…` (`auto` i `-c approvals_reviewer="auto_review"`; dangerous dobija svoj flag) + ista MCP konfiguracija + opcioni `-m`/`--output-schema` + `-`. Nema `-C` ni `--add-dir`, jer ih `exec resume` nema; proces se pokreće u folderu zadatka (runner uvek zadaje cwd). Uputstvo se ne ponavlja.
- `--skip-git-repo-check` je potreban: folder zadatka nije git repo i Codex bez njega odbija rad (videlo se pri snimanju fixture-a).
- Vrednosti za `-c` su TOML stringovi (JSON string je ispravan TOML basic string, pa radi i za putanje sa razmacima i navodnicima).
- **Potvrđeno na codex-cli 0.162.1** (zapisano u komentar modula):
  - `codex -c 'mcp_servers.orkestar.command="/usr/local/bin/ork"' -c 'mcp_servers.orkestar.args=["mcp","--task","abc123"]' mcp list` prikazuje `orkestar /usr/local/bin/ork mcp --task abc123 enabled`, a `mcp get orkestar` isto;
  - privremeni `CODEX_HOME` zato nije potreban, a korisnikov `~/.codex/config.toml` se ne dira.
- `CodexParser`:
  - `thread.started` → `SessionStarted`;
  - `agent_message` → `Text` (pamti se poslednja poruka);
  - `mcp_tool_call` → `ToolCall` (na `item.started`, ili na `item.completed` ako start nije stigao) i `ToolResult` (ok = completed bez greške; sažetak ≤ 300 znakova); uspešan `app_screenshot` daje i `Screenshot`;
  - `turn.completed` → `Usage` + `Done { ok: true, poslednja poruka }`;
  - `error` / `turn.failed` → `LimitReached` preko `detect_limit`, inače `Error` (ista poruka samo jednom); `turn.failed` daje i `Done { ok: false }`;
  - `reasoning`, nepoznati tipovi i neispravne linije ne daju događaje.
- **max_turns:** parser broji završene stavke (sve osim `reasoning`). Kad ih ima više od `max_turns`, šalje `Done { ok: false, "Prekoračen je najveći broj koraka (N)" }`, preko `stop_reason()` traži od runner-a da ugasi grupu procesa i ne obrađuje dalje linije.

## Testovi
- `crates/agents/tests/codex.rs`, sa `fake-agent`-om kao `codex`:
  - fixture-i **success**, **mcp-tools** (ToolCall i ToolResult, pa `Screenshot`), **error** (neuspeo ToolResult, `Error`, `Done ok=false`, bez lažnog limita) i **limit** (tačno jedan `LimitReached` sa vremenom, bez `Error`);
  - šta proces dobija: nijednu od 8 API promenljivih, argv tačno kao `build_command` za novu sesiju i nastavak, cwd = folder zadatka i u nastavku, stdin sa uputstvom samo kod nove sesije, ista MCP konfiguracija u nastavku;
  - prekoračen broj koraka gasi proces i daje `Done ok=false` kao poslednji događaj;
  - **instalirani `codex`**: svih 8 kombinacija (4 režima × nova/nastavak, sa `-m` i `--output-schema`) prolazi parser i staje na „No prompt provided via stdin.“, pre poziva modela (preskače se ako codex nije na PATH-u).
- Unit testovi: ceo argv za novu sesiju i nastavak, uputstvo u stdin-u, TOML stringovi, greške samo jednom i limit, stop posle limita koraka.
- `cargo xtask ci` prolazi.

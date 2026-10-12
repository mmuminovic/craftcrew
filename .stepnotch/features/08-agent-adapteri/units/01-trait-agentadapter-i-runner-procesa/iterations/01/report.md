---
schema_version: 1
iteration: 1
intent: initial
summary: AgentAdapter/LineParser/AgentRunOptions/CommandSpec, run_adapter (stdin prompt, stdout/stderr niti, mpsc događaji, detect_limit), cancel grupe SIGINT→SIGTERM→SIGKILL, get_adapter sa kosturima Claude/Codex
created_at: 2026-10-12T14:40:41Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "ClaudeAdapter i CodexAdapter su kosturi. build_command daje osnovni poziv (claude -p --output-format stream-json --verbose / codex exec [resume <id>] … --json -) i flagove dozvola. Ostale opcije iz AgentRunOptions (MCP hub, model, max_turns, extra_dirs, append_system_prompt_file, output_schema) i parser (LogOnlyParser samo loguje) su posao unit-a 03 i 04."
  - "Testovi runner-a koriste male /bin/sh skripte kao agenta (JSON linije, neispravna linija, ne-UTF-8 bajtovi, izlazni kod, limit, prekid), jer unit 02 tek proširuje fake-agent scenarijima. Runner i tamo ide kroz spawn_agent_process."
  - "AgentRunOptions ima tri polja više nego u brief-u: workspace_dir (treba za flagove dozvola u standard režimu), bin (zamena za claude/codex, npr. fake-agent) i extra_env (npr. FAKE_AUTH; API ključevi i dalje ostaju napolju)."
---

## Šta je urađeno

### `orkestar-proto`
- `AgentEvent` i `TaskState` su već bili tačno kao u `docs/ARHITEKTURA.md` (proveren svaki variant i svako polje), pa nije bilo izmena.

### `orkestar-agents::adapter`
- `AgentRunOptions { cwd, workspace_dir, prompt, permission, extra_dirs, resume_session_id, max_turns, model, mcp_config_path, append_system_prompt_file, output_schema, bin, extra_env }` i `AgentRunOptions::new(...)`.
- `CommandSpec { bin, args, stdin }`: bin je putanja ili golo ime, svaki argument je zaseban, a prompt ide samo kroz stdin.
- `trait AgentAdapter: Send + Sync { kind, build_command (čista funkcija, bez I/O), new_parser }` i `trait LineParser: Send { parse_line(&mut self, &str) -> Vec<AgentEvent> }`.
- `get_adapter(kind)` vraća `ClaudeAdapter` (`claude.rs`) ili `CodexAdapter` (`codex.rs`). Oba su kosturi sa `LogOnlyParser`-om, koji sve linije šalje u `log::debug!`.

### `orkestar-agents::run`
- `run_adapter(&dyn AgentAdapter, &AgentRunOptions) -> Result<AgentRun, RunError>`:
  - golo ime `claude`/`codex` se traži preko `auth::locate`, a folder binarnog fajla se dodaje na PATH (`spawn::path_with_bin_dir`, koji sada koristi i provera prijave);
  - proces se pokreće kroz `spawn_agent_process` (očišćeno okruženje, sopstvena grupa, bez shell-a, cwd zadatka), a prompt ide na stdin, koji se zatim zatvara.
- **stdout nit:** `read_until(b'\n')` preko `take(16 MiB)`; duža linija se preskače (`skip_until`). Bajtovi se pretvaraju preko `from_utf8_lossy`, `\r` se skida, prazne linije se preskaču, a ostalo ide u `parse_line` → `mpsc`. Nijedan korak ne pretpostavlja UTF-8 niti koristi `unwrap`, a greška čitanja samo prekida čitanje.
- **stderr nit:** čuva poslednjih 200 linija (svaka skraćena na 4096 znakova) i loguje ih na debug nivou.
- **waiter nit:** čeka kraj stdout-a, pa proces, pa stderr. Ako agent nije poslao `Done`, šalje `Error` sa razlogom („završio sa kodom 3“ / „zaustavljen signalom 9“ / „prekinut“) i poslednjom linijom stderr-a, pa `Done { ok: false }`. Kanal se zatvara kad se waiter završi, pa potrošač može da čita `events` do kraja i onda pozove `wait()`.
- **`LimitReached` preko `detect_limit`:** proveravaju se samo greške (`Error` događaj, neuspeo `Done`) i stderr kad je izlazni kod različit od nule, nikad tekst asistenta. Šalje se najviše jednom, odmah iza greške koja ga je otkrila.
- `AgentResult { agent, exit_code, signal, ok, cancelled, session_id, final_text, limit, stderr_tail }`. `ok` je tačno samo kad je agent poslao `Done { ok: true }`, izlazni kod je 0 i zadatak nije prekinut.
- `AgentRun::cancel()` / `cancel_with(CancelTimings)` ne blokira. Pozadinska nit preko `rustix::process::kill_process_group` šalje celoj grupi SIGINT, posle 5 s SIGTERM, a posle još 10 s SIGKILL; staje čim grupa nestane (`test_kill_process_group`). Drugi poziv ne radi ništa.
- `RunError`: `NotFound(agent)`, `Spawn`, `Thread`.

## Testovi
- `crates/agents/tests/run.rs` (10 testova):
  - JSON linije, neispravna linija, ne-UTF-8 bajtovi (do parsera stižu kao U+FFFD), `\r\n`, poslednja linija bez `\n`, prompt preko stdin-a i cwd;
  - izlazni kod 3 bez rezultata (Error + Done, prsten od 200 linija);
  - uspeh sa izlaznim kodom ≠ 0 nije ok;
  - limit na stderr-u (tačan `resets_at_ms`) i limit u Error događaju (tačno jedan `LimitReached`);
  - linija od 17 MB se preskače;
  - prekid: dete u pozadini, koje ignoriše SIGINT, gasi SIGTERM; kad grupa ignoriše i INT i TERM, gasi je SIGKILL posle oba roka, a ostaje mrtvo i dete;
  - podrazumevani rokovi su 5 s i 10 s;
  - agent koji ne postoji daje grešku.
- Unit testovi u `adapter.rs`: `get_adapter` za oba agenta; `build_command` je deterministički i prompt nikad nije u argumentima; `bin` zamenjuje podrazumevani CLI.
- Testovi su stabilni (tri uzastopna pokretanja), a `cargo xtask ci` prolazi ceo.

---
schema_version: 1
iteration: 1
intent: initial
summary: ClaudeAdapter — build_command (stream-json, režim, --mcp-config sa samo orkestar hub-om, --strict-mcp-config, system prompt samo za novu sesiju, --add-dir razmena, --max-turns, --model), write_mcp_config, ClaudeParser i testovi kroz fake-agent
created_at: 2026-10-12T14:56:46Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "output_schema se za Claude još ne prosleđuje: claude prima --json-schema <JSON tekst>, a ne fajl, a build_command ne sme da čita fajl. Ko poziva adapter može da pročita šemu i prosledi je (npr. novo polje output_schema_json)."
  - "Redosled argumenata: flagovi režima idu na kraj (posle --mcp-config, --add-dir, --max-turns, --model, --strict-mcp-config), jer je --allowedTools variadic i uzima sve reči posle sebe. Kriterijum navodi flagove režima pre --mcp-config, ali redosled flagova CLI-ju nije bitan, a ovako nijedna vrednost ne može da završi kao alat."
  - "isolate_mcp je dodat u config.toml (globalno, podrazumevano true) i u AgentRunOptions. Prenos iz config-a u opcije je posao runner-a/ork run (kasniji unit). Isto važi za putanju do ork-a i ~/.orkestar/prompts za write_mcp_config."
  - "Brojanje assistant poruka kao zamena za --max-turns nije implementirano, jer nije potrebno: Claude Code 2.1.296 prihvata skriveni --max-turns. To potvrđuje test the_installed_claude_accepts_every_flag (skrivene opcije prolaze parser, a pre poziva modela staje na „Input must be provided“). Ako neka buduća verzija izbaci opciju, taj test pada."
---

## Šta je urađeno

### `orkestar-agents::claude`
- `ClaudeAdapter::build_command` (čista funkcija):
  `-p --output-format stream-json --verbose` [`--resume <id>`] `--mcp-config <fajl>` [`--append-system-prompt-file <fajl>` samo za novu sesiju] `--add-dir ~/Orkestar/razmena` [`--add-dir` za svaki `extra_dirs`] [`--max-turns n`] [`--model m`, inače podrazumevani model CLI-ja] `--strict-mcp-config` (kad je `isolate_mcp`), pa flagovi režima iz `permission_args`. Prompt ide samo na stdin.
- `mcp_config(ork, task)` daje `{"mcpServers":{"orkestar":{"command":"<ork>","args":["mcp","--task","<id>"]}}}`. `write_mcp_config(prompts_dir, task, ork)` ga upisuje u `<prompts>/<task>.mcp.json` sa pravima 0600.
- **Provereno na instaliranom Claude Code 2.1.296** (bez trošenja pretplate):
  - `--max-turns <turns>` je u tabeli opcija sa `.hideHelp()`. `claude -p --max-turns 2` bez ulaza staje na „Input must be provided“, a `--max-turnz` daje „unknown option“.
  - `--append-system-prompt-file` je takođe skriven, ali prihvaćen („Append system prompt file not found“ za fajl koji ne postoji).
- `ClaudeParser`:
  - `system/init` → `SessionStarted`;
  - `assistant` text → `Text` (prazno se preskače), `tool_use` → `ToolCall` (id se pamti za ime rezultata); sintetičke poruke o API greškama (`<synthetic>`) se preskaču, jer ih `result` ponavlja;
  - `user` `tool_result` → `ToolResult` (ok = !is_error; sažetak u jednom redu, najviše 300 znakova, sečen po granici znaka sa „…“); slike u rezultatu se prikazuju kao „[slika]“;
  - uspešan `*__app_screenshot` sa `{"path"}` u rezultatu i `app` u ulazu → `Screenshot`;
  - `rate_limit_event` sa `status: "rejected"` → `LimitReached` (`resetsAt` × 1000);
  - `result` → `Usage` (ulazni tokeni = input + cache_creation + cache_read; izlazni; `num_turns`) + `Done` (ok samo za `success` bez `is_error`; tekst je `result`, inače spojeni `errors`);
  - nepoznati tipovi i neispravne linije ne daju događaje (neispravne idu u `log::debug!`). Limit u neuspelom rezultatu nalazi i runner preko `detect_limit`, ali samo jednom.
- `AgentRunOptions.isolate_mcp` (podrazumevano true) i `isolate_mcp = true` u `config.toml` (ključ, šablon, `ork config set isolate_mcp false`).

## Testovi
- `crates/agents/tests/claude.rs`: `run_adapter` sa `fake-agent`-om kao `claude`:
  - **success**: tačan niz događaja;
  - **mcp-tools**: ToolCall i ToolResult za `app_execute` i `app_screenshot`, pa `Screenshot` za VectorCraft;
  - **max-turns**: neuspeo ToolResult i `Done { ok: false, "Reached maximum number of turns (2)" }`, bez lažnog limita;
  - **limit**: tačno jedan `LimitReached` sa `resets_at_ms` 1791817200000, sintetička poruka nije prikazana kao `Text`, `Done { ok: false }`;
  - **API promenljive**: agent sa svih 8 zabranjenih promenljivih plus `CLAUDE_CODE_USE_FOUNDRY` u `extra_env`; `FAKE_ARGS_OUT` pokazuje da nijedna nije stigla, da je argv tačno `build_command` i da je prompt na stdin-u;
  - pravi MCP poziv kroz `--mcp-config` stiže do `fake-craft` (`file.new` izvršen);
  - instalirani `claude` prihvata sve flagove adaptera (preskače se ako nije na PATH-u).
- Unit testovi: argv nove sesije (ceo niz), nastavak (`--resume` bez system prompt-a, `--model`, dodatni folderi, dangerous, `isolate_mcp = false`), bez `--model` po podrazumevanom, MCP config fajl (sadržaj i prava 0600), sažetak po granici znaka, nepoznate i neispravne linije.
- `cargo xtask ci` prolazi.

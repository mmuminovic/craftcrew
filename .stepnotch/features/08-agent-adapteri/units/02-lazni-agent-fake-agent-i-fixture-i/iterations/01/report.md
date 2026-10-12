---
schema_version: 1
iteration: 1
intent: initial
summary: fake-agent reprodukuje fixture-e (FAKE_FIXTURE/DELAY/EXIT/STDERR), beleži argv/cwd/stdin/API promenljive i stvarno zove MCP server iz svoje konfiguracije; 8 fixture-a + snimljen stvarni izlaz (cargo xtask record-fixtures) i test poređenja
created_at: 2026-10-12T14:50:48Z
criteria_met: [1, 2, 3, 4]
follow_ups:
  - "Stvarni izlaz je snimljen jednom, sa jednim „OK“ promptom po agentu, kako unit traži. Iz njega se mogu proveriti samo vrste linija koje taj prompt daje: Claude system/init, assistant text, rate_limit_event i result/success; Codex thread.started, turn.started, item.completed agent_message i turn.completed. Oblici tool_use/tool_result, error_max_turns, limit, Codex mcp_tool_call/reasoning/turn.failed/error uzeti su iz koda istih verzija CLI-jeva (šema result poruke u claude 2.1.296, imena exec --json polja u codex 0.162.1), ali nisu snimljeni. Claude limit fixture (sintetička assistant poruka + result sa is_error i api_error_status 429) je najmanje siguran: proveriti ga kad se limit stvarno desi."
  - "Pravog Orkestar MCP hub-a još nema, pa e2e MCP testovi koriste fake-craft mcp (pravi stdio MCP server koji zove fake-craft kontrolni kanal). Kad hub postoji, isti FAKE_MCP_CALLS mehanizam radi i sa njim (--mcp-config / -c mcp_servers…)."
  - "Postojeći test orkestar-core repo::tasks::tests::ids_are_six_lowercase_alphanumerics je flaky: 10 000 nasumičnih ID-jeva u 36^6 prostoru sudari se u ~2 % pokretanja (desilo se jednom tokom ovog unit-a, drugi ci je prošao). Nije deo ovog unit-a, pa nije menjan. Predlog: manje ID-jeva u testu, ili provera samo formata."
  - "Kad su zadati i FAKE_MCP_CALLS i FAKE_FIXTURE, važi FAKE_MCP_CALLS (pravi tok se generiše), a fixture se ne ispisuje."
---

## Šta je urađeno

### `fake-agent` (`crates/testkit/src/fake_agent_run.rs`, poziv iz `fake_agent.rs`)
- `auth status` / `login status` / `--version` rade kao ranije. `claude -p …` i `codex [-c …] exec …` sada pokreću zadatak.
- Prompt se čita sa stdin-a. `FAKE_ARGS_OUT` dobija po jedan JSON red `{agent, argv, cwd, stdin, api_vars: {IME: true/false}}` za svih 8 API promenljivih (samo prisustvo, nikad vrednost).
- Reprodukcija: ispisuje `FAKE_FIXTURE` (bez nje ugrađeni `<agent>/success.jsonl`) liniju po liniju, sa `FAKE_DELAY_MS` pre svake linije i `flush`-om. Na kraju piše `FAKE_STDERR` i izlazi sa `FAKE_EXIT`. Fixture koji ne postoji daje exit 2 i poruku.
- Pravi MCP pozivi (`FAKE_MCP_CALLS` = `[{"tool","arguments","server"?}]`):
  - čita servere iz Claude `--mcp-config <fajl|json>` (`mcpServers`) ili iz Codex `-c mcp_servers.<ime>.command/args/env=<TOML>` (i `-c mcp_servers.<ime>={…}`);
  - pokreće komandu servera i šalje `initialize` (2025-06-18), `notifications/initialized` i `tools/call` za svaki poziv; JSON-RPC greška ili `isError` daje neuspeo rezultat;
  - ispisuje tok kao pravi CLI: Claude `system/init` (sa `mcp_servers`), `assistant` `tool_use` `mcp__<server>__<tool>`, `user` `tool_result`, `result`; Codex `thread.started`, `turn.started`, `item.started`/`item.completed` `mcp_tool_call` (`completed`/`failed`), `agent_message`, `turn.completed`.
- `orkestar_testkit::agent_fixture(agent, name)` vraća putanju do fixture-a.

### Fixture-i (`crates/testkit/fixtures/`)
- `claude/{success,mcp-tools,max-turns,limit}.jsonl` i `codex/{success,mcp-tools,error,limit}.jsonl`, sa svim traženim vrstama događaja (spisak u README-u).
- `README.md`: verzije (Claude Code 2.1.296, codex-cli 0.162.1), opis svakog fixture-a, odakle je koji oblik potvrđen i sve `FAKE_*` promenljive.

### `cargo xtask record-fixtures` (`xtask/src/record.rs`)
- U privremenom folderu, kroz `spawn_agent_process` (bez API ključeva; Codex sa forsiranim ChatGPT-om), pokreće:
  - `claude -p --output-format stream-json --verbose --permission-mode plan --strict-mcp-config --mcp-config '{"mcpServers":{}}'`;
  - `codex exec --json --sandbox read-only --skip-git-repo-check -` (bez `--skip-git-repo-check` Codex odbija folder koji nije git repo);
  - oba sa promptom „Odgovori samo: OK“ na stdin-u.
- Rezultat je u `fixtures/real/` (`claude.jsonl`, `codex.jsonl`, stderr fajlovi, `versions.txt`). Home folder je zamenjen sa `~`, privremeni folder sa `<cwd>`, a korisnikovi spiskovi plugin-a i skill-ova u `system/init` su ispražnjeni.
- **Pokrenuto jednom** (oba exit 0): Claude je dao 7 linija, Codex 4.

### Poređenje sa stvarnim izlazom (kriterijum 4)
- Snimak je pokazao tri stvari koje su ugrađene u fixture-e:
  - Claude šalje i `rate_limit_event` i `system/thinking_tokens`;
  - `result` ima `api_error_status`, `terminal_reason` i `modelUsage`;
  - Codex `usage` ima `cached_input_tokens`, `cache_write_input_tokens` i `reasoning_output_tokens`.
- Iz koda `claude` 2.1.296 se vidi da `error_max_turns` nema polje `result`, nego `errors: ["Reached maximum number of turns (N)"]`; fixture je napisan tako.
- Test `agent_fixtures` za svaku vrstu linije koja postoji i u snimku proverava da ručni fixture ne koristi polja kojih u snimku nema (gore, kao i u `message`, `item` i `usage`). Posebnim testom je provereno da ta provera stvarno hvata izmišljeno polje.

## Testovi
- `crates/testkit/tests/fake_agent.rs` (6):
  - reprodukcija kao claude (izlaz je tačno fixture, poštuje kašnjenje, exit 3, stderr) i `FAKE_ARGS_OUT` (argv, cwd, stdin, api_vars);
  - reprodukcija kao codex sa limitom, ugrađeni success za oba agenta, `login status` i dalje radi;
  - fixture koji ne postoji;
  - pravi MCP pozivi kao claude (`--mcp-config` fajl) i kao codex (`-c mcp_servers…`) ka `fake-craft mcp`. Proverava se da su `ui.inspect` i `file.new` stvarno stigli do aplikacije i da je nepoznat alat neuspešan;
  - `FAKE_MCP_CALLS` bez servera daje grešku.
- `crates/testkit/tests/agent_fixtures.rs` (4): svi fixture-i postoje i jesu JSONL, pokrivaju vrste događaja koje adapteri čitaju, ne izmišljaju polja, i provera hvata izmišljeno polje.
- Unit testovi u `fake_agent_run.rs`: šta je pokretanje, Claude i Codex MCP konfiguracija, `FAKE_MCP_CALLS`, generisani tokovi.
- `cargo xtask ci` prolazi.
